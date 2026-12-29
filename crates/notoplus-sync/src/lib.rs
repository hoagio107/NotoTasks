pub mod attachments_sync;
pub mod drive_client;
pub mod error;
pub mod google_tasks_client;
pub mod google_tasks_mapper;
pub mod google_tasks_sync;
mod http_retry;
pub mod manual_sync;
pub mod pcloud_client;
pub mod pcloud_tasks_sync;
pub mod reconciler;
pub mod state;
pub mod updater;

#[cfg(test)]
mod unit_tests;

pub use attachments_sync::{
    DRIVE_ATTACHMENTS_FOLDER_NAME, PCLOUD_ATTACHMENTS_SUBFOLDER, PROVIDER_TAG_GDRIVE,
    PROVIDER_TAG_PCLOUD, ensure_attachment_downloaded_drive, ensure_attachment_downloaded_pcloud,
    upload_pending_drive_attachments, upload_pending_pcloud_attachments,
};
pub use drive_client::{
    AccessTokenSource, AuthTokenSourceAdapter, DRIVE_DATA_FILE_NAME, DRIVE_VAULT_MANIFEST_NAME,
    DriveClient, DriveEndpoints, DriveFileMeta, DriveVaultManifest, DriveVaultNoteManifestEntry,
};
pub use error::{SyncError, SyncResult};
pub use google_tasks_client::{
    GoogleListTasksOptions, GoogleTaskListResource, GoogleTaskMutationPayload, GoogleTaskResource,
    GoogleTasksApi, GoogleTasksEndpoints, GoogleTasksHttpClient,
};
pub use google_tasks_sync::{
    GOOGLE_TASKS_COMPLETED_LOOKBACK_MS, GoogleTaskLinkEntry, GoogleTaskListMapping,
    GoogleTaskTargetType, GoogleTasksSyncConfig, GoogleTasksSyncInput, GoogleTasksSyncResult,
    GoogleTasksSyncStats, load_google_tasks_sync_config, merge_discovered_google_lists,
    save_google_tasks_sync_config, sync_google_tasks_two_way,
};
pub use manual_sync::{
    ManualSyncEndpoints, ManualSyncParams, run_manual_sync_async, run_manual_sync_cached_async,
    run_manual_sync_with_clients,
};
pub use pcloud_client::{PCloudClient, PCloudEntry};
pub use pcloud_tasks_sync::{
    sync_tasks_via_pcloud_and_gtasks, sync_tasks_via_pcloud_and_gtasks_cached,
};
pub use reconciler::{DriveReconcileResult, TOMBSTONE_TTL_MS, reconcile_tasks_sync_data};
pub use state::{
    AUTO_SYNC_DEBOUNCE_MS, AUTO_SYNC_FOCUS_COOLDOWN_MS, AUTO_SYNC_GTASKS_POLL_MS,
    AUTO_SYNC_POLL_MS, AutoSyncRuntimeState, CachedSyncOutcome, DirtyTracker, SyncFlightGuard,
    SyncRemoteCache, SyncReport, SyncSingleFlight, tasks_file_stamp,
};
pub use updater::{
    AUTO_UPDATE_CHECK_COOLDOWN_MS, DEFAULT_UPDATE_REPO, ReleaseAssetKind, ReleaseInfo, SemVer,
    StagedUpdate, UpdateCheckOutcome, UpdateError, check_latest_android_github_release_async,
    check_latest_github_release_async, check_latest_github_release_blocking, compute_sha256_hex,
    download_and_stage_update_async, download_and_stage_update_blocking,
    download_and_verify_update_to_dir_async, is_nsis_installed, is_trusted_github_url,
    launch_staged_update, parse_github_android_release_json, parse_github_release_json,
    parse_sha256sums, validate_github_repo,
};
