use std::sync::OnceLock;
use tokio::runtime::Runtime;

static SHARED_RUNTIME: OnceLock<Result<Runtime, String>> = OnceLock::new();

/// Returns the shared lightweight Tokio runtime for Google OAuth, sync HTTP, and async I/O.
///
/// # Errors
/// Returns an error string if initializing the Tokio worker pool fails.
pub(crate) fn shared_tokio_runtime() -> Result<&'static Runtime, String> {
    SHARED_RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("notoplus-tokio")
                .enable_all()
                .build()
                .map_err(|err| format!("Failed initializing shared Tokio runtime: {err}"))
        })
        .as_ref()
        .map_err(Clone::clone)
}
