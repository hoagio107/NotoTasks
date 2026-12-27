pub mod error;
pub mod manifest;
pub mod persistence;
pub mod watcher;

#[cfg(test)]
mod unit_tests;

pub use error::{StorageError, StorageResult};
pub use manifest::{
    ResolvedWorkspace, WorkspaceManifestInput, default_local_data_root, resolve_default_workspace,
    resolve_workspace_from_root, write_active_workspace_manifest,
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
pub use watcher::{WatchSignal, WorkspaceWatcher};
