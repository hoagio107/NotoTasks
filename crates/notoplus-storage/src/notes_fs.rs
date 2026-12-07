use crate::error::{StorageError, StorageResult};
use crate::markdown_vault::{
    extract_plain_text_from_blocknote, parse_markdown_note, serialize_markdown_note,
};
use crate::persistence::{atomic_write_bytes, load_tasks_snapshot};
use chrono::Utc;
use notoplus_domain::models::{
    BacklinkRef, DiaryEntry, FolderNode, NoteDocument, NoteMeta, NoteStorageFormat, VaultSummary,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

const SYSTEM_ROOT_NAMES: &[&str] = &[
    ".localnote",
    "attachments",
    "templates",
    "task",
    "diary",
    ".DS_Store",
    "images",
    "videos",
    "audios",
    "files",
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultIndexFile {
    #[serde(default)]
    pub notebooks: Vec<Value>,
    #[serde(default)]
    pub notes: Vec<NoteMeta>,
    #[serde(default)]
    pub templates: Vec<NoteMeta>,
    #[serde(default)]
    pub last_sync: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiaryIndexFile {
    #[serde(default)]
    diaries: Vec<DiaryEntry>,
}

#[derive(Debug, Default, Deserialize)]
struct FolderMetaFile {
    description: Option<String>,
    #[serde(rename = "isFavorite", default)]
    is_favorite: bool,
}

fn io_err(path: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: path.display().to_string(),
        source,
    }
}

fn validate_safe_rel_path(rel_path: &str) -> StorageResult<PathBuf> {
    let trimmed = rel_path.trim().replace('\\', "/");
    let rel = trimmed.trim_start_matches('/');
    let mut clean = PathBuf::new();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(StorageError::InvalidPath(rel_path.to_string()));
            }
        }
    }
    Ok(clean)
}

