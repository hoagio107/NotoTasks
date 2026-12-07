pub mod drive_client;
pub mod error;
pub mod google_tasks_client;
pub mod google_tasks_mapper;
pub mod google_tasks_sync;
mod http_retry;
pub mod manual_sync;
pub mod reconciler;
pub mod state;
pub mod vault_sync;

#[cfg(test)]
mod unit_tests;

pub use drive_client::{
    AccessTokenSource, DRIVE_DATA_FILE_NAME, DRIVE_VAULT_MANIFEST_NAME, DriveClient,
    DriveEndpoints, DriveFileMeta, DriveVaultManifest, DriveVaultNoteManifestEntry,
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
    AuthTokenSourceAdapter, ManualSyncEndpoints, ManualSyncParams, run_manual_sync_async,
    run_manual_sync_with_clients,
};
pub use reconciler::{DriveReconcileResult, TOMBSTONE_TTL_MS, reconcile_tasks_sync_data};
pub use state::{DirtyTracker, SyncFlightGuard, SyncReport, SyncSingleFlight};
pub use vault_sync::{VaultSyncOutcome, sha256_hex, sync_vault_markdown_files};
