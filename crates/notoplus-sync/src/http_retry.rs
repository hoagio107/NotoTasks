use crate::drive_client::AccessTokenSource;
use crate::error::{SyncError, SyncResult, sanitize_http_error_detail};
use reqwest::Method;
use reqwest::header::HeaderMap;
use std::sync::OnceLock;
use std::time::Duration;

pub(crate) const HTTP_TIMEOUT_SECS: u64 = 20;
pub(crate) const DEFAULT_BACKOFF_DELAYS_MS: [u64; 2] = [400, 1200];
pub(crate) const MAX_RETRY_AFTER_MS: u64 = 5_000;

static SHARED_HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

/// Returns a process-wide pooled `reqwest::Client` reusing TLS sessions and keep-alive sockets.
///
/// # Errors
/// Returns `SyncError::Http` only if building the initial client fails.
pub(crate) fn shared_http_client() -> SyncResult<reqwest::Client> {
    if let Some(client) = SHARED_HTTP_CLIENT.get() {
        return Ok(client.clone());
    }
    let built = reqwest::Client::builder()
        .timeout(Duration::from_secs(HTTP_TIMEOUT_SECS))
        .pool_max_idle_per_host(6)
        .build()?;
    Ok(SHARED_HTTP_CLIENT.get_or_init(|| built).clone())
}

pub(crate) fn map_reqwest_err(err: reqwest::Error) -> SyncError {
    if err.is_connect() || err.is_timeout() {
        SyncError::Offline(err.to_string())
    } else {
        SyncError::Http(err)
    }
}

/// Parses an HTTP `Retry-After` integer-seconds header, capping at `MAX_RETRY_AFTER_MS`.
pub(crate) fn parse_retry_after_ms(headers: &HeaderMap, default_ms: u64) -> u64 {
    let Some(raw) = headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
    else {
        return default_ms.min(MAX_RETRY_AFTER_MS);
    };
    raw.trim()
        .parse::<u64>()
        .ok()
        .map_or(default_ms, |secs| secs.saturating_mul(1_000))
        .min(MAX_RETRY_AFTER_MS)
}

pub(crate) enum AuthedBody<'a> {
    None,
    Raw {
        content_type: Option<&'a str>,
        text: &'a str,
    },
    Bytes {
        content_type: Option<&'a str>,
        bytes: &'a [u8],
    },
    Json(&'a serde_json::Value),
}

/// Sends an authenticated HTTP request with one `401` token refresh retry and bounded `429`/`503` backoff.
///
/// # Errors
/// Returns `SyncError::Unauthorized`, `SyncError::Offline`, `SyncError::HttpStatus`, or `SyncError::Http`.
pub(crate) async fn send_authed_with_retry(
    http: &reqwest::Client,
    token_source: &dyn AccessTokenSource,
    retry_delays_ms: &[u64; 2],
    method: Method,
    url: &str,
    body: AuthedBody<'_>,
) -> SyncResult<reqwest::Response> {
    let mut refreshed_auth = false;
    let mut transient_retries = 0_usize;

    loop {
        let token = token_source.access_token(refreshed_auth).await?;
        let mut req = http.request(method.clone(), url).bearer_auth(token);
        match body {
            AuthedBody::None => {}
            AuthedBody::Raw { content_type, text } => {
                if let Some(ct) = content_type {
                    req = req.header(reqwest::header::CONTENT_TYPE, ct);
                }
                req = req.body(text.to_string());
            }
            AuthedBody::Bytes {
                content_type,
                bytes,
            } => {
                if let Some(ct) = content_type {
                    req = req.header(reqwest::header::CONTENT_TYPE, ct);
                }
                req = req.body(bytes.to_vec());
            }
            AuthedBody::Json(json) => {
                req = req.json(json);
            }
        }
        let res = req.send().await.map_err(map_reqwest_err)?;
        let status = res.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            if !refreshed_auth {
                refreshed_auth = true;
                continue;
            }
            return Err(SyncError::Unauthorized);
        }
        if (status == reqwest::StatusCode::TOO_MANY_REQUESTS
            || status == reqwest::StatusCode::SERVICE_UNAVAILABLE)
            && let Some(&default_ms) = retry_delays_ms.get(transient_retries)
        {
            transient_retries += 1;
            let wait_ms = parse_retry_after_ms(res.headers(), default_ms);
            tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            continue;
        }
        if !status.is_success() {
            let raw = res.text().await.unwrap_or_default();
            return Err(SyncError::HttpStatus {
                status: status.as_u16(),
                detail: sanitize_http_error_detail(&raw),
            });
        }
        return Ok(res);
    }
}
