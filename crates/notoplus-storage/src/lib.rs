pub mod diary_fs;
pub mod error;
pub mod manifest;
pub mod markdown_vault;
pub mod notes_fs;
pub mod persistence;
pub mod search_index;
pub mod watcher;

#[cfg(test)]
mod unit_tests;

pub use diary_fs::{
    clear_diary_pin, delete_diary_entry, is_diary_pin_configured, list_diary_entries,
    save_diary_entry_atomic, set_diary_pin, verify_diary_pin,
};
pub use error::{StorageError, StorageResult};
pub use manifest::{
    ResolvedWorkspace, default_local_data_root, resolve_default_workspace,
    resolve_workspace_from_root,
};
pub use markdown_vault::{
    extract_inline_tags, extract_plain_text_from_blocknote, extract_wiki_links,
    parse_markdown_note, serialize_markdown_note,
};
pub use notes_fs::{
    VaultIndexFile, create_markdown_note, create_note_from_template, create_vault_backup,
    create_workspace_folder, delete_markdown_note_permanently, ensure_vault_structure,
    import_attachment, list_templates, load_all_vault_documents, move_workspace_entry,
    read_note_document, rename_workspace_entry, save_markdown_note_atomic, save_markdown_template,
    scan_workspace_tree, set_markdown_note_trashed, summarize_vault, toggle_markdown_note_favorite,
    update_markdown_note_content,
};
pub use persistence::{
    atomic_write_bytes, load_tasks_snapshot, load_widget_config, save_tasks_snapshot,
    save_widget_config,
};
pub use search_index::{VaultSearchIndex, normalize_search_text};
pub use watcher::{WatchSignal, WorkspaceWatcher};
