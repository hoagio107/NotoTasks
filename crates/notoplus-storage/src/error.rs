use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("JSON serialization error at {context}: {source}")]
    Json {
        context: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[error("Invalid vault path: {0}")]
    InvalidPath(String),

    #[error("Storage root directory unavailable")]
    MissingLocalDataDir,

    #[cfg(not(target_os = "android"))]
    #[error("File watcher error: {0}")]
    Watcher(#[from] notify::Error),

    #[cfg(target_os = "android")]
    #[error("File watcher error: {0}")]
    Watcher(String),
}

pub type StorageResult<T> = Result<T, StorageError>;
