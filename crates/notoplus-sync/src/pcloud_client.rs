use crate::error::{SyncError, SyncResult, sanitize_http_error_detail};
use crate::http_retry::{DEFAULT_BACKOFF_DELAYS_MS, shared_http_client};
use serde::Deserialize;
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PCloudEntry {
    pub file_id: Option<u64>,
    pub folder_id: Option<u64>,
    pub name: String,
    pub is_folder: bool,
    pub size: u64,
    pub hash: Option<u64>,
    pub modified: Option<String>,
}

impl PCloudEntry {
    /// Comparable optimistic-concurrency signature for detecting concurrent remote edits.
    #[must_use]
    pub fn revision_signature(&self) -> (Option<u64>, Option<u64>, u64, Option<String>) {
        (self.file_id, self.hash, self.size, self.modified.clone())
    }
}

#[derive(Deserialize)]
struct PCloudFolderMetadata {
    #[serde(default)]
    folderid: Option<u64>,
    #[serde(default)]
    contents: Vec<PCloudRawItem>,
}

#[derive(Deserialize)]
struct PCloudRawItem {
    #[serde(default)]
    fileid: Option<u64>,
    #[serde(default)]
    folderid: Option<u64>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    isfolder: bool,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    hash: Option<u64>,
    #[serde(default)]
    modified: Option<String>,
}

#[derive(Deserialize)]
struct PCloudFolderResp {
    #[serde(default)]
    result: i64,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    metadata: Option<PCloudFolderMetadata>,
}

#[derive(Deserialize)]
struct PCloudFileLinkResp {
    #[serde(default)]
    result: i64,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    hosts: Vec<String>,
    #[serde(default)]
    path: Option<String>,
}

#[derive(Deserialize)]
struct PCloudUploadResp {
    #[serde(default)]
    result: i64,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    metadata: Vec<PCloudRawItem>,
}

#[derive(Deserialize)]
struct PCloudDeleteResp {
    #[serde(default)]
    result: i64,
    #[serde(default)]
    error: Option<String>,
}

fn check_pcloud_result(result: i64, error: Option<String>) -> SyncResult<()> {
    if result == 0 {
        return Ok(());
    }
    if matches!(result, 1000 | 2000 | 2094 | 4000) {
        return Err(SyncError::Unauthorized);
    }
    let raw_msg = error.unwrap_or_else(|| "unknown pCloud API error".to_string());
    Err(SyncError::HttpStatus {
        status: if result >= 5000 { 502 } else { 400 },
        detail: format!("pCloud API error {result}: {raw_msg}"),
    })
}

fn is_allowed_pcloud_download_host(host: &str) -> bool {
    let lower = host.trim().to_ascii_lowercase();
    let bare = lower.split(':').next().unwrap_or("");
    bare == "pcloud.com"
        || bare.ends_with(".pcloud.com")
        || bare.ends_with(".pcloud.cdn")
        || bare.ends_with(".pcloud.link")
}