fn mtime_millis(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// Creates standard `NotoPlus` Vault subdirectories on disk (idempotent).
///
/// # Errors
/// Returns `StorageError::Io` if creating any Vault directory fails.
pub fn ensure_vault_structure(vault_dir: &Path) -> StorageResult<()> {
    for rel in [
        "",
        ".localnote",
        ".localnote/backups",
        "Workspace",
        "templates",
        "attachments",
        "diary",
        "task",
    ] {
        let dir = if rel.is_empty() {
            vault_dir.to_path_buf()
        } else {
            vault_dir.join(rel)
        };
        std::fs::create_dir_all(&dir).map_err(|err| io_err(&dir, err))?;
    }
    Ok(())
}

/// Scans `Workspace/` recursively into a sorted `FolderNode` tree.
///
/// # Errors
/// Returns `StorageError::Io` if directory traversal fails.
pub fn scan_workspace_tree(vault_dir: &Path) -> StorageResult<Vec<FolderNode>> {
    let workspace = vault_dir.join("Workspace");
    if !workspace.is_dir() {
        return Ok(Vec::new());
    }
    scan_dir_recursive(&workspace, "", true)
}

fn scan_dir_recursive(
    dir_path: &Path,
    rel_prefix: &str,
    is_root: bool,
) -> StorageResult<Vec<FolderNode>> {
    let mut nodes = Vec::new();
    let entries = std::fs::read_dir(dir_path).map_err(|err| io_err(dir_path, err))?;
    for entry_res in entries {
        let entry = entry_res.map_err(|err| io_err(dir_path, err))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if is_root && SYSTEM_ROOT_NAMES.contains(&name.as_str()) {
            continue;
        }
        let path = entry.path();
        let rel_path = if rel_prefix.is_empty() {
            name.clone()
        } else {
            format!("{rel_prefix}/{name}")
        };
        if path.is_dir() {
            let children = scan_dir_recursive(&path, &rel_path, false)?;
            let meta = read_folder_meta(&path);
            nodes.push(FolderNode {
                name,
                path: rel_path,
                is_dir: true,
                note_id: None,
                children,
                is_favorite: meta.is_favorite,
                description: meta.description,
            });
        } else if let Some(note_id) = extract_note_id(&name) {
            nodes.push(FolderNode {
                name,
                path: rel_path,
                is_dir: false,
                note_id: Some(note_id),
                children: Vec::new(),
                is_favorite: false,
                description: None,
            });
        }
    }
    nodes.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
    Ok(nodes)
}

fn read_folder_meta(dir: &Path) -> FolderMetaFile {
    let meta_path = dir.join("meta.json");
    let Ok(raw) = std::fs::read_to_string(meta_path) else {
        return FolderMetaFile::default();
    };
    serde_json::from_str::<FolderMetaFile>(&raw).unwrap_or_default()
}

fn extract_note_id(file_name: &str) -> Option<String> {
    if let Some(stem) = file_name
        .strip_prefix("note-")
        .and_then(|s| s.strip_suffix(".json"))
        .filter(|s| !s.is_empty())
    {
        return Some(stem.to_string());
    }
    if let Some(stem) = file_name.strip_suffix(".md").filter(|s| !s.is_empty()) {
        return Some(stem.to_string());
    }
    None
}

fn read_vault_index(vault_dir: &Path) -> VaultIndexFile {
    let idx_path = vault_dir.join(".localnote").join("index.json");
    let Ok(raw) = std::fs::read_to_string(idx_path) else {
        return VaultIndexFile::default();
    };
    serde_json::from_str::<VaultIndexFile>(&raw).unwrap_or_default()
}

fn folder_from_rel(rel_workspace_path: &str) -> String {
    match rel_workspace_path.rsplit_once('/') {
        Some((parent, _)) if !parent.is_empty() => parent.to_string(),
        _ => "default".to_string(),
    }
}

fn build_vault_index_map(vault_dir: &Path) -> HashMap<String, NoteMeta> {
    let idx = read_vault_index(vault_dir);
    idx.notes
        .into_iter()
        .chain(idx.templates)
        .map(|meta| (meta.id.clone(), meta))
        .collect()
}

/// Reads a single note file (`.md` YAML frontmatter or `BlockNote` `.json`) from `Workspace/<rel_path>`.
///
/// # Errors
/// Returns `StorageError` on invalid relative path, I/O error, or malformed JSON/YAML.
pub fn read_note_document(
    vault_dir: &Path,
    rel_workspace_path: &str,
) -> StorageResult<NoteDocument> {
    read_note_document_with_index(vault_dir, rel_workspace_path, None)
}

fn read_note_document_with_index(
    vault_dir: &Path,
    rel_workspace_path: &str,
    cached_index: Option<&HashMap<String, NoteMeta>>,
) -> StorageResult<NoteDocument> {
    let clean_rel = validate_safe_rel_path(rel_workspace_path)?;
    let full = vault_dir.join("Workspace").join(&clean_rel);
    let rel_str = clean_rel.to_string_lossy().replace('\\', "/");
    let fs_meta = std::fs::metadata(&full).map_err(|err| io_err(&full, err))?;
    let mtime = mtime_millis(&fs_meta);
    let file_name = clean_rel
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("note");
    let id_fallback = extract_note_id(file_name).unwrap_or_else(|| file_name.to_string());
    let folder_fallback = folder_from_rel(&rel_str);
    let raw = std::fs::read_to_string(&full).map_err(|err| io_err(&full, err))?;

    if Path::new(&rel_str)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
    {
        return parse_markdown_note(&id_fallback, &rel_str, &folder_fallback, &raw, mtime);
    }

    let val: Value = serde_json::from_str(&raw).map_err(|source| StorageError::Json {
        context: "note json",
        source,
    })?;
    let plain = extract_plain_text_from_blocknote(&val);
    let indexed_meta = cached_index.map_or_else(
        || build_vault_index_map(vault_dir).remove(&id_fallback),
        |map| map.get(&id_fallback).cloned(),
    );
    let mut meta = indexed_meta.unwrap_or_else(|| NoteMeta {
        id: id_fallback.clone(),
        notebook_id: folder_fallback.clone(),
        title: id_fallback.clone(),
        created_at: mtime,
        updated_at: mtime,
        ..NoteMeta::default()
    });
    meta.format = NoteStorageFormat::BlockNoteJson;
    meta.rel_path = rel_str;

    let mut outgoing = Vec::new();
    collect_blocknote_links(&meta.id, &val, &mut outgoing);

    Ok(NoteDocument {
        inline_tags: meta.inline_tags.clone(),
        meta,
        body_markdown: plain,
        raw_json: Some(val),
        frontmatter_extra: BTreeMap::new(),
        outgoing_links: outgoing,
    })
}

fn collect_blocknote_links(source_id: &str, value: &Value, out: &mut Vec<BacklinkRef>) {
    match value {
        Value::Array(items) => {
            for item in items {
                collect_blocknote_links(source_id, item, out);
            }
        }
        Value::Object(map) => {
            if let Some(Value::String(kind)) = map.get("type")
                && matches!(kind.as_str(), "wikiLink" | "mention" | "card")
                && let Some(Value::Object(props)) = map.get("props")
                && let Some(Value::String(note_id)) = props.get("noteId")
            {
                let title = props
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or(note_id)
                    .to_string();
                out.push(BacklinkRef {
                    source_note_id: source_id.to_string(),
                    target_key: note_id.to_lowercase(),
                    target_title: title.clone(),
                    raw_link: format!("[[{title}|{note_id}]]"),
                });
            }
            if let Some(content) = map.get("content") {
                collect_blocknote_links(source_id, content, out);
            }
            if let Some(children) = map.get("children") {
                collect_blocknote_links(source_id, children, out);
            }
        }
        _ => {}
    }
}

/// Loads all notes inside `Workspace/` (both `.md` and `note-*.json`) cleanly.
///
/// # Errors
/// Returns `StorageError` if directory traversal fails.
pub fn load_all_vault_documents(vault_dir: &Path) -> StorageResult<Vec<NoteDocument>> {
    let tree = scan_workspace_tree(vault_dir)?;
    let mut rel_paths = Vec::new();
    collect_file_paths(&tree, &mut rel_paths);
    let cached_index = build_vault_index_map(vault_dir);
    let mut docs = Vec::with_capacity(rel_paths.len());
    for rel in rel_paths {
        match read_note_document_with_index(vault_dir, &rel, Some(&cached_index)) {
            Ok(doc) => docs.push(doc),
            Err(err) => log::warn!("Skipped unreadable vault note {rel}: {err}"),
        }
    }
    Ok(docs)
}

fn collect_file_paths(nodes: &[FolderNode], out: &mut Vec<String>) {
    for node in nodes {
        if node.is_dir {
            collect_file_paths(&node.children, out);
        } else {
            out.push(node.path.clone());
        }
    }
}

/// Atomically writes a Markdown note (`temp + rename`) under `Workspace/<rel_path>`.
///
/// # Errors
/// Returns `StorageError` if path validation, YAML serialization, or atomic disk write fails.
pub fn save_markdown_note_atomic(vault_dir: &Path, doc: &NoteDocument) -> StorageResult<PathBuf> {
    ensure_vault_structure(vault_dir)?;
    let rel_raw = if doc.meta.rel_path.trim().is_empty() {
        if doc.meta.notebook_id.is_empty() || doc.meta.notebook_id == "default" {
            format!("{}.md", doc.meta.id)
        } else {
            format!("{}/{}.md", doc.meta.notebook_id, doc.meta.id)
        }
    } else {
        doc.meta.rel_path.clone()
    };
    let clean_rel = validate_safe_rel_path(&rel_raw)?;
    let target = vault_dir.join("Workspace").join(clean_rel);
    let markdown = serialize_markdown_note(doc)?;
    atomic_write_bytes(&target, markdown.as_bytes())?;
    Ok(target)
}

/// Creates a new Markdown note on disk with lossless YAML frontmatter.
///
/// # Errors
/// Returns `StorageError` on invalid folder path or write failure.
pub fn create_markdown_note(
    vault_dir: &Path,
    rel_folder: Option<&str>,
    title: &str,
    body_markdown: &str,
) -> StorageResult<NoteDocument> {
    let now_ms = Utc::now().timestamp_millis();
    let id = Uuid::new_v4().to_string();
    let folder = rel_folder
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "default")
        .unwrap_or("");
    let clean_folder = validate_safe_rel_path(folder)?;
    let rel_path = if clean_folder.as_os_str().is_empty() {
        format!("{id}.md")
    } else {
        format!(
            "{}/{id}.md",
            clean_folder.to_string_lossy().replace('\\', "/")
        )
    };

    let doc = NoteDocument {
        meta: NoteMeta {
            id,
            notebook_id: if folder.is_empty() {
                "default".to_string()
            } else {
                clean_folder.to_string_lossy().replace('\\', "/")
            },
            title: title.trim().to_string(),
            created_at: now_ms,
            updated_at: now_ms,
            format: NoteStorageFormat::Markdown,
            rel_path,
            ..NoteMeta::default()
        },
        body_markdown: body_markdown.to_string(),
        raw_json: None,
        frontmatter_extra: BTreeMap::new(),
        outgoing_links: Vec::new(),
        inline_tags: Vec::new(),
    };
    save_markdown_note_atomic(vault_dir, &doc)?;
    Ok(doc)
}

