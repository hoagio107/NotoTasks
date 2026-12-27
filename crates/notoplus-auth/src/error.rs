use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Missing Google OAuth Desktop Client ID")]
    MissingClientId,

    #[error("OAuth state mismatch or missing authorization code")]
    InvalidState,

    #[error("Google sign-in was cancelled by the user")]
    Cancelled,

    #[error("Timed out waiting for Google sign-in callback")]
    Timeout,

    #[error("Google OAuth rejected authorization: {0}")]
    OAuthRejected(String),

    #[error("No refresh token available; please sign in with Google again")]
    MissingRefreshToken,

    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("URL error: {0}")]
    Url(#[from] url::ParseError),

    #[error("JSON serialization error ({context}): {source}")]
    Json {
        context: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Platform error: {0}")]
    Platform(#[from] notoplus_platform::PlatformError),

    #[error("Storage error: {0}")]
    Storage(#[from] notoplus_storage::StorageError),

    #[error("No active Google account session")]
    NoActiveSession,

    #[error("Workspace name cannot be empty")]
    EmptyWorkspaceName,

    #[error("Workspace `{0}` was not found for the active account")]
    WorkspaceNotFound(String),

    #[error("Account `{0}` was not found")]
    AccountNotFound(String),

    #[error("Saved credentials for `{0}` have expired or been removed; please sign in again")]
    AccountCredentialsExpired(String),
}

pub type AuthResult<T> = Result<T, AuthError>;
