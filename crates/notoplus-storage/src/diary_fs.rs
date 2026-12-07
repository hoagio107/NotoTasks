use crate::error::{StorageError, StorageResult};
use crate::persistence::atomic_write_bytes;
use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use notoplus_domain::models::DiaryEntry;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use uuid::Uuid;

const DIARY_LOCK_REL_PATH: &str = ".localnote/diary_lock.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiaryLockFile {
    pin_hash: String,
    updated_at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiaryFrontmatter {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    emotion: String,
    #[serde(default)]
    weather: Option<String>,
    #[serde(default)]
    location: Option<Value>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    created_at: i64,
    #[serde(default)]
    updated_at: i64,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_yaml_ng::Value>,
}

fn io_err(path: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: path.display().to_string(),
        source,
    }
}

fn sanitize_diary_id(id: &str) -> StorageResult<String> {
    let trimmed = id.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
    {
        return Err(StorageError::InvalidPath(id.to_string()));
    }
    Ok(trimmed.to_string())
}

/// Returns `true` when an Argon2id local Diary PIN hash is stored in the Vault.
#[must_use]
pub fn is_diary_pin_configured(vault_dir: &Path) -> bool {
    let lock_path = vault_dir.join(DIARY_LOCK_REL_PATH);
    let Ok(raw) = std::fs::read_to_string(lock_path) else {
        return false;
    };
    serde_json::from_str::<DiaryLockFile>(&raw).is_ok_and(|lock| !lock.pin_hash.trim().is_empty())
}

/// Sets or replaces the local Diary PIN using salted Argon2id (never stores plaintext).
///
/// # Errors
/// Returns `StorageError` if the PIN is blank, hashing fails, or writing the lock file fails.
pub fn set_diary_pin(vault_dir: &Path, pin: &str) -> StorageResult<()> {
    let trimmed = pin.trim();
    if trimmed.len() < 4 {
        return Err(StorageError::InvalidPath(
            "Diary PIN must be at least 4 characters".to_string(),
        ));
    }
    let salt_bytes = Uuid::new_v4().into_bytes();
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|err| StorageError::InvalidPath(format!("Salt encode failed: {err}")))?;
    let phc = Argon2::default()
        .hash_password(trimmed.as_bytes(), &salt)
        .map_err(|err| StorageError::InvalidPath(format!("PIN hash failed: {err}")))?
        .to_string();
    let payload = DiaryLockFile {
        pin_hash: phc,
        updated_at: chrono::Utc::now().timestamp_millis(),
    };
    let bytes = serde_json::to_vec_pretty(&payload).map_err(|source| StorageError::Json {
        context: "diary_lock_serialize",
        source,
    })?;
    atomic_write_bytes(&vault_dir.join(DIARY_LOCK_REL_PATH), &bytes)
}

/// Verifies `pin` against the stored Argon2id hash (`Ok(true)` if no PIN is configured).
///
/// # Errors
/// Returns `StorageError` only if an existing lock file is corrupt or unparseable.
pub fn verify_diary_pin(vault_dir: &Path, pin: &str) -> StorageResult<bool> {
    let lock_path = vault_dir.join(DIARY_LOCK_REL_PATH);
    if !lock_path.is_file() {
        return Ok(true);
    }
    let raw = std::fs::read_to_string(&lock_path).map_err(|err| io_err(&lock_path, err))?;
    let lock: DiaryLockFile = serde_json::from_str(&raw).map_err(|source| StorageError::Json {
        context: "diary_lock_parse",
        source,
    })?;
    let parsed = PasswordHash::new(&lock.pin_hash)
        .map_err(|err| StorageError::InvalidPath(format!("Corrupt PIN hash: {err}")))?;
    Ok(Argon2::default()
        .verify_password(pin.trim().as_bytes(), &parsed)
        .is_ok())
}

/// Removes the local Diary PIN lock after verifying the current PIN.
///
/// # Errors
/// Returns `StorageError` on corrupt lock file or I/O failure removing it.
pub fn clear_diary_pin(vault_dir: &Path, current_pin: &str) -> StorageResult<bool> {
    if !verify_diary_pin(vault_dir, current_pin)? {
        return Ok(false);
    }
    let lock_path = vault_dir.join(DIARY_LOCK_REL_PATH);
    if lock_path.is_file() {
        std::fs::remove_file(&lock_path).map_err(|err| io_err(&lock_path, err))?;
    }
    Ok(true)
}

fn split_frontmatter(raw: &str) -> (Option<&str>, &str) {
    let normalized = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let Some(after_open) = normalized
        .strip_prefix("---\r\n")
        .or_else(|| normalized.strip_prefix("---\n"))
    else {
        return (None, normalized);
    };
    if let Some(end_idx) = after_open.find("\n---\n") {
        return (Some(&after_open[..end_idx]), &after_open[end_idx + 5..]);
    }
    if let Some(end_idx) = after_open.find("\r\n---\r\n") {
        return (Some(&after_open[..end_idx]), &after_open[end_idx + 7..]);
    }
    if let Some(end_idx) = after_open.find("\n---") {
        let rest = &after_open[end_idx + 4..];
        if rest.is_empty() || rest == "\n" || rest == "\r\n" {
            return (Some(&after_open[..end_idx]), "");
        }
    }
    (None, normalized)
}