/// Sets `isTrashed` on a Markdown note atomically without deleting it permanently.
///
/// # Errors
/// Returns `StorageError` on read, parse, or write failure.
pub fn set_markdown_note_trashed(
    vault_dir: &Path,
    rel_path: &str,
    trashed: bool,
) -> StorageResult<NoteDocument> {
    let mut doc = read_note_document(vault_dir, rel_path)?;
    doc.meta.is_trashed = Some(trashed);
    doc.meta.updated_at = Utc::now().timestamp_millis();
    save_markdown_note_atomic(vault_dir, &doc)?;
    Ok(doc)
}

/// Creates a folder inside `Workspace/`.
///
/// # Errors
/// Returns `StorageError` if the folder name is unsafe or directory creation fails.
pub fn create_workspace_folder(
    vault_dir: &Path,
    parent_rel: Option<&str>,
    folder_name: &str,
) -> StorageResult<PathBuf> {
    ensure_vault_structure(vault_dir)?;
    let safe_name = validate_safe_rel_path(folder_name)?;
    if safe_name.components().count() != 1 {
        return Err(StorageError::InvalidPath(folder_name.to_string()));
    }
    let parent_clean = match parent_rel.map(str::trim).filter(|s| !s.is_empty()) {
        Some(rel) => validate_safe_rel_path(rel)?,
        None => PathBuf::new(),
    };
    let target = vault_dir
        .join("Workspace")
        .join(parent_clean)
        .join(safe_name);
    std::fs::create_dir_all(&target).map_err(|err| io_err(&target, err))?;
    Ok(target)
}

