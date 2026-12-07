use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum WidgetError {
    #[error(transparent)]
    Domain(#[from] notoplus_domain::DomainError),

    #[error(transparent)]
    Storage(#[from] notoplus_storage::StorageError),

    #[error(transparent)]
    Platform(#[from] notoplus_platform::PlatformError),
}

pub(crate) type WidgetResult<T> = Result<T, WidgetError>;
