use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("Task not found: {0}")]
    TaskNotFound(String),

    #[error("Invalid date or time value: {0}")]
    InvalidSchedule(String),

    #[error("Validation error: {0}")]
    Validation(String),
}

pub type DomainResult<T> = Result<T, DomainError>;