/// Moves a note file (or subfolder) inside `Workspace/` to `target_folder` (or Workspace root).
///
/// # Errors
/// Returns `StorageError` if paths are invalid or moving fails.
pub fn move_workspace_entry(
    vault_dir: &Path,
    rel_path: &str,
    target_folder: Option<&str>,
) -> StorageResult<String> {
    let clean_old = validate_safe_rel_path(rel_path)?;
    let old_full = vault_dir.join("Workspace").join(&clean_old);
    let file_name = old_full
        .file_name()
        .ok_or_else(|| StorageError::InvalidPath(rel_path.to_string()))?
        .to_owned();
    let folder_clean = match target_folder
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "default")
    {
        Some(rel) => validate_safe_rel_path(rel)?,
        None => PathBuf::new(),
    };
    let dest_dir = vault_dir.join("Workspace").join(&folder_clean);
    std::fs::create_dir_all(&dest_dir).map_err(|err| io_err(&dest_dir, err))?;
    let new_full = dest_dir.join(&file_name);
    if old_full == new_full {
        return Ok(clean_old.to_string_lossy().replace('\\', "/"));
    }
    if new_full.exists() {
        return Err(StorageError::InvalidPath(format!(
            "Destination already exists: {}",
            new_full.display()
        )));
    }
    std::fs::rename(&old_full, &new_full).map_err(|err| io_err(&old_full, err))?;

    let new_rel = if folder_clean.as_os_str().is_empty() {
        file_name.to_string_lossy().to_string()
    } else {
        format!(
            "{}/{}",
            folder_clean.to_string_lossy().replace('\\', "/"),
            file_name.to_string_lossy()
        )
    };
    if new_full
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        && let Ok(mut doc) = read_note_document(vault_dir, &new_rel)
    {
        doc.meta.rel_path.clone_from(&new_rel);
        doc.meta.notebook_id = if folder_clean.as_os_str().is_empty() {
            "default".to_string()
        } else {
            folder_clean.to_string_lossy().replace('\\', "/")
        };
        doc.meta.updated_at = Utc::now().timestamp_millis();
        save_markdown_note_atomic(vault_dir, &doc)?;
    }
    Ok(new_rel)
}

