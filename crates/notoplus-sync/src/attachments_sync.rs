//! BYOD cloud attachment upload (on sync) and lazy on-demand download (on open/preview)
//! for Google Drive and pCloud, storing binary payloads outside `nototasks_data.json`.

use crate::drive_client::DriveClient;
use crate::error::{SyncError, SyncResult};
use crate::pcloud_client::PCloudClient;
use notoplus_domain::attachments::{MAX_ATTACHMENT_BYTES, vault_storage_filename};
use notoplus_domain::models::{AttachmentRecord, TasksFileSnapshot};
use notoplus_storage::{existing_local_attachment_path, write_downloaded_attachment};
use std::path::{Path, PathBuf};

pub const DRIVE_ATTACHMENTS_FOLDER_NAME: &str = "nototasks_attachments";
pub const PCLOUD_ATTACHMENTS_SUBFOLDER: &str = "attachments";
pub const PROVIDER_TAG_GDRIVE: &str = "gdrive";
pub const PROVIDER_TAG_PCLOUD: &str = "pcloud";

fn needs_cloud_upload(att: &AttachmentRecord, target_provider: &str) -> bool {
    att.cloud_file_id
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
        || att.cloud_provider.as_deref() != Some(target_provider)
}

/// Uploads any locally-cached attachments in `snapshot` not yet synced to Google Drive,
/// populating `cloud_file_id` and `cloud_provider = Some("gdrive")` in place.
/// Performs zero Drive API calls when no pending local attachments exist.
///
/// # Errors
/// Returns `SyncError` on auth/offline failures; individual missing local files are skipped safely.
pub async fn upload_pending_drive_attachments(
    vault_dir: &Path,
    snapshot: &mut TasksFileSnapshot,
    drive: &DriveClient,
) -> SyncResult<usize> {
    let mut folder_id: Option<String> = None;
    let mut uploaded = 0_usize;

    for task in &mut snapshot.tasks {
        let Some(atts) = task.attachments.as_mut() else {
            continue;
        };
        for att in atts.iter_mut() {
            if !needs_cloud_upload(att, PROVIDER_TAG_GDRIVE) {
                continue;
            }
            let Some(local_path) = existing_local_attachment_path(vault_dir, att) else {
                continue;
            };
            let Some(remote_name) = vault_storage_filename(&att.id, &att.name) else {
                continue;
            };
            let bytes = match std::fs::read(&local_path) {
                Ok(b)
                    if !b.is_empty()
                        && u64::try_from(b.len()).unwrap_or(u64::MAX) <= MAX_ATTACHMENT_BYTES =>
                {
                    b
                }
                Ok(_) => continue,
                Err(err) => {
                    log::warn!(
                        "Skipping unreadable local attachment {}: {err}",
                        local_path.display()
                    );
                    continue;
                }
            };
            let target_folder = if let Some(id) = folder_id.as_deref() {
                id.to_string()
            } else {
                let created = drive.ensure_folder(DRIVE_ATTACHMENTS_FOLDER_NAME).await?;
                folder_id = Some(created.clone());
                created
            };
            let mime = if att.mime_type.trim().is_empty() {
                "application/octet-stream"
            } else {
                att.mime_type.as_str()
            };
            let file_id = drive
                .upload_binary_in_folder(&target_folder, &remote_name, mime, &bytes)
                .await?;
            att.cloud_file_id = Some(file_id);
            att.cloud_provider = Some(PROVIDER_TAG_GDRIVE.to_string());
            uploaded += 1;
        }
    }
    Ok(uploaded)
}

/// Uploads any locally-cached attachments in `snapshot` not yet synced to pCloud under
/// `/tasks/attachments/`, populating `cloud_file_id` and `cloud_provider = Some("pcloud")`.
/// Performs zero pCloud API calls when no pending local attachments exist.
///
/// # Errors
/// Returns `SyncError` on auth/offline/upload failures.
pub async fn upload_pending_pcloud_attachments(
    vault_dir: &Path,
    snapshot: &mut TasksFileSnapshot,
    pc: &PCloudClient,
    tasks_folder_id: u64,
) -> SyncResult<usize> {
    let mut att_folder_id: Option<u64> = None;
    let mut uploaded = 0_usize;

    for task in &mut snapshot.tasks {
        let Some(atts) = task.attachments.as_mut() else {
            continue;
        };
        for att in atts.iter_mut() {
            if !needs_cloud_upload(att, PROVIDER_TAG_PCLOUD) {
                continue;
            }
            let Some(local_path) = existing_local_attachment_path(vault_dir, att) else {
                continue;
            };
            let Some(remote_name) = vault_storage_filename(&att.id, &att.name) else {
                continue;
            };
            let bytes = match std::fs::read(&local_path) {
                Ok(b)
                    if !b.is_empty()
                        && u64::try_from(b.len()).unwrap_or(u64::MAX) <= MAX_ATTACHMENT_BYTES =>
                {
                    b
                }
                Ok(_) => continue,
                Err(err) => {
                    log::warn!(
                        "Skipping unreadable local attachment {}: {err}",
                        local_path.display()
                    );
                    continue;
                }
            };
            let target_folder = if let Some(id) = att_folder_id {
                id
            } else {
                let created = pc
                    .ensure_subfolder(tasks_folder_id, PCLOUD_ATTACHMENTS_SUBFOLDER)
                    .await?;
                att_folder_id = Some(created);
                created
            };
            let file_id = pc.upload_bytes(target_folder, &remote_name, &bytes).await?;
            if file_id == 0 {
                return Err(SyncError::InvalidPayload {
                    context: "pcloud attachment upload",
                    detail: format!("pCloud returned fileid=0 for {remote_name}"),
                });
            }
            att.cloud_file_id = Some(file_id.to_string());
            att.cloud_provider = Some(PROVIDER_TAG_PCLOUD.to_string());
            uploaded += 1;
        }
    }
    Ok(uploaded)
}

