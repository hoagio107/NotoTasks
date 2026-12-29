use crate::error::{SyncError, SyncResult};
use crate::http_retry::{
    AuthedBody, DEFAULT_BACKOFF_DELAYS_MS, send_authed_with_retry, shared_http_client,
};
use notoplus_auth::{AuthError, AuthSessionManager, GoogleOAuthClientConfig, GoogleOAuthEndpoints};
use notoplus_domain::models::TasksFileSnapshot;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use url::Url;

pub const DRIVE_DATA_FILE_NAME: &str = "nototasks_data.json";
pub const LEGACY_DATA_FILE_NAME: &str = "notoplus_data.json";
pub const DRIVE_VAULT_MANIFEST_NAME: &str = "notoplus_vault_manifest.json";
const DEFAULT_DRIVE_API_BASE: &str = "https://www.googleapis.com/drive/v3";
const DEFAULT_DRIVE_UPLOAD_BASE: &str = "https://www.googleapis.com/upload/drive/v3";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveEndpoints {
    pub api_base: String,
    pub upload_base: String,
}

impl Default for DriveEndpoints {
    fn default() -> Self {
        Self {
            api_base: DEFAULT_DRIVE_API_BASE.to_string(),
            upload_base: DEFAULT_DRIVE_UPLOAD_BASE.to_string(),
        }
    }
}

impl DriveEndpoints {
    #[must_use]
    pub fn from_mock_origin(origin: &str) -> Self {
        let trimmed = origin.trim_end_matches('/');
        Self {
            api_base: format!("{trimmed}/drive/v3"),
            upload_base: format!("{trimmed}/upload/drive/v3"),
        }
    }
}

#[async_trait::async_trait]
pub trait AccessTokenSource: Send + Sync {
    /// Resolves an active bearer access token, forcing a refresh when `force_refresh` is true.
    async fn access_token(&self, force_refresh: bool) -> SyncResult<String>;
}

pub struct AuthTokenSourceAdapter {
    auth_manager: Arc<AuthSessionManager>,
    client_cfg: GoogleOAuthClientConfig,
    oauth_endpoints: GoogleOAuthEndpoints,
    http: reqwest::Client,
}

impl AuthTokenSourceAdapter {
    /// Creates an adapter that resolves and refreshes access tokens via `AuthSessionManager`.
    ///
    /// # Errors
    /// Returns `SyncError::Http` if building the internal token HTTP client fails.
    pub fn new(
        auth_manager: Arc<AuthSessionManager>,
        client_cfg: GoogleOAuthClientConfig,
        oauth_endpoints: GoogleOAuthEndpoints,
    ) -> SyncResult<Self> {
        let http = shared_http_client()?;
        Ok(Self {
            auth_manager,
            client_cfg,
            oauth_endpoints,
            http,
        })
    }
}