fn parse_diary_markdown(id_hint: &str, raw: &str) -> StorageResult<DiaryEntry> {
    let (fm_raw, body) = split_frontmatter(raw);
    let Some(yaml_str) = fm_raw else {
        return Ok(DiaryEntry {
            id: id_hint.to_string(),
            title: id_hint.to_string(),
            body_markdown: raw.trim().to_string(),
            ..DiaryEntry::default()
        });
    };
    let fm: DiaryFrontmatter =
        serde_yaml_ng::from_str(yaml_str).map_err(|source| StorageError::Yaml {
            context: "diary_frontmatter_parse",
            source,
        })?;
    let mut extra = BTreeMap::new();
    for (k, v) in fm.extra {
        if let Ok(json_v) = serde_json::to_value(v) {
            extra.insert(k, json_v);
        }
    }
    Ok(DiaryEntry {
        id: if fm.id.trim().is_empty() {
            id_hint.to_string()
        } else {
            fm.id
        },
        title: fm.title,
        emotion: fm.emotion,
        weather: fm.weather,
        location: fm.location,
        tags: fm.tags,
        created_at: fm.created_at,
        updated_at: fm.updated_at,
        body_markdown: body.to_string(),
        extra,
    })
}

fn parse_diary_legacy_json(id_hint: &str, raw: &str) -> StorageResult<DiaryEntry> {
    let mut entry: DiaryEntry = serde_json::from_str(raw).map_err(|source| StorageError::Json {
        context: "diary_legacy_json_parse",
        source,
    })?;
    if entry.id.trim().is_empty() {
        entry.id = id_hint.to_string();
    }
    if entry.body_markdown.is_empty()
        && let Some(content) = entry.extra.get("content")
    {
        if let Some(text) = content.as_str() {
            entry.body_markdown = text.to_string();
        } else {
            entry.body_markdown = crate::markdown_vault::extract_plain_text_from_blocknote(content);
        }
    }
    Ok(entry)
}

fn read_diary_file(path: &Path) -> Option<(bool, DiaryEntry)> {
    if !path.is_file() {
        return None;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)?;
    let stem = path.file_stem().and_then(|s| s.to_str())?.to_string();
    if stem.is_empty() {
        return None;
    }
    let raw = std::fs::read_to_string(path).ok()?;
    match ext.as_str() {
        "md" => parse_diary_markdown(&stem, &raw)
            .ok()
            .map(|item| (true, item)),
        "json" => parse_diary_legacy_json(&stem, &raw)
            .ok()
            .map(|item| (false, item)),
        _ => None,
    }
}

/// Lists all Diary entries stored under `diary/` (`.md` + legacy `.json`), newest first.
///
/// # Errors
/// Returns `StorageError::Io` if reading `diary/` fails unexpectedly.
pub fn list_diary_entries(vault_dir: &Path) -> StorageResult<Vec<DiaryEntry>> {
    let diary_dir = vault_dir.join("diary");
    if !diary_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut by_id: HashMap<String, (bool, DiaryEntry)> = HashMap::new();
    let entries = std::fs::read_dir(&diary_dir).map_err(|err| io_err(&diary_dir, err))?;
    for entry in entries.flatten() {
        let Some((is_md, item)) = read_diary_file(&entry.path()) else {
            continue;
        };
        let key = item.id.clone();
        let should_replace = match by_id.get(&key) {
            Some((existing_is_md, existing)) => {
                (!*existing_is_md && is_md)
                    || (*existing_is_md == is_md && existing.updated_at < item.updated_at)
            }
            None => true,
        };
        if should_replace {
            by_id.insert(key, (is_md, item));
        }
    }
    let mut out: Vec<DiaryEntry> = by_id.into_values().map(|(_, item)| item).collect();
    out.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(out)
}

/// Atomically writes a Diary entry as `diary/<id>.md` with lossless YAML frontmatter.
///
/// # Errors
/// Returns `StorageError` on invalid ID, YAML serialization failure, or atomic write failure.
pub fn save_diary_entry_atomic(vault_dir: &Path, entry: &DiaryEntry) -> StorageResult<PathBuf> {
    let safe_id = sanitize_diary_id(&entry.id)?;
    let diary_dir = vault_dir.join("diary");
    std::fs::create_dir_all(&diary_dir).map_err(|err| io_err(&diary_dir, err))?;

    let mut extra_yaml = BTreeMap::new();
    for (k, v) in &entry.extra {
        if let Ok(yaml_v) = serde_yaml_ng::to_value(v) {
            extra_yaml.insert(k.clone(), yaml_v);
        }
    }
    let fm = DiaryFrontmatter {
        id: safe_id.clone(),
        title: entry.title.clone(),
        emotion: entry.emotion.clone(),
        weather: entry.weather.clone(),
        location: entry.location.clone(),
        tags: entry.tags.clone(),
        created_at: entry.created_at,
        updated_at: entry.updated_at,
        extra: extra_yaml,
    };
    let yaml = serde_yaml_ng::to_string(&fm).map_err(|source| StorageError::Yaml {
        context: "diary_frontmatter_serialize",
        source,
    })?;
    let clean_yaml = yaml.strip_prefix("---\n").unwrap_or(&yaml);
    let mut out = String::with_capacity(clean_yaml.len() + entry.body_markdown.len() + 16);
    out.push_str("---\n");
    out.push_str(clean_yaml.trim_end());
    out.push_str("\n---\n");
    out.push_str(&entry.body_markdown);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    let target = diary_dir.join(format!("{safe_id}.md"));
    atomic_write_bytes(&target, out.as_bytes())?;
    Ok(target)
}

/// Deletes a Diary entry (`.md` and legacy `.json` if present) by ID.
///
/// # Errors
/// Returns `StorageError` on invalid ID or file deletion failure.
pub fn delete_diary_entry(vault_dir: &Path, id: &str) -> StorageResult<()> {
    let safe_id = sanitize_diary_id(id)?;
    let diary_dir = vault_dir.join("diary");
    for ext in ["md", "json"] {
        let path = diary_dir.join(format!("{safe_id}.{ext}"));
        if path.is_file() {
            std::fs::remove_file(&path).map_err(|err| io_err(&path, err))?;
        }
    }
    Ok(())
}
