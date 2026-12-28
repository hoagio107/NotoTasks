use thiserror::Error;

#[derive(Debug, Error, uniffi::Error)]
pub enum MobileError {
    #[error("Validation error: {detail}")]
    Validation { detail: String },

    #[error("Not found: {detail}")]
    NotFound { detail: String },

    #[error("Authentication required or failed: {detail}")]
    Auth { detail: String },

    #[error("Storage error: {detail}")]
    Storage { detail: String },

    #[error("Sync error: {detail}")]
    Sync { detail: String },

    #[error("Runtime error: {detail}")]
    Runtime { detail: String },
}

pub type MobileResult<T> = Result<T, MobileError>;

impl From<notoplus_domain::DomainError> for MobileError {
    fn from(value: notoplus_domain::DomainError) -> Self {
        match value {
            notoplus_domain::DomainError::TaskNotFound(id) => Self::NotFound { detail: id },
            other => Self::Validation {
                detail: other.to_string(),
            },
        }
    }
}

impl From<notoplus_storage::StorageError> for MobileError {
    fn from(value: notoplus_storage::StorageError) -> Self {
        Self::Storage {
            detail: value.to_string(),
        }
    }
}

impl From<notoplus_auth::AuthError> for MobileError {
    fn from(value: notoplus_auth::AuthError) -> Self {
        Self::Auth {
            detail: value.to_string(),
        }
    }
}

impl From<notoplus_sync::SyncError> for MobileError {
    fn from(value: notoplus_sync::SyncError) -> Self {
        match value {
            notoplus_sync::SyncError::Unauthorized
            | notoplus_sync::SyncError::GoogleTasksScopeRequired => Self::Auth {
                detail: value.to_string(),
            },
            other => Self::Sync {
                detail: other.to_string(),
            },
        }
    }
}

impl From<notoplus_platform::PlatformError> for MobileError {
    fn from(value: notoplus_platform::PlatformError) -> Self {
        Self::Runtime {
            detail: value.to_string(),
        }
    }
}

impl From<notoplus_sync::UpdateError> for MobileError {
    fn from(value: notoplus_sync::UpdateError) -> Self {
        match value {
            notoplus_sync::UpdateError::InvalidRepo(_)
            | notoplus_sync::UpdateError::InvalidVersion(_)
            | notoplus_sync::UpdateError::UntrustedUrl(_) => Self::Validation {
                detail: value.to_string(),
            },
            other => Self::Sync {
                detail: other.to_string(),
            },
        }
    }
}