#[async_trait::async_trait]
impl AccessTokenSource for AuthTokenSourceAdapter {
    async fn access_token(&self, force_refresh: bool) -> SyncResult<String> {
        let res = if force_refresh {
            self.auth_manager
                .force_refresh_access_token_async(
                    &self.http,
                    &self.client_cfg,
                    &self.oauth_endpoints,
                )
                .await
        } else {
            self.auth_manager
                .ensure_fresh_access_token_async(
                    &self.http,
                    &self.client_cfg,
                    &self.oauth_endpoints,
                )
                .await
        };
        match res {
            Ok(tok) => Ok(tok),
            Err(AuthError::Http(err)) if err.is_connect() || err.is_timeout() => {
                Err(SyncError::Offline(err.to_string()))
            }
            Err(other) => Err(SyncError::Auth(other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveFileMeta {
    pub id: String,
    pub name: Option<String>,
    pub modified_time_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5_checksum: Option<String>,
}

impl DriveFileMeta {
    /// Comparable optimistic-concurrency signature for detecting concurrent remote edits.
    #[must_use]
    pub fn revision_signature(&self) -> (String, Option<String>, Option<String>, Option<i64>) {
        (
            self.id.clone(),
            self.version.clone(),
            self.md5_checksum.clone(),
            self.modified_time_ms,
        )
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveVaultNoteManifestEntry {
    pub id: String,
    pub rel_path: String,
    pub title: String,
    pub updated_at: i64,
    #[serde(default)]
    pub is_trashed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drive_file_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveVaultManifest {
    pub schema_version: u32,
    pub updated_at: i64,
    #[serde(default)]
    pub notes: Vec<DriveVaultNoteManifestEntry>,
}

#[derive(Deserialize)]
struct DriveFilesResponse {
    #[serde(default)]
    files: Vec<DriveFileItem>,
}

#[derive(Deserialize)]
struct DriveFileItem {
    id: Option<String>,
    name: Option<String>,
    #[serde(rename = "modifiedTime")]
    modified_time: Option<String>,
    version: Option<String>,
    #[serde(rename = "md5Checksum")]
    md5_checksum: Option<String>,
}

fn escape_drive_query_literal(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

fn build_multipart_related_payload(
    name: &str,
    mime_type: &str,
    body_text: &str,
) -> (String, String) {
    let boundary = format!("notoplus_boundary_{}", uuid::Uuid::new_v4().simple());
    let metadata_json = serde_json::json!({
        "name": name,
        "mimeType": mime_type,
    })
    .to_string();
    let payload = format!(
        "--{boundary}\r\n\
         Content-Type: application/json; charset=UTF-8\r\n\r\n\
         {metadata_json}\r\n\
         --{boundary}\r\n\
         Content-Type: {mime_type}\r\n\r\n\
         {body_text}\r\n\
         --{boundary}--"
    );
    (format!("multipart/related; boundary={boundary}"), payload)
}

fn build_multipart_related_binary_payload(
    name: &str,
    parent_folder_id: Option<&str>,
    mime_type: &str,
    bytes: &[u8],
) -> (String, Vec<u8>) {
    let boundary = format!("notoplus_bin_{}", uuid::Uuid::new_v4().simple());
    let metadata_json = if let Some(parent) = parent_folder_id {
        serde_json::json!({
            "name": name,
            "mimeType": mime_type,
            "parents": [parent],
        })
    } else {
        serde_json::json!({
            "name": name,
            "mimeType": mime_type,
        })
    }
    .to_string();
    let header = format!(
        "--{boundary}\r\n\
         Content-Type: application/json; charset=UTF-8\r\n\r\n\
         {metadata_json}\r\n\
         --{boundary}\r\n\
         Content-Type: {mime_type}\r\n\r\n"
    );
    let footer = format!("\r\n--{boundary}--");
    let mut payload = Vec::with_capacity(header.len() + bytes.len() + footer.len());
    payload.extend_from_slice(header.as_bytes());
    payload.extend_from_slice(bytes);
    payload.extend_from_slice(footer.as_bytes());
    (format!("multipart/related; boundary={boundary}"), payload)
}

fn append_path_segments(base: &str, segments: &[&str]) -> SyncResult<Url> {
    let mut url = Url::parse(base)?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|()| SyncError::InvalidPayload {
                context: "drive endpoint url",
                detail: "base URL cannot be a base".to_string(),
            })?;
        for seg in segments {
            path.push(seg);
        }
    }
    Ok(url)
}

pub struct DriveClient {
    http: reqwest::Client,
    endpoints: DriveEndpoints,
    token_source: Arc<dyn AccessTokenSource>,
    retry_delays_ms: [u64; 2],
}

impl DriveClient {
    /// Creates a `DriveClient` backed by `reqwest` with bounded HTTP timeout.
    ///
    /// # Errors
    /// Returns `SyncError::Http` if building the HTTP client fails.
    pub fn new(
        endpoints: DriveEndpoints,
        token_source: Arc<dyn AccessTokenSource>,
    ) -> SyncResult<Self> {
        let http = shared_http_client()?;
        Ok(Self {
            http,
            endpoints,
            token_source,
            retry_delays_ms: DEFAULT_BACKOFF_DELAYS_MS,
        })
    }

    /// Overrides the transient HTTP `429`/`503` exponential backoff delays (useful in fast tests).
    #[must_use]
    pub const fn with_retry_delays(mut self, delays_ms: [u64; 2]) -> Self {
        self.retry_delays_ms = delays_ms;
        self
    }

    async fn send_authed(
        &self,
        method: Method,
        url: &str,
        content_type: Option<&str>,
        body: Option<String>,
    ) -> SyncResult<reqwest::Response> {
        let body_arg = match body.as_deref() {
            Some(text) => AuthedBody::Raw { content_type, text },
            None => AuthedBody::None,
        };
        send_authed_with_retry(
            &self.http,
            self.token_source.as_ref(),
            &self.retry_delays_ms,
            method,
            url,
            body_arg,
        )
        .await
    }

    /// Finds all non-trashed Drive files matching `file_name` (newest first, up to 5).
    ///
    /// # Errors
    /// Returns `SyncError` on network, auth, or malformed Drive list JSON failures.
    pub async fn find_all_files(&self, file_name: &str) -> SyncResult<Vec<DriveFileMeta>> {
        let safe = escape_drive_query_literal(file_name);
        let q = format!("name='{safe}' and trashed=false");
        let mut url = Url::parse(&format!("{}/files", self.endpoints.api_base))?;
        url.query_pairs_mut()
            .append_pair("q", &q)
            .append_pair("spaces", "drive")
            .append_pair("orderBy", "modifiedTime desc")
            .append_pair("pageSize", "5")
            .append_pair("fields", "files(id,name,modifiedTime,version,md5Checksum)");

        let res = self
            .send_authed(Method::GET, url.as_str(), None, None)
            .await?;
        let data: DriveFilesResponse = res.json().await?;
        let mut out = Vec::with_capacity(data.files.len());
        for item in data.files {
            let Some(id) = item.id.filter(|s| !s.trim().is_empty()) else {
                continue;
            };
            let modified_time_ms = item
                .modified_time
                .as_deref()
                .and_then(|iso| chrono::DateTime::parse_from_rfc3339(iso).ok())
                .map(|dt| dt.timestamp_millis());
            out.push(DriveFileMeta {
                id,
                name: item.name,
                modified_time_ms,
                version: item.version,
                md5_checksum: item.md5_checksum,
            });
        }
        Ok(out)
    }

    /// Finds the latest non-trashed Drive file matching `file_name` within `drive.file` scope.
    ///
    /// # Errors
    /// Returns `SyncError` on network, auth, or malformed Drive list JSON failures.
    pub async fn find_file(&self, file_name: &str) -> SyncResult<Option<DriveFileMeta>> {
        Ok(self.find_all_files(file_name).await?.into_iter().next())
    }

    async fn download_tasks_snapshot_by_id(&self, file_id: &str) -> SyncResult<TasksFileSnapshot> {
        let mut url = append_path_segments(&self.endpoints.api_base, &["files", file_id])?;
        url.query_pairs_mut().append_pair("alt", "media");
        let res = self
            .send_authed(Method::GET, url.as_str(), None, None)
            .await?;
        let raw = res.text().await?;
        serde_json::from_str(&raw).map_err(|source| SyncError::Json {
            context: "drive nototasks_data.json",
            source,
        })
    }

    /// Pulls and parses `nototasks_data.json` (merging any duplicate copies created by first-push
    /// races, or falling back to legacy `notoplus_data.json`) alongside its primary revision meta.
    ///
    /// # Errors
    /// Returns `SyncError` on HTTP, auth, or malformed JSON payload failures.
    pub async fn pull_tasks_snapshot_with_revision(
        &self,
    ) -> SyncResult<(Option<TasksFileSnapshot>, Option<DriveFileMeta>, bool)> {
        let primary_files = self.find_all_files(DRIVE_DATA_FILE_NAME).await?;
        let (metas, migrated_from_legacy) = if primary_files.is_empty() {
            let legacy_files = self.find_all_files(LEGACY_DATA_FILE_NAME).await?;
            if legacy_files.is_empty() {
                return Ok((None, None, false));
            }
            (legacy_files, true)
        } else {
            (primary_files, false)
        };
        let primary = metas[0].clone();
        let mut merged = self.download_tasks_snapshot_by_id(&primary.id).await?;
        if metas.len() > 1 {
            let now_ms = chrono::Utc::now().timestamp_millis();
            for dup in metas.iter().skip(1) {
                if let Ok(other) = self.download_tasks_snapshot_by_id(&dup.id).await {
                    merged =
                        crate::reconciler::reconcile_tasks_sync_data(&merged, Some(&other), now_ms)
                            .merged;
                }
            }
        }
        Ok((Some(merged), Some(primary), migrated_from_legacy))
    }

    /// Pulls and parses `nototasks_data.json` from Google Drive, falling back to legacy
    /// `notoplus_data.json` on first pull if `nototasks_data.json` does not exist yet.
    /// Returns `(snapshot, migrated_from_legacy)`.
    ///
    /// # Errors
    /// Returns `SyncError` on HTTP, auth, or malformed JSON payload failures.
    pub async fn pull_tasks_snapshot_with_origin(
        &self,
    ) -> SyncResult<(Option<TasksFileSnapshot>, bool)> {
        self.pull_tasks_snapshot_with_revision()
            .await
            .map(|(snap, _, migrated)| (snap, migrated))
    }

    /// Pulls and parses `nototasks_data.json` from Google Drive (falling back to legacy
    /// `notoplus_data.json` when absent), returning `None` if neither file exists.
    ///
    /// # Errors
    /// Returns `SyncError` on HTTP, auth, or malformed JSON payload failures.
    pub async fn pull_tasks_snapshot(&self) -> SyncResult<Option<TasksFileSnapshot>> {
        self.pull_tasks_snapshot_with_origin()
            .await
            .map(|(snap, _)| snap)
    }

    /// Uploads `nototasks_data.json` to Google Drive via multipart create (`POST`) or media patch (`PATCH`).
    ///
    /// # Errors
    /// Returns `SyncError` on serialization, auth, or Drive upload errors.
    pub async fn push_tasks_snapshot(&self, snapshot: &TasksFileSnapshot) -> SyncResult<()> {
        self.push_tasks_snapshot_with_id(None, snapshot).await
    }

    /// Uploads `nototasks_data.json` reusing a previously resolved Drive file ID when available.
    ///
    /// # Errors
    /// Returns `SyncError` on serialization, auth, or Drive upload errors.
    pub async fn push_tasks_snapshot_with_id(
        &self,
        existing_id: Option<&str>,
        snapshot: &TasksFileSnapshot,
    ) -> SyncResult<()> {
        let _ = self
            .push_tasks_snapshot_with_meta(existing_id, snapshot)
            .await?;
        Ok(())
    }

    /// Uploads `nototasks_data.json` and returns the post-upload `DriveFileMeta` revision when
    /// returned by the Drive API (avoiding an extra metadata round-trip for revision caching).
    ///
    /// # Errors
    /// Returns `SyncError` on serialization, auth, or Drive upload errors.
    pub async fn push_tasks_snapshot_with_meta(
        &self,
        existing_id: Option<&str>,
        snapshot: &TasksFileSnapshot,
    ) -> SyncResult<Option<DriveFileMeta>> {
        let json_body = serde_json::to_string(snapshot).map_err(|source| SyncError::Json {
            context: "serialize nototasks_data.json",
            source,
        })?;
        self.upsert_text_file_with_meta(
            existing_id,
            DRIVE_DATA_FILE_NAME,
            "application/json",
            &json_body,
        )
        .await
    }

    /// Pushes the independent `notoplus_vault_manifest.json` file without altering `nototasks_data.json`.
    ///
    /// # Errors
    /// Returns `SyncError` on serialization or Drive upload failures.
    pub async fn push_vault_manifest(&self, manifest: &DriveVaultManifest) -> SyncResult<()> {
        let json_body = serde_json::to_string(manifest).map_err(|source| SyncError::Json {
            context: "serialize notoplus_vault_manifest.json",
            source,
        })?;
        self.upsert_json_file(DRIVE_VAULT_MANIFEST_NAME, &json_body)
            .await
    }

    /// Pulls `notoplus_vault_manifest.json` from Google Drive, returning `None` if absent.
    ///
    /// # Errors
    /// Returns `SyncError` on network, auth, or malformed manifest JSON failures.
    pub async fn pull_vault_manifest(&self) -> SyncResult<Option<DriveVaultManifest>> {
        let Some(meta) = self.find_file(DRIVE_VAULT_MANIFEST_NAME).await? else {
            return Ok(None);
        };
        let raw = self.pull_text_file(&meta.id).await?;
        let manifest: DriveVaultManifest =
            serde_json::from_str(&raw).map_err(|source| SyncError::Json {
                context: "drive notoplus_vault_manifest.json",
                source,
            })?;
        Ok(Some(manifest))
    }

    /// Downloads UTF-8 file text by Google Drive file ID (`alt=media`).
    ///
    /// # Errors
    /// Returns `SyncError` on network, auth, or Drive HTTP error responses.
    pub async fn pull_text_file(&self, file_id: &str) -> SyncResult<String> {
        let mut url = append_path_segments(&self.endpoints.api_base, &["files", file_id])?;
        url.query_pairs_mut().append_pair("alt", "media");
        let res = self
            .send_authed(Method::GET, url.as_str(), None, None)
            .await?;
        res.text().await.map_err(Into::into)
    }

    /// Creates or updates a UTF-8 Drive file (`multipart` create or `media` patch) and returns its file ID.
    ///
    /// # Errors
    /// Returns `SyncError` on auth, transport, or Drive API upload failures.
    pub async fn upsert_text_file(
        &self,
        existing_id: Option<&str>,
        file_name: &str,
        mime_type: &str,
        body_text: &str,
    ) -> SyncResult<String> {
        let meta = self
            .upsert_text_file_with_meta(existing_id, file_name, mime_type, body_text)
            .await?;
        Ok(meta.map_or_else(
            || {
                existing_id
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(file_name)
                    .to_string()
            },
            |m| m.id,
        ))
    }

    async fn upsert_text_file_with_meta(
        &self,
        existing_id: Option<&str>,
        file_name: &str,
        mime_type: &str,
        body_text: &str,
    ) -> SyncResult<Option<DriveFileMeta>> {
        let known_id = match existing_id.filter(|s| !s.trim().is_empty()) {
            Some(id) => Some(id.to_string()),
            None => self.find_file(file_name).await?.map(|m| m.id),
        };
        let res = if let Some(file_id) = known_id {
            let mut url = append_path_segments(&self.endpoints.upload_base, &["files", &file_id])?;
            url.query_pairs_mut()
                .append_pair("uploadType", "media")
                .append_pair("fields", "id,name,modifiedTime,version,md5Checksum");
            let content_type = format!("{mime_type}; charset=UTF-8");
            self.send_authed(
                Method::PATCH,
                url.as_str(),
                Some(&content_type),
                Some(body_text.to_string()),
            )
            .await?
        } else {
            let (ct, multipart_body) =
                build_multipart_related_payload(file_name, mime_type, body_text);
            let mut url = append_path_segments(&self.endpoints.upload_base, &["files"])?;
            url.query_pairs_mut()
                .append_pair("uploadType", "multipart")
                .append_pair("fields", "id,name,modifiedTime,version,md5Checksum");
            self.send_authed(Method::POST, url.as_str(), Some(&ct), Some(multipart_body))
                .await?
        };
        let item: DriveFileItem = res.json().await.unwrap_or(DriveFileItem {
            id: None,
            name: None,
            modified_time: None,
            version: None,
            md5_checksum: None,
        });
        let Some(id) = item.id.filter(|s| !s.trim().is_empty()) else {
            return Ok(None);
        };
        let modified_time_ms = item
            .modified_time
            .as_deref()
            .and_then(|iso| chrono::DateTime::parse_from_rfc3339(iso).ok())
            .map(|dt| dt.timestamp_millis());
        Ok(Some(DriveFileMeta {
            id,
            name: item.name,
            modified_time_ms,
            version: item.version,
            md5_checksum: item.md5_checksum,
        }))
    }

    async fn upsert_json_file(&self, file_name: &str, json_body: &str) -> SyncResult<()> {
        let _ = self
            .upsert_text_file(None, file_name, "application/json", json_body)
            .await?;
        Ok(())
    }

    /// Moves a Google Drive file into Drive Trash (`{"trashed": true}`), ignoring `404 Not Found` if already removed.
    ///
    /// # Errors
    /// Returns `SyncError` on auth, transport, or non-404 Drive API errors.
    pub async fn trash_file(&self, file_id: &str) -> SyncResult<()> {
        let clean_id = file_id.trim();
        if clean_id.is_empty() {
            return Ok(());
        }
        let url = append_path_segments(&self.endpoints.api_base, &["files", clean_id])?;
        let res = self
            .send_authed(
                Method::PATCH,
                url.as_str(),
                Some("application/json"),
                Some(r#"{"trashed":true}"#.to_string()),
            )
            .await;
        match res {
            Ok(_) | Err(SyncError::HttpStatus { status: 404, .. }) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Finds or creates a Google Drive folder by exact name within the app's `drive.file` scope.
    ///
    /// # Errors
    /// Returns `SyncError` on auth, transport, or Drive API errors.
    pub async fn ensure_folder(&self, folder_name: &str) -> SyncResult<String> {
        let safe = escape_drive_query_literal(folder_name);
        let q = format!(
            "name='{safe}' and mimeType='application/vnd.google-apps.folder' and trashed=false"
        );
        let mut list_url = Url::parse(&format!("{}/files", self.endpoints.api_base))?;
        list_url
            .query_pairs_mut()
            .append_pair("q", &q)
            .append_pair("spaces", "drive")
            .append_pair("pageSize", "1")
            .append_pair("fields", "files(id,name)");
        let res = self
            .send_authed(Method::GET, list_url.as_str(), None, None)
            .await?;
        let data: DriveFilesResponse = res.json().await?;
        if let Some(id) = data
            .files
            .into_iter()
            .find_map(|f| f.id.filter(|s| !s.trim().is_empty()))
        {
            return Ok(id);
        }

        let mut create_url = append_path_segments(&self.endpoints.api_base, &["files"])?;
        create_url.query_pairs_mut().append_pair("fields", "id");
        let meta_body = serde_json::json!({
            "name": folder_name,
            "mimeType": "application/vnd.google-apps.folder",
        })
        .to_string();
        let created = self
            .send_authed(
                Method::POST,
                create_url.as_str(),
                Some("application/json; charset=UTF-8"),
                Some(meta_body),
            )
            .await?;
        let item: DriveFileItem = created.json().await?;
        item.id
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| SyncError::InvalidPayload {
                context: "drive create folder",
                detail: "missing folder id".to_string(),
            })
    }

    /// Uploads raw binary bytes into `parent_folder_id` via `multipart/related` and returns the Drive file ID.
    ///
    /// # Errors
    /// Returns `SyncError` on auth, transport, or Drive API upload failures.
    pub async fn upload_binary_in_folder(
        &self,
        parent_folder_id: &str,
        file_name: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> SyncResult<String> {
        let (ct, payload) = build_multipart_related_binary_payload(
            file_name,
            Some(parent_folder_id),
            mime_type,
            bytes,
        );
        let mut url = append_path_segments(&self.endpoints.upload_base, &["files"])?;
        url.query_pairs_mut()
            .append_pair("uploadType", "multipart")
            .append_pair("fields", "id");
        let res = send_authed_with_retry(
            &self.http,
            self.token_source.as_ref(),
            &self.retry_delays_ms,
            Method::POST,
            url.as_str(),
            AuthedBody::Bytes {
                content_type: Some(&ct),
                bytes: &payload,
            },
        )
        .await?;
        let item: DriveFileItem = res.json().await?;
        item.id
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| SyncError::InvalidPayload {
                context: "drive upload binary",
                detail: "missing uploaded file id".to_string(),
            })
    }

    /// Downloads raw binary bytes by Google Drive file ID (`alt=media`).
    ///
    /// # Errors
    /// Returns `SyncError` on network, auth, or Drive HTTP error responses.
    pub async fn download_binary_file(&self, file_id: &str) -> SyncResult<Vec<u8>> {
        let mut url = append_path_segments(&self.endpoints.api_base, &["files", file_id])?;
        url.query_pairs_mut().append_pair("alt", "media");
        let res = self
            .send_authed(Method::GET, url.as_str(), None, None)
            .await?;
        Ok(res.bytes().await?.to_vec())
    }
}