/// Permanently deletes a note inside `Workspace/` from disk.
///
/// # Errors
/// Returns `StorageError` on invalid path or file deletion failure.
pub fn delete_markdown_note_permanently(vault_dir: &Path, rel_path: &str) -> StorageResult<()> {
    let clean_rel = validate_safe_rel_path(rel_path)?;
    if clean_rel.as_os_str().is_empty() {
        return Err(StorageError::InvalidPath(rel_path.to_string()));
    }
    let full = vault_dir.join("Workspace").join(clean_rel);
    if full.is_file() {
        std::fs::remove_file(&full).map_err(|err| io_err(&full, err))?;
    }
    Ok(())
}

/// Toggles `isFavorite` on a Markdown note inside `Workspace/` atomically.
///
/// # Errors
/// Returns `StorageError` if reading or saving the note fails.
pub fn toggle_markdown_note_favorite(
    vault_dir: &Path,
    rel_path: &str,
) -> StorageResult<NoteDocument> {
    let mut doc = read_note_document(vault_dir, rel_path)?;
    let next = !doc.meta.is_favorite.unwrap_or(false);
    doc.meta.is_favorite = Some(next);
    doc.meta.updated_at = Utc::now().timestamp_millis();
    save_markdown_note_atomic(vault_dir, &doc)?;
    Ok(doc)
}

/// Updates title, Markdown body, and timestamp of an existing Markdown note atomically.
///
/// # Errors
/// Returns `StorageError` if reading or saving the note fails.
pub fn update_markdown_note_content(
    vault_dir: &Path,
    rel_path: &str,
    title: &str,
    body_markdown: &str,
) -> StorageResult<NoteDocument> {
    let mut doc = read_note_document(vault_dir, rel_path)?;
    doc.meta.title = title.trim().to_string();
    doc.meta.updated_at = Utc::now().timestamp_millis();
    doc.meta.format = NoteStorageFormat::Markdown;
    doc.body_markdown = body_markdown.to_string();
    save_markdown_note_atomic(vault_dir, &doc)?;
    Ok(doc)
}

