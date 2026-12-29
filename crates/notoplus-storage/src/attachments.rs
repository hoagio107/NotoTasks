//! Per-account isolated vault attachment store (`<vault_dir>/attachments/<id>.<ext>`).
//! Enforces strict path confinement, SHA-256 verification, 25 MiB cap, atomic writes, and safe GC.

use crate::error::{StorageError, StorageResult};
use crate::persistence::atomic_write_bytes;
use notoplus_domain::attachments::{
    MAX_ATTACHMENT_BYTES, mime_type_for_filename, sanitize_attachment_filename,
    vault_storage_filename,
};
use notoplus_domain::models::{AttachmentRecord, TasksFileSnapshot};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const ATTACHMENTS_DIR_NAME: &str = "attachments";

fn io_err(path: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// Computes lowercase hex SHA-256 digest of raw bytes.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Returns the isolated attachments directory `<vault_dir>/attachments`.
#[must_use]
pub fn attachments_dir_for_vault(vault_dir: &Path) -> PathBuf {
    vault_dir.join(ATTACHMENTS_DIR_NAME)
}

/// Resolves `<vault_dir>/attachments` from a `tasks.json` path (`<vault_dir>/task/tasks.json`).
#[must_use]
pub fn attachments_dir_for_tasks_path(tasks_path: &Path) -> PathBuf {
    if let Some(task_dir) = tasks_path.parent() {
        if task_dir.file_name().and_then(|n| n.to_str()) == Some("task")
            && let Some(vault_dir) = task_dir.parent()
        {
            return attachments_dir_for_vault(vault_dir);
        }
        return task_dir.join(ATTACHMENTS_DIR_NAME);
    }
    PathBuf::from(ATTACHMENTS_DIR_NAME)
}

/// Resolves the vault-confined local file path for an attachment record.
///
/// # Errors
/// Returns `StorageError::InvalidPath` if `attachment.id` contains traversal or invalid characters.
pub fn resolve_attachment_path(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
) -> StorageResult<PathBuf> {
    let file_name = vault_storage_filename(&attachment.id, &attachment.name).ok_or_else(|| {
        StorageError::InvalidPath(format!("Invalid attachment identifier: {}", attachment.id))
    })?;
    let dir = attachments_dir_for_vault(vault_dir);
    let candidate = dir.join(&file_name);
    if candidate.parent() != Some(dir.as_path()) {
        return Err(StorageError::InvalidPath(format!(
            "Attachment path escaped vault attachments directory: {file_name}"
        )));
    }
    Ok(candidate)
}

/// Returns `Some(path)` if the attachment file is already cached locally inside this vault.
#[must_use]
pub fn existing_local_attachment_path(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
) -> Option<PathBuf> {
    resolve_attachment_path(vault_dir, attachment)
        .ok()
        .filter(|p| p.is_file())
}

/// Stores raw attachment bytes atomically inside `<vault_dir>/attachments/` with SHA-256 checksum.
///
/// # Errors
/// Returns `StorageError` if size exceeds `MAX_ATTACHMENT_BYTES` or writing fails.
pub fn store_attachment_bytes(
    vault_dir: &Path,
    raw_name: &str,
    mime_override: Option<&str>,
    bytes: &[u8],
    now_ms: i64,
) -> StorageResult<(AttachmentRecord, PathBuf)> {
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if size == 0 {
        return Err(StorageError::InvalidPath(
            "Attachment file is empty (0 bytes)".to_string(),
        ));
    }
    if size > MAX_ATTACHMENT_BYTES {
        return Err(StorageError::InvalidPath(format!(
            "Attachment exceeds {} MiB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }
    let clean_name = sanitize_attachment_filename(raw_name);
    let mime = mime_override
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "application/octet-stream")
        .map_or_else(
            || mime_type_for_filename(&clean_name).to_string(),
            ToString::to_string,
        );
    let record = AttachmentRecord {
        id: uuid::Uuid::new_v4().to_string(),
        name: clean_name,
        mime_type: mime,
        size_bytes: size,
        sha256: Some(sha256_hex(bytes)),
        cloud_file_id: None,
        cloud_provider: None,
        created_at: now_ms,
    };
    let dest = resolve_attachment_path(vault_dir, &record)?;
    atomic_write_bytes(&dest, bytes)?;
    Ok((record, dest))
}

/// Reads a source file from disk (validating size BEFORE reading into memory) and stores it in the vault.
///
/// # Errors
/// Returns `StorageError` if the source file cannot be read or exceeds `MAX_ATTACHMENT_BYTES`.
pub fn store_attachment_from_path(
    vault_dir: &Path,
    src_path: &Path,
    now_ms: i64,
) -> StorageResult<(AttachmentRecord, PathBuf)> {
    let meta = std::fs::metadata(src_path).map_err(|err| io_err(src_path, err))?;
    if !meta.is_file() {
        return Err(StorageError::InvalidPath(format!(
            "Attachment source is not a regular file: {}",
            src_path.display()
        )));
    }
    if meta.len() > MAX_ATTACHMENT_BYTES {
        return Err(StorageError::InvalidPath(format!(
            "Attachment exceeds {} MiB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }
    let bytes = std::fs::read(src_path).map_err(|err| io_err(src_path, err))?;
    let name = src_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment.bin");
    store_attachment_bytes(vault_dir, name, None, &bytes, now_ms)
}

/// Writes downloaded cloud bytes into `<vault_dir>/attachments/`, verifying size and optional SHA-256.
///
/// # Errors
/// Returns `StorageError` if size exceeds cap, SHA-256 mismatches, or atomic write fails.
pub fn write_downloaded_attachment(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
    bytes: &[u8],
) -> StorageResult<PathBuf> {
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if size > MAX_ATTACHMENT_BYTES {
        return Err(StorageError::InvalidPath(format!(
            "Downloaded attachment exceeds {} MiB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }
    if let Some(expected) = attachment
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let actual = sha256_hex(bytes);
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(StorageError::InvalidPath(format!(
                "Attachment SHA-256 integrity check failed for {}",
                attachment.id
            )));
        }
    }
    let dest = resolve_attachment_path(vault_dir, attachment)?;
    atomic_write_bytes(&dest, bytes)?;
    Ok(dest)
}

/// Deletes the local cached attachment file from `<vault_dir>/attachments/` if it exists.
///
/// # Errors
/// Returns `StorageError` on invalid attachment ID or OS removal errors.
pub fn delete_attachment_file(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
) -> StorageResult<bool> {
    let path = resolve_attachment_path(vault_dir, attachment)?;
    if !path.is_file() {
        return Ok(false);
    }
    std::fs::remove_file(&path).map_err(|err| io_err(&path, err))?;
    Ok(true)
}

/// Copies any local attachment files referenced by `source_vault` into `target_vault` without overwriting existing files.
///
/// # Errors
/// Returns `StorageError` if reading or copying attachment files fails.
pub fn copy_vault_attachments(source_vault: &Path, target_vault: &Path) -> StorageResult<usize> {
    let src_dir = attachments_dir_for_vault(source_vault);
    if !src_dir.is_dir() {
        return Ok(0);
    }
    let dst_dir = attachments_dir_for_vault(target_vault);
    std::fs::create_dir_all(&dst_dir).map_err(|err| io_err(&dst_dir, err))?;
    let mut copied = 0_usize;
    let entries = std::fs::read_dir(&src_dir).map_err(|err| io_err(&src_dir, err))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name() else {
            continue;
        };
        let dest = dst_dir.join(name);
        if dest.is_file() {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|err| io_err(&path, err))?;
        atomic_write_bytes(&dest, &bytes)?;
        copied += 1;
    }
    Ok(copied)
}

/// Removes orphaned attachment files inside `<vault_dir>/attachments/` that are no longer referenced
/// by any task (active, completed, or trashed) in `snapshot`.
///
/// # Errors
/// Returns `StorageError::Io` if scanning `<vault_dir>/attachments/` fails.
pub fn gc_unreferenced_attachments(
    vault_dir: &Path,
    snapshot: &TasksFileSnapshot,
) -> StorageResult<usize> {
    let dir = attachments_dir_for_vault(vault_dir);
    if !dir.is_dir() {
        return Ok(0);
    }
    let mut keep: HashSet<String> = HashSet::new();
    for task in &snapshot.tasks {
        if let Some(atts) = task.attachments.as_ref() {
            for att in atts {
                if let Some(fname) = vault_storage_filename(&att.id, &att.name) {
                    keep.insert(fname);
                }
            }
        }
    }
    let mut removed = 0_usize;
    let entries = std::fs::read_dir(&dir).map_err(|err| io_err(&dir, err))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !keep.contains(name) {
            if let Err(err) = std::fs::remove_file(&path) {
                log::warn!("Failed pruning orphan attachment {}: {err}", path.display());
            } else {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use notoplus_domain::models::TaskRecord;

    #[test]
    fn store_resolve_and_verify_attachment_in_isolated_vault() -> StorageResult<()> {
        let tmp = tempfile::tempdir().map_err(|e| io_err(Path::new("tempdir"), e))?;
        let vault_a = tmp.path().join("vault_a");
        let vault_b = tmp.path().join("vault_b");

        let payload = b"hello attachment bytes";
        let (att, stored_path) =
            store_attachment_bytes(&vault_a, "report.pdf", None, payload, 1_700_000_000_000)?;
        assert_eq!(att.name, "report.pdf");
        assert_eq!(att.mime_type, "application/pdf");
        assert_eq!(att.size_bytes, payload.len() as u64);
        assert!(stored_path.is_file());

        // Cross-vault isolation: vault_b does NOT see vault_a's attachment file
        assert!(existing_local_attachment_path(&vault_a, &att).is_some());
        assert!(existing_local_attachment_path(&vault_b, &att).is_none());

        // Tampered download fails SHA-256 verification
        let bad = write_downloaded_attachment(&vault_b, &att, b"tampered!");
        assert!(bad.is_err());

        // Authentic download passes SHA-256 verification
        let downloaded = write_downloaded_attachment(&vault_b, &att, payload)?;
        assert!(downloaded.is_file());
        Ok(())
    }

    #[test]
    fn rejects_path_traversal_and_oversized_attachments() -> StorageResult<()> {
        let tmp = tempfile::tempdir().map_err(|e| io_err(Path::new("tempdir"), e))?;
        let evil = AttachmentRecord {
            id: "../../etc/passwd".into(),
            name: "x.txt".into(),
            ..AttachmentRecord::default()
        };
        assert!(resolve_attachment_path(tmp.path(), &evil).is_err());

        let empty = store_attachment_bytes(tmp.path(), "zero.txt", None, &[], 1);
        assert!(empty.is_err());
        Ok(())
    }

    #[test]
    fn gc_prunes_only_unreferenced_attachments() -> StorageResult<()> {
        let tmp = tempfile::tempdir().map_err(|e| io_err(Path::new("tempdir"), e))?;
        let (kept, kept_path) = store_attachment_bytes(tmp.path(), "keep.png", None, b"abc", 1)?;
        let (_orphan, orphan_path) =
            store_attachment_bytes(tmp.path(), "orphan.png", None, b"def", 2)?;

        let snap = TasksFileSnapshot {
            tasks: vec![TaskRecord {
                id: "t1".into(),
                title: "Task".into(),
                attachments: Some(vec![kept]),
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        };
        let removed = gc_unreferenced_attachments(tmp.path(), &snap)?;
        assert_eq!(removed, 1);
        assert!(kept_path.is_file());
        assert!(!orphan_path.is_file());
        Ok(())
    }
}
