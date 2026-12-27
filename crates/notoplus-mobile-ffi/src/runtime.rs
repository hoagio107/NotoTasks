use crate::error::{MobileError, MobileResult};
use chrono::Utc;
use notoplus_domain::models::LocaleMode;
use std::sync::OnceLock;
use tokio::runtime::{Builder, Runtime};

static MOBILE_TOKIO_RT: OnceLock<Result<Runtime, String>> = OnceLock::new();

/// Returns a lazily initialized lightweight multi-thread Tokio runtime (2 workers) for Android FFI.
///
/// # Errors
/// Returns `MobileError::Runtime` if Tokio fails to initialize.
pub(crate) fn shared_mobile_runtime() -> MobileResult<&'static Runtime> {
    let entry = MOBILE_TOKIO_RT.get_or_init(|| {
        Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("notoplus-mobile-rt")
            .enable_all()
            .build()
            .map_err(|err| format!("Failed to initialize mobile Tokio runtime: {err}"))
    });
    match entry {
        Ok(rt) => Ok(rt),
        Err(msg) => Err(MobileError::Runtime {
            detail: msg.clone(),
        }),
    }
}

#[must_use]
pub(crate) fn now_epoch_ms() -> i64 {
    Utc::now().timestamp_millis()
}

#[must_use]
pub(crate) fn parse_locale(code: &str) -> LocaleMode {
    if code.trim().eq_ignore_ascii_case("en") {
        LocaleMode::En
    } else {
        LocaleMode::Vi
    }
}