/// Lists note templates stored in `templates/*.md` and `isTemplate` notes in `Workspace/`.
///
/// # Errors
/// Returns `StorageError::Io` if scanning directories fails.
pub fn list_templates(vault_dir: &Path) -> StorageResult<Vec<NoteDocument>> {
    let mut templates = Vec::new();
    let tpl_dir = vault_dir.join("templates");
    if tpl_dir.is_dir() {
        let entries = std::fs::read_dir(&tpl_dir).map_err(|err| io_err(&tpl_dir, err))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && let Ok(raw) = std::fs::read_to_string(&path)
                && let Some(file_name) = path.file_name().and_then(|n| n.to_str())
            {
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(file_name);
                let fallback_ms = entry.metadata().map_or(0, |m| mtime_millis(&m));
                if let Ok(mut doc) =
                    parse_markdown_note(stem, file_name, "templates", &raw, fallback_ms)
                {
                    doc.meta.is_template = Some(true);
                    templates.push(doc);
                }
            }
        }
    }
    if let Ok(workspace_docs) = load_all_vault_documents(vault_dir) {
        for doc in workspace_docs {
            if doc.meta.is_template.unwrap_or(false) && !doc.meta.is_trashed.unwrap_or(false) {
                templates.push(doc);
            }
        }
    }
    templates.sort_by(|a, b| a.meta.title.cmp(&b.meta.title));
    Ok(templates)
}

/// Saves a Markdown template under `templates/<id>.md`.
///
/// # Errors
/// Returns `StorageError` if writing the template fails.
pub fn save_markdown_template(
    vault_dir: &Path,
    title: &str,
    body_markdown: &str,
) -> StorageResult<NoteDocument> {
    ensure_vault_structure(vault_dir)?;
    let now_ms = Utc::now().timestamp_millis();
    let id = format!("tpl-{}", Uuid::new_v4());
    let doc = NoteDocument {
        meta: NoteMeta {
            id: id.clone(),
            notebook_id: "templates".to_string(),
            title: title.trim().to_string(),
            created_at: now_ms,
            updated_at: now_ms,
            is_template: Some(true),
            format: NoteStorageFormat::Markdown,
            rel_path: format!("{id}.md"),
            ..NoteMeta::default()
        },
        body_markdown: body_markdown.to_string(),
        raw_json: None,
        frontmatter_extra: BTreeMap::new(),
        outgoing_links: Vec::new(),
        inline_tags: Vec::new(),
    };
    let target = vault_dir.join("templates").join(format!("{id}.md"));
    let md = serialize_markdown_note(&doc)?;
    atomic_write_bytes(&target, md.as_bytes())?;
    Ok(doc)
}

/// Instantiates a fresh Workspace note from a template title + Markdown body.
///
/// # Errors
/// Returns `StorageError` if saving the new note fails.
pub fn create_note_from_template(
    vault_dir: &Path,
    rel_folder: Option<&str>,
    title: &str,
    template_body: &str,
) -> StorageResult<NoteDocument> {
    create_markdown_note(vault_dir, rel_folder, title, template_body)
}

/// Renames a file or folder inside `Workspace/`.
///
/// # Errors
/// Returns `StorageError` on invalid path or OS rename failure.
pub fn rename_workspace_entry(
    vault_dir: &Path,
    rel_path: &str,
    new_name: &str,
) -> StorageResult<PathBuf> {
    let clean_old = validate_safe_rel_path(rel_path)?;
    let safe_name = validate_safe_rel_path(new_name)?;
    if safe_name.components().count() != 1 {
        return Err(StorageError::InvalidPath(new_name.to_string()));
    }
    let old_full = vault_dir.join("Workspace").join(&clean_old);
    let new_full = old_full.parent().map_or_else(
        || vault_dir.join("Workspace").join(&safe_name),
        |p| p.join(&safe_name),
    );
    std::fs::rename(&old_full, &new_full).map_err(|err| io_err(&old_full, err))?;
    Ok(new_full)
}

/// Copies a local asset into `attachments/` using a collision-safe UUID prefix.
///
/// # Errors
/// Returns `StorageError` if reading `source_file` or copying into `attachments/` fails.
pub fn import_attachment(vault_dir: &Path, source_file: &Path) -> StorageResult<String> {
    ensure_vault_structure(vault_dir)?;
    let orig = source_file
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment.bin");
    let sanitized: String = orig
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let stored_name = format!("{}-{sanitized}", Uuid::new_v4());
    let dest = vault_dir.join("attachments").join(&stored_name);
    std::fs::copy(source_file, &dest).map_err(|err| io_err(&dest, err))?;
    Ok(format!("attachments/{stored_name}"))
}