/// Lazily downloads an attachment from Google Drive into `<vault_dir>/attachments/` if not already
/// cached locally, verifying SHA-256 integrity before persisting atomically.
///
/// # Errors
/// Returns `SyncError` if cloud metadata is missing, download fails, or SHA-256 verification fails.
pub async fn ensure_attachment_downloaded_drive(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
    drive: &DriveClient,
) -> SyncResult<PathBuf> {
    if let Some(existing) = existing_local_attachment_path(vault_dir, attachment) {
        return Ok(existing);
    }
    let file_id = attachment
        .cloud_file_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| SyncError::InvalidPayload {
            context: "drive lazy attachment download",
            detail: "Attachment has not been uploaded to cloud yet".to_string(),
        })?;
    let bytes = drive.download_binary_file(file_id).await?;
    write_downloaded_attachment(vault_dir, attachment, &bytes).map_err(Into::into)
}

/// Lazily downloads an attachment from pCloud into `<vault_dir>/attachments/` if not already cached locally,
/// verifying SHA-256 integrity before persisting atomically.
///
/// # Errors
/// Returns `SyncError` if cloud metadata is missing/invalid, download fails, or SHA-256 fails.
pub async fn ensure_attachment_downloaded_pcloud(
    vault_dir: &Path,
    attachment: &AttachmentRecord,
    pc: &PCloudClient,
) -> SyncResult<PathBuf> {
    if let Some(existing) = existing_local_attachment_path(vault_dir, attachment) {
        return Ok(existing);
    }
    let file_id = attachment
        .cloud_file_id
        .as_deref()
        .map(str::trim)
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&id| id > 0)
        .ok_or_else(|| SyncError::InvalidPayload {
            context: "pcloud lazy attachment download",
            detail: "Attachment has invalid or missing pCloud file_id".to_string(),
        })?;
    let bytes = pc.download_bytes(file_id).await?;
    write_downloaded_attachment(vault_dir, attachment, &bytes).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drive_client::{AccessTokenSource, DriveEndpoints};
    use notoplus_domain::models::TaskRecord;
    use notoplus_storage::store_attachment_bytes;
    use std::sync::Arc;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    struct StaticToken;
    #[async_trait::async_trait]
    impl AccessTokenSource for StaticToken {
        async fn access_token(&self, _force_refresh: bool) -> SyncResult<String> {
            Ok("test-token".to_string())
        }
    }

    async fn spawn_mock_drive(
        expected_payload: Vec<u8>,
    ) -> SyncResult<(String, tokio::task::JoinHandle<()>)> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .map_err(|e| SyncError::Offline(e.to_string()))?;
        let addr = listener
            .local_addr()
            .map_err(|e| SyncError::Offline(e.to_string()))?;
        let handle = tokio::spawn(async move {
            for _ in 0..3 {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0_u8; 65536];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first = req.lines().next().unwrap_or("");
                let resp = if first.starts_with("GET /drive/v3/files?q=") {
                    let body =
                        r#"{"files":[{"id":"folder-att-1","name":"nototasks_attachments"}]}"#;
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .into_bytes()
                } else if first.starts_with("POST /upload/drive/v3/files") {
                    let body = r#"{"id":"drv-file-99"}"#;
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .into_bytes()
                } else if first.starts_with("GET /drive/v3/files/drv-file-99?alt=media") {
                    let mut h = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        expected_payload.len()
                    )
                    .into_bytes();
                    h.extend_from_slice(&expected_payload);
                    h
                } else {
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_vec()
                };
                let _ = sock.write_all(&resp).await;
            }
        });
        Ok((format!("http://{addr}"), handle))
    }

    #[tokio::test]
    async fn drive_uploads_pending_and_lazy_downloads_to_second_vault() -> SyncResult<()> {
        let vault_a = tempfile::tempdir().map_err(|e| SyncError::Offline(e.to_string()))?;
        let vault_b = tempfile::tempdir().map_err(|e| SyncError::Offline(e.to_string()))?;
        let payload = b"PNG-MOCK-CONTENT-12345".to_vec();
        let (att, _) = store_attachment_bytes(vault_a.path(), "shot.png", None, &payload, 100)?;
        let mut snap = TasksFileSnapshot {
            tasks: vec![TaskRecord {
                id: "t1".into(),
                title: "With photo".into(),
                attachments: Some(vec![att]),
                ..TaskRecord::default()
            }],
            ..TasksFileSnapshot::default()
        };

        let (origin, server) = spawn_mock_drive(payload.clone()).await?;
        let drive = DriveClient::new(
            DriveEndpoints::from_mock_origin(&origin),
            Arc::new(StaticToken),
        )?
        .with_retry_delays([1, 1]);

        let uploaded = upload_pending_drive_attachments(vault_a.path(), &mut snap, &drive).await?;
        assert_eq!(uploaded, 1);
        let atts = snap.tasks[0].attachments.as_deref().unwrap_or(&[]);
        assert_eq!(atts.len(), 1);
        let synced_att = &atts[0];
        assert_eq!(synced_att.cloud_file_id.as_deref(), Some("drv-file-99"));
        assert_eq!(synced_att.cloud_provider.as_deref(), Some("gdrive"));

        // Second device lazily downloads on open and validates SHA-256
        let dl_path =
            ensure_attachment_downloaded_drive(vault_b.path(), synced_att, &drive).await?;
        assert_eq!(std::fs::read(&dl_path).unwrap_or_default(), payload);
        server.abort();
        Ok(())
    }
}
