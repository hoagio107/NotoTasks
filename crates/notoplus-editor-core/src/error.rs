use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditorError {
    #[error("Block not found: {0}")]
    BlockNotFound(String),

    #[error("Invalid block index: {0}")]
    InvalidIndex(usize),

    #[error("Cannot merge first block with previous block")]
    CannotMergeFirstBlock,

    #[error("Markdown codec error: {0}")]
    Codec(String),
}

pub type EditorResult<T> = Result<T, EditorError>;