/// Creates a point-in-time local backup of core Vault index and tasks files under `.localnote/backups/`.
///
/// # Errors
/// Returns `StorageError::Io` if creating the backup directory or copying files fails.
pub fn create_vault_backup(vault_dir: &Path) -> StorageResult<PathBuf> {
    ensure_vault_structure(vault_dir)?;
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let backup_dir = vault_dir
        .join(".localnote")
        .join("backups")
        .join(format!("backup-{stamp}"));
    std::fs::create_dir_all(&backup_dir).map_err(|err| io_err(&backup_dir, err))?;

    for (src_rel, dst_name) in [
        ("task/tasks.json", "tasks.json"),
        (".localnote/index.json", "index.json"),
        (".localnote/links.json", "links.json"),
    ] {
        let src = vault_dir.join(src_rel);
        if src.is_file() {
            let dst = backup_dir.join(dst_name);
            std::fs::copy(&src, &dst).map_err(|err| io_err(&dst, err))?;
        }
    }
    Ok(backup_dir)
}

/// Computes high-level counts across notes, folders, templates, diary entries, and tasks in a Vault.
///
/// # Errors
/// Returns `StorageError` if reading directory entries fails unexpectedly.
pub fn summarize_vault(vault_dir: &Path) -> StorageResult<VaultSummary> {
    let mut summary = VaultSummary {
        vault_dir: vault_dir.to_string_lossy().to_string(),
        ..VaultSummary::default()
    };
    if !vault_dir.is_dir() {
        return Ok(summary);
    }

    let docs = load_all_vault_documents(vault_dir)?;
    let mut folder_count = 0_usize;
    if let Ok(tree) = scan_workspace_tree(vault_dir) {
        folder_count = count_dirs(&tree);
    }
    summary.total_folders = folder_count;

    let mut seen_ids: HashMap<String, bool> = HashMap::new();
    for doc in docs {
        seen_ids.insert(doc.meta.id.clone(), true);
        if doc.meta.is_trashed.unwrap_or(false) {
            summary.trashed_notes += 1;
        } else if doc.meta.is_template.unwrap_or(false) {
            summary.templates_count += 1;
        } else {
            summary.total_notes += 1;
        }
    }

    let idx = read_vault_index(vault_dir);
    for meta in idx.notes {
        if seen_ids.contains_key(&meta.id) {
            continue;
        }
        if meta.is_trashed.unwrap_or(false) {
            summary.trashed_notes += 1;
        } else {
            summary.total_notes += 1;
        }
    }
    summary.templates_count = summary.templates_count.max(idx.templates.len());

    let diary_idx_path = vault_dir.join(".localnote").join("diary-index.json");
    if let Ok(raw) = std::fs::read_to_string(diary_idx_path)
        && let Ok(parsed) = serde_json::from_str::<DiaryIndexFile>(&raw)
    {
        summary.diary_entries = parsed.diaries.len();
    } else if let Ok(entries) = std::fs::read_dir(vault_dir.join("diary")) {
        summary.diary_entries = entries.flatten().filter(|e| e.path().is_file()).count();
    }

    let tasks_path = vault_dir.join("task").join("tasks.json");
    if let Ok(snap) = load_tasks_snapshot(&tasks_path) {
        summary.tasks_count = snap.tasks.iter().filter(|t| !t.is_cancelled()).count();
    }

    Ok(summary)
}

fn count_dirs(nodes: &[FolderNode]) -> usize {
    nodes
        .iter()
        .filter(|n| n.is_dir)
        .map(|n| 1 + count_dirs(&n.children))
        .sum()
}
