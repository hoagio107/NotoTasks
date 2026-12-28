use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("Authentication error: {0}")]
    Auth(#[from] notoplus_auth::AuthError),

    #[error("Storage error: {0}")]
    Storage(#[from] notoplus_storage::StorageError),

    #[error("Platform error: {0}")]
    Platform(#[from] notoplus_platform::PlatformError),

    #[error("Sync already in progress")]
    SyncInProgress,

    #[error(
        "Remote {provider} data changed concurrently after {attempts} attempts; please retry sync"
    )]
    RemoteRevisionConflict {
        provider: &'static str,
        attempts: u8,
    },

    #[error("Device appears offline or cloud endpoint is unreachable: {0}")]
    Offline(String),

    #[error("Cloud API authorization failed (HTTP 401); please reconnect your account")]
    Unauthorized,

    #[error("Google Tasks permission scope was not granted")]
    GoogleTasksScopeRequired,

    #[error("Cloud API returned HTTP {status}: {detail}")]
    HttpStatus { status: u16, detail: String },

    #[error("Invalid remote payload ({context}): {detail}")]
    InvalidPayload {
        context: &'static str,
        detail: String,
    },

    #[error("HTTP client error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("URL error: {0}")]
    Url(#[from] url::ParseError),

    #[error("JSON error ({context}): {source}")]
    Json {
        context: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type SyncResult<T> = Result<T, SyncError>;

#[derive(Deserialize)]
struct ApiErrorEnvelope {
    error: Option<ApiErrorInner>,
}

#[derive(Deserialize)]
struct ApiErrorInner {
    message: Option<String>,
    status: Option<String>,
}

/// Sanitizes an HTTP error response body so tokens or bulky HTML pages never leak into errors or logs.
#[must_use]
pub(crate) fn sanitize_http_error_detail(raw: &str) -> String {
    if let Ok(env) = serde_json::from_str::<ApiErrorEnvelope>(raw)
        && let Some(inner) = env.error
    {
        let status = inner.status.unwrap_or_default();
        let msg = inner.message.unwrap_or_default();
        if !status.is_empty() || !msg.is_empty() {
            return if status.is_empty() {
                truncate_detail(&msg, 180)
            } else {
                truncate_detail(&format!("{status}: {msg}"), 180)
            };
        }
    }
    truncate_detail(raw.trim(), 180)
}

fn truncate_detail(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}...")
    } else {
        head
    }
}
