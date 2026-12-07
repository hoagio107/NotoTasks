use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Platform operation failed ({operation}): {detail}")]
    Operation {
        operation: &'static str,
        detail: String,
    },
}

pub type PlatformResult<T> = Result<T, PlatformError>;
