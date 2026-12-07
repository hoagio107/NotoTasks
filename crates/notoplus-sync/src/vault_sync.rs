use crate::drive_client::{DriveClient, DriveVaultManifest, DriveVaultNoteManifestEntry};
use crate::error::SyncResult;
use notoplus_storage::{atomic_write_bytes, load_all_vault_documents};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};

const VAULT_SYNC_STATE_REL: &str = ".localnote/vault_sync_state.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VaultSyncState {
    #[serde(default)]
    last_synced_sha256: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
struct LocalMarkdownEntry {
    id: String,
    rel_path: String,
    title: String,
    updated_at: i64,
    is_trashed: bool,
    sha256: String,
    content: String,
}

#[derive(Debug, Clone, Default)]
pub struct VaultSyncOutcome {
    pub total_files: usize,
    pub uploaded_count: usize,
    pub downloaded_count: usize,
    pub trashed_remote_count: usize,
    pub conflicts: Vec<String>,
}

/// Computes lowercase hexadecimal SHA-256 digest of raw bytes.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex::encode(digest)
}

fn load_vault_sync_state(vault_dir: &Path) -> VaultSyncState {
    let path = vault_dir.join(VAULT_SYNC_STATE_REL);
    let Ok(raw) = std::fs::read_to_string(path) else {
        return VaultSyncState::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_vault_sync_state(vault_dir: &Path, state: &VaultSyncState) -> SyncResult<()> {
    let path = vault_dir.join(VAULT_SYNC_STATE_REL);
    let json =
        serde_json::to_vec_pretty(state).map_err(|source| crate::error::SyncError::Json {
            context: "serialize vault_sync_state.json",
            source,
        })?;
    atomic_write_bytes(&path, &json)?;
    Ok(())
}

fn resolve_vault_markdown_path(vault_dir: &Path, rel_path: &str) -> Option<PathBuf> {
    let trimmed = rel_path.trim().replace('\\', "/");
    let clean_str = trimmed.trim_start_matches('/');
    if clean_str.is_empty() {
        return None;
    }
    let mut clean = PathBuf::new();
    for comp in Path::new(clean_str).components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if clean_str.starts_with("diary/") {
        Some(vault_dir.join(clean))
    } else {
        Some(vault_dir.join("Workspace").join(clean))
    }
}

fn build_drive_note_name(rel_path: &str) -> String {
    let hash = sha256_hex(rel_path.as_bytes());
    let short_hash = &hash[..16];
    format!("notoplus_md_{short_hash}.md")
}

fn conflict_rel_path(rel_path: &str, now_ms: i64) -> String {
    if let Some(stem) = rel_path.strip_suffix(".md") {
        format!("{stem}.conflict-{now_ms}.md")
    } else {
        format!("{rel_path}.conflict-{now_ms}.md")
    }
}

fn collect_local_markdown_entries(vault_dir: &Path) -> HashMap<String, LocalMarkdownEntry> {
    let mut out = HashMap::new();
    for doc in load_all_vault_documents(vault_dir).unwrap_or_default() {
        if let Some(full) = resolve_vault_markdown_path(vault_dir, &doc.meta.rel_path)
            && full
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            && let Ok(content) = std::fs::read_to_string(&full)
        {
            let sha256 = sha256_hex(content.as_bytes());
            out.insert(
                doc.meta.rel_path.clone(),
                LocalMarkdownEntry {
                    id: doc.meta.id,
                    rel_path: doc.meta.rel_path,
                    title: doc.meta.title,
                    updated_at: doc.meta.updated_at,
                    is_trashed: doc.meta.is_trashed.unwrap_or(false),
                    sha256,
                    content,
                },
            );
        }
    }

    let diary_meta: HashMap<String, (String, i64)> =
        notoplus_storage::list_diary_entries(vault_dir)
            .unwrap_or_default()
            .into_iter()
            .map(|entry| (entry.id, (entry.title, entry.updated_at)))
            .collect();
    let diary_dir = vault_dir.join("diary");
    if let Ok(entries) = std::fs::read_dir(&diary_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                && let Ok(content) = std::fs::read_to_string(&path)
            {
                let rel_path = format!("diary/{file_name}");
                let sha256 = sha256_hex(content.as_bytes());
                let id = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(file_name)
                    .to_string();
                let mtime_ms = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .and_then(|d| i64::try_from(d.as_millis()).ok())
                    .unwrap_or(0);
                let (title, updated_at) = diary_meta.get(&id).map_or_else(
                    || (id.clone(), mtime_ms),
                    |(t, ts)| {
                        let resolved_title = if t.trim().is_empty() {
                            id.clone()
                        } else {
                            t.clone()
                        };
                        let resolved_ts = if *ts > 0 { *ts } else { mtime_ms };
                        (resolved_title, resolved_ts)
                    },
                );
                out.insert(
                    rel_path.clone(),
                    LocalMarkdownEntry {
                        id,
                        rel_path,
                        title,
                        updated_at,
                        is_trashed: false,
                        sha256,
                        content,
                    },
                );
            }
        }
    }
    out
}

async fn upload_local_entry(
    drive: &DriveClient,
    local: &LocalMarkdownEntry,
    existing_drive_id: Option<&str>,
) -> SyncResult<DriveVaultNoteManifestEntry> {
    let drive_name = build_drive_note_name(&local.rel_path);
    let drive_file_id = drive
        .upsert_text_file(
            existing_drive_id,
            &drive_name,
            "text/markdown",
            &local.content,
        )
        .await?;
    Ok(DriveVaultNoteManifestEntry {
        id: local.id.clone(),
        rel_path: local.rel_path.clone(),
        title: local.title.clone(),
        updated_at: local.updated_at,
        is_trashed: local.is_trashed,
        sha256: Some(local.sha256.clone()),
        drive_file_id: Some(drive_file_id),
    })
}

async fn reconcile_existing_entry(
    vault_dir: &Path,
    drive: &DriveClient,
    local: &LocalMarkdownEntry,
    remote: &DriveVaultNoteManifestEntry,
    last_sha: Option<&str>,
    now_ms: i64,
    next_state: &mut BTreeMap<String, String>,
    outcome: &mut VaultSyncOutcome,
) -> SyncResult<DriveVaultNoteManifestEntry> {
    let remote_sha = remote.sha256.as_deref().unwrap_or("");
    if !remote_sha.is_empty() && remote_sha == local.sha256 {
        next_state.insert(local.rel_path.clone(), local.sha256.clone());
        return Ok(DriveVaultNoteManifestEntry {
            id: local.id.clone(),
            rel_path: local.rel_path.clone(),
            title: local.title.clone(),
            updated_at: local.updated_at,
            is_trashed: local.is_trashed,
            sha256: Some(local.sha256.clone()),
            drive_file_id: remote.drive_file_id.clone(),
        });
    }

    let remote_changed = last_sha.map_or(!remote_sha.is_empty(), |prev| {
        !remote_sha.is_empty() && prev != remote_sha
    });
    let local_changed = last_sha.is_none_or(|prev| prev != local.sha256);

    if remote_changed
        && local_changed
        && let Some(file_id) = remote.drive_file_id.as_deref()
    {
        let remote_text = drive.pull_text_file(file_id).await?;
        let conflict_rel = conflict_rel_path(&local.rel_path, now_ms);
        if let Some(conflict_full) = resolve_vault_markdown_path(vault_dir, &conflict_rel) {
            atomic_write_bytes(&conflict_full, remote_text.as_bytes())?;
            outcome.conflicts.push(conflict_rel);
        }
        next_state.insert(local.rel_path.clone(), remote_sha.to_string());
        return Ok(remote.clone());
    }

    if remote_changed
        && !local_changed
        && let Some(file_id) = remote.drive_file_id.as_deref()
        && let Some(full) = resolve_vault_markdown_path(vault_dir, &local.rel_path)
    {
        let remote_text = drive.pull_text_file(file_id).await?;
        atomic_write_bytes(&full, remote_text.as_bytes())?;
        let pulled_sha = sha256_hex(remote_text.as_bytes());
        next_state.insert(local.rel_path.clone(), pulled_sha);
        outcome.downloaded_count += 1;
        return Ok(remote.clone());
    }

    let uploaded = upload_local_entry(drive, local, remote.drive_file_id.as_deref()).await?;
    next_state.insert(local.rel_path.clone(), local.sha256.clone());
    outcome.uploaded_count += 1;
    Ok(uploaded)
}

/// Runs manual-only Delta Markdown sync for `Workspace/**/*.md` & `diary/*.md` isolated from `notoplus_data.json`.
///
/// # Errors
/// Returns `SyncError` on Drive HTTP, serialization, or local atomic file write errors.
pub async fn sync_vault_markdown_files(
    vault_dir: &Path,
    drive: &DriveClient,
    now_ms: i64,
) -> SyncResult<VaultSyncOutcome> {
    let state = load_vault_sync_state(vault_dir);
    let local_entries = collect_local_markdown_entries(vault_dir);
    let remote_manifest = drive.pull_vault_manifest().await?;
    let mut remote_by_rel: HashMap<String, DriveVaultNoteManifestEntry> = remote_manifest
        .map_or_else(HashMap::new, |m| {
            m.notes
                .into_iter()
                .map(|entry| (entry.rel_path.clone(), entry))
                .collect()
        });

    let mut next_state = BTreeMap::new();
    let mut manifest_entries = Vec::new();
    let mut outcome = VaultSyncOutcome::default();

    for (rel_path, local) in &local_entries {
        let last_sha = state.last_synced_sha256.get(rel_path).map(String::as_str);
        if let Some(remote) = remote_by_rel.remove(rel_path) {
            let merged = reconcile_existing_entry(
                vault_dir,
                drive,
                local,
                &remote,
                last_sha,
                now_ms,
                &mut next_state,
                &mut outcome,
            )
            .await?;
            manifest_entries.push(merged);
        } else {
            let uploaded = upload_local_entry(drive, local, None).await?;
            next_state.insert(rel_path.clone(), local.sha256.clone());
            outcome.uploaded_count += 1;
            manifest_entries.push(uploaded);
        }
    }

    for (rel_path, remote) in remote_by_rel {
        let last_sha = state.last_synced_sha256.get(&rel_path).map(String::as_str);
        let remote_sha = remote.sha256.as_deref().unwrap_or("");
        // Honor permanent local deletion when remote has not changed since our last sync.
        if last_sha.is_some_and(|prev| !remote_sha.is_empty() && prev == remote_sha) {
            if let Some(file_id) = remote.drive_file_id.as_deref() {
                drive.trash_file(file_id).await?;
                outcome.trashed_remote_count += 1;
            }
            continue;
        }
        if let Some(file_id) = remote.drive_file_id.as_deref()
            && let Some(full) = resolve_vault_markdown_path(vault_dir, &rel_path)
        {
            let remote_text = drive.pull_text_file(file_id).await?;
            atomic_write_bytes(&full, remote_text.as_bytes())?;
            let pulled_sha = sha256_hex(remote_text.as_bytes());
            next_state.insert(rel_path, pulled_sha);
            outcome.downloaded_count += 1;
        }
        manifest_entries.push(remote);
    }

    manifest_entries.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    outcome.total_files = manifest_entries.len();

    let next_manifest = DriveVaultManifest {
        schema_version: 2,
        updated_at: now_ms,
        notes: manifest_entries,
    };
    drive.push_vault_manifest(&next_manifest).await?;
    save_vault_sync_state(
        vault_dir,
        &VaultSyncState {
            last_synced_sha256: next_state,
        },
    )?;
    Ok(outcome)
}
