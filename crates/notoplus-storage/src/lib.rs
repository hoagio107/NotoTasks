pub mod attachments;
pub mod error;
pub mod manifest;
pub mod persistence;
pub mod vault_isolation;
pub mod watcher;

#[cfg(test)]
mod unit_tests;

pub use attachments::{
    ATTACHMENTS_DIR_NAME, attachments_dir_for_tasks_path, attachments_dir_for_vault,
    copy_vault_attachments, delete_attachment_file, existing_local_attachment_path,
    gc_unreferenced_attachments, resolve_attachment_path, sha256_hex, store_attachment_bytes,
    store_attachment_from_path, write_downloaded_attachment,
};
pub use error::{StorageError, StorageResult};
pub use manifest::{
    ResolvedWorkspace, WorkspaceManifestInput, default_local_data_root,
    recover_stale_workspace_tasks_path, resolve_default_workspace, resolve_workspace_from_root,
    write_active_workspace_manifest,
};
pub use persistence::{
    atomic_write_bytes, ensure_vault_structure, load_desktop_prefs, load_tasks_snapshot,
    load_widget_config, merge_desktop_prefs_three_way, merge_desktop_prefs_three_way_at,
    merge_desktop_prefs_three_way_hlc, merge_local_desktop_prefs_onto_disk,
    resolve_local_hlc_node_id, save_desktop_prefs, save_desktop_prefs_merged_locked,
    save_desktop_prefs_three_way_locked, save_desktop_prefs_three_way_locked_at,
    save_desktop_prefs_three_way_locked_hlc, save_tasks_snapshot, save_widget_config,
    stamp_changed_desktop_prefs_fields, stamp_changed_desktop_prefs_fields_hlc,
    update_desktop_prefs_locked,
};
pub use vault_isolation::{
    DEFAULT_MAX_TASK_BACKUPS, PendingOnboardingMarker, VaultDataSummary, VaultProfileKey,
    claim_legacy_vault_if_unowned, clear_pending_onboarding_marker, create_rotating_tasks_backup,
    inspect_vault_data, is_legacy_vault_claimed, load_pending_onboarding_marker,
    merge_local_vault_into_target, resolve_nototasks_fallback_vault_dir,
    save_pending_onboarding_marker, vault_dir_for_profile, wipe_cloud_profile_vault_cache,
};
pub use watcher::{WatchSignal, WorkspaceWatcher};
