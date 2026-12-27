use thiserror::Error;

#[derive(Debug, Error)]
pub enum D2dError {
    #[error("Graphics initialization failed ({context}): {detail}")]
    Graphics {
        context: &'static str,
        detail: String,
    },

    #[error("Window operation failed ({context}): {detail}")]
    Window {
        context: &'static str,
        detail: String,
    },

    #[error("Image export failed: {0}")]
    ImageExport(String),

    #[error("Platform error: {0}")]
    Platform(#[from] notoplus_platform::PlatformError),
}

pub type D2dResult<T> = Result<T, D2dError>;