fn build_multipart_form_upload(file_name: &str, bytes: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("notoplus_pcloud_{}", uuid::Uuid::new_v4().simple());
    let safe_name = file_name.replace(['"', '\r', '\n'], "_");
    let header = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"{safe_name}\"\r\n\
         Content-Type: application/octet-stream\r\n\r\n"
    );
    let footer = format!("\r\n--{boundary}--\r\n");
    let mut body = Vec::with_capacity(header.len() + bytes.len() + footer.len());
    body.extend_from_slice(header.as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(footer.as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

pub struct PCloudClient {
    http: reqwest::Client,
    api_base: String,
    bearer_token: String,
    allow_http_download_for_tests: bool,
}

impl PCloudClient {
    /// Creates a `PCloudClient` targeting a regional pCloud API host (`api.pcloud.com` or `eapi.pcloud.com`).
    ///
    /// # Errors
    /// Returns `SyncError::Http` if building the HTTP client fails.
    pub fn new(api_hostname: &str, bearer_token: String) -> SyncResult<Self> {
        let http = shared_http_client()?;
        let base = if api_hostname.starts_with("http://") || api_hostname.starts_with("https://") {
            api_hostname.trim_end_matches('/').to_string()
        } else {
            format!("https://{}", api_hostname.trim_end_matches('/'))
        };
        let allow_http =
            base.starts_with("http://127.0.0.1") || base.starts_with("http://localhost");
        Ok(Self {
            http,
            api_base: base,
            bearer_token,
            allow_http_download_for_tests: allow_http,
        })
    }

    #[must_use]
    pub fn api_base(&self) -> &str {
        &self.api_base
    }

    fn endpoint_url(&self, method: &str) -> SyncResult<Url> {
        Url::parse(&format!("{}/{method}", self.api_base)).map_err(Into::into)
    }

    async fn send_get(&self, url: Url) -> SyncResult<reqwest::Response> {
        let mut last_status = 503_u16;
        let mut last_detail = String::new();
        for delay_opt in DEFAULT_BACKOFF_DELAYS_MS
            .iter()
            .copied()
            .map(Some)
            .chain(std::iter::once(None))
        {
            let res = self
                .http
                .get(url.clone())
                .bearer_auth(&self.bearer_token)
                .send()
                .await
                .map_err(|err| {
                    if err.is_connect() || err.is_timeout() {
                        SyncError::Offline(err.to_string())
                    } else {
                        SyncError::Http(err)
                    }
                })?;
            let status = res.status();
            let code = status.as_u16();
            if code == 401 {
                return Err(SyncError::Unauthorized);
            }
            if status.is_success() {
                return Ok(res);
            }
            last_status = code;
            last_detail = sanitize_http_error_detail(&res.text().await.unwrap_or_default());
            if matches!(code, 429 | 503)
                && let Some(delay_ms) = delay_opt
            {
                let delay = if self.allow_http_download_for_tests {
                    5
                } else {
                    delay_ms
                };
                tokio::time::sleep(Duration::from_millis(delay)).await;
                continue;
            }
            break;
        }
        Err(SyncError::HttpStatus {
            status: last_status,
            detail: last_detail,
        })
    }

    /// Ensures a direct child subfolder exists under `parent_folder_id` (`0` = App Folder root) and returns its folder ID.
    ///
    /// # Errors
    /// Returns `SyncError` on transport, auth, or pCloud API errors.
    pub async fn ensure_subfolder(&self, parent_folder_id: u64, name: &str) -> SyncResult<u64> {
        let mut url = self.endpoint_url("createfolderifnotexists")?;
        url.query_pairs_mut()
            .append_pair("folderid", &parent_folder_id.to_string())
            .append_pair("name", name);
        let res = self.send_get(url).await?;
        let parsed: PCloudFolderResp = res.json().await?;
        check_pcloud_result(parsed.result, parsed.error)?;
        parsed
            .metadata
            .and_then(|m| m.folderid)
            .ok_or_else(|| SyncError::InvalidPayload {
                context: "pcloud createfolderifnotexists",
                detail: "missing metadata.folderid".to_string(),
            })
    }

    /// Lists files and subfolders directly inside `folder_id`.
    ///
    /// # Errors
    /// Returns `SyncError` on transport, auth, or malformed JSON responses.
    pub async fn list_folder(&self, folder_id: u64) -> SyncResult<Vec<PCloudEntry>> {
        let mut url = self.endpoint_url("listfolder")?;
        url.query_pairs_mut()
            .append_pair("folderid", &folder_id.to_string());
        let res = self.send_get(url).await?;
        let parsed: PCloudFolderResp = res.json().await?;
        check_pcloud_result(parsed.result, parsed.error)?;
        let items = parsed
            .metadata
            .map_or_default(|m| m.contents)
            .into_iter()
            .map(|it| PCloudEntry {
                file_id: it.fileid,
                folder_id: it.folderid,
                name: it.name,
                is_folder: it.isfolder,
                size: it.size,
                hash: it.hash,
                modified: it.modified,
            })
            .collect();
        Ok(items)
    }

    /// Finds a non-folder file by exact `file_name` inside `folder_id`.
    ///
    /// # Errors
    /// Returns `SyncError` if listing the folder fails.
    pub async fn find_file_in_folder(
        &self,
        folder_id: u64,
        file_name: &str,
    ) -> SyncResult<Option<PCloudEntry>> {
        let entries = self.list_folder(folder_id).await?;
        Ok(entries
            .into_iter()
            .find(|e| !e.is_folder && e.name == file_name))
    }

    /// Downloads raw file bytes via `/getfilelink` + HTTPS GET.
    ///
    /// # Errors
    /// Returns `SyncError` on auth, transport, or invalid download link host.
    pub async fn download_bytes(&self, file_id: u64) -> SyncResult<Vec<u8>> {
        let mut url = self.endpoint_url("getfilelink")?;
        url.query_pairs_mut()
            .append_pair("fileid", &file_id.to_string());
        let res = self.send_get(url).await?;
        let parsed: PCloudFileLinkResp = res.json().await?;
        check_pcloud_result(parsed.result, parsed.error)?;
        let host = parsed
            .hosts
            .first()
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| SyncError::InvalidPayload {
                context: "pcloud getfilelink",
                detail: "missing download host".to_string(),
            })?;
        let path = parsed
            .path
            .as_deref()
            .filter(|p| p.starts_with('/'))
            .ok_or_else(|| SyncError::InvalidPayload {
                context: "pcloud getfilelink",
                detail: "missing download path".to_string(),
            })?;
        let dl_url = if self.allow_http_download_for_tests
            && (host.starts_with("127.0.0.1") || host.starts_with("localhost"))
        {
            format!("http://{host}{path}")
        } else {
            if !is_allowed_pcloud_download_host(host) {
                return Err(SyncError::InvalidPayload {
                    context: "pcloud getfilelink",
                    detail: format!("untrusted download host: {host}"),
                });
            }
            format!("https://{host}{path}")
        };
        let parsed_dl = Url::parse(&dl_url)?;
        if !self.allow_http_download_for_tests
            && parsed_dl
                .host_str()
                .is_none_or(|h| !is_allowed_pcloud_download_host(h))
        {
            return Err(SyncError::InvalidPayload {
                context: "pcloud getfilelink",
                detail: "download URL host failed allowlist validation".to_string(),
            });
        }
        let dl_res = self.http.get(parsed_dl).send().await.map_err(|err| {
            if err.is_connect() || err.is_timeout() {
                SyncError::Offline(err.to_string())
            } else {
                SyncError::Http(err)
            }
        })?;
        if !dl_res.status().is_success() {
            return Err(SyncError::HttpStatus {
                status: dl_res.status().as_u16(),
                detail: "pCloud file download failed".to_string(),
            });
        }
        Ok(dl_res.bytes().await?.to_vec())
    }

    /// Downloads a UTF-8 text file from pCloud by `file_id`.
    ///
    /// # Errors
    /// Returns `SyncError` on download or UTF-8 decoding errors.
    pub async fn download_text(&self, file_id: u64) -> SyncResult<String> {
        let bytes = self.download_bytes(file_id).await?;
        String::from_utf8(bytes).map_err(|err| SyncError::InvalidPayload {
            context: "pcloud utf8 text",
            detail: err.to_string(),
        })
    }

    /// Uploads (creates or overwrites) a file inside `folder_id` via `POST /uploadfile`.
    ///
    /// # Errors
    /// Returns `SyncError` on transport, auth, or pCloud API errors.
    pub async fn upload_bytes(
        &self,
        folder_id: u64,
        file_name: &str,
        bytes: &[u8],
    ) -> SyncResult<u64> {
        let entry = self
            .upload_bytes_with_meta(folder_id, file_name, bytes)
            .await?;
        Ok(entry.and_then(|m| m.file_id).unwrap_or(0))
    }

    /// Uploads a file inside `folder_id` and returns the post-upload `PCloudEntry` revision metadata.
    ///
    /// # Errors
    /// Returns `SyncError` on transport, auth, or pCloud API errors.
    pub async fn upload_bytes_with_meta(
        &self,
        folder_id: u64,
        file_name: &str,
        bytes: &[u8],
    ) -> SyncResult<Option<PCloudEntry>> {
        let mut url = self.endpoint_url("uploadfile")?;
        url.query_pairs_mut()
            .append_pair("folderid", &folder_id.to_string())
            .append_pair("nopartial", "1");
        let (content_type, body) = build_multipart_form_upload(file_name, bytes);
        let mut last_status = 503_u16;
        let mut last_detail = String::new();
        for delay_opt in DEFAULT_BACKOFF_DELAYS_MS
            .iter()
            .copied()
            .map(Some)
            .chain(std::iter::once(None))
        {
            let res = self
                .http
                .post(url.clone())
                .bearer_auth(&self.bearer_token)
                .header(reqwest::header::CONTENT_TYPE, content_type.clone())
                .body(body.clone())
                .send()
                .await
                .map_err(|err| {
                    if err.is_connect() || err.is_timeout() {
                        SyncError::Offline(err.to_string())
                    } else {
                        SyncError::Http(err)
                    }
                })?;
            let status = res.status();
            let code = status.as_u16();
            if code == 401 {
                return Err(SyncError::Unauthorized);
            }
            if status.is_success() {
                let parsed: PCloudUploadResp = res.json().await?;
                check_pcloud_result(parsed.result, parsed.error)?;
                return Ok(parsed.metadata.into_iter().next().map(|it| PCloudEntry {
                    file_id: it.fileid,
                    folder_id: it.folderid,
                    name: it.name,
                    is_folder: it.isfolder,
                    size: it.size,
                    hash: it.hash,
                    modified: it.modified,
                }));
            }
            last_status = code;
            last_detail = sanitize_http_error_detail(&res.text().await.unwrap_or_default());
            if matches!(code, 429 | 503)
                && let Some(delay_ms) = delay_opt
            {
                let delay = if self.allow_http_download_for_tests {
                    5
                } else {
                    delay_ms
                };
                tokio::time::sleep(Duration::from_millis(delay)).await;
                continue;
            }
            break;
        }
        Err(SyncError::HttpStatus {
            status: last_status,
            detail: last_detail,
        })
    }

    /// Deletes a pCloud file by `file_id` (moves to pCloud Trash), ignoring `2009` (not found).
    ///
    /// # Errors
    /// Returns `SyncError` on transport, auth, or unexpected pCloud API error codes.
    pub async fn delete_file(&self, file_id: u64) -> SyncResult<()> {
        let mut url = self.endpoint_url("deletefile")?;
        url.query_pairs_mut()
            .append_pair("fileid", &file_id.to_string());
        let res = self.send_get(url).await?;
        let parsed: PCloudDeleteResp = res.json().await?;
        if parsed.result == 0 || parsed.result == 2009 {
            return Ok(());
        }
        check_pcloud_result(parsed.result, parsed.error)
    }
}
