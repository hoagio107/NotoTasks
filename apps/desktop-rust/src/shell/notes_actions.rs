use crate::editor::BlockEditorState;
use crate::editor::slash_menu::SlashCommandKind;
use crate::shell::NotoShell;
use crate::shell::sidebar::NavSection;
use chrono::Utc;
use gpui::{Context, Window};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{DiaryEntry, FolderNode, NoteDocument};
use notoplus_editor_core::{
    AttachmentKind, BlockKind, EditorTransaction, export_clean_markdown, export_safe_html,
};
use notoplus_platform::{open_vault_attachment, pick_attachment_file, pick_export_save_file};
use notoplus_storage::{
    VaultSearchIndex, clear_diary_pin, create_markdown_note, create_note_from_template,
    create_workspace_folder, delete_diary_entry, delete_markdown_note_permanently,
    import_attachment, is_diary_pin_configured, list_diary_entries, list_templates,
    load_all_vault_documents, move_workspace_entry, save_diary_entry_atomic,
    save_markdown_template, scan_workspace_tree, set_diary_pin, set_markdown_note_trashed,
    summarize_vault, toggle_markdown_note_favorite, update_markdown_note_content, verify_diary_pin,
};
use std::path::Path;
use uuid::Uuid;

pub(crate) struct LoadedVaultContent {
    pub(crate) active_notes: Vec<NoteDocument>,
    pub(crate) trashed_notes: Vec<NoteDocument>,
    pub(crate) templates: Vec<NoteDocument>,
    pub(crate) tree: Vec<FolderNode>,
    pub(crate) diary_entries: Vec<DiaryEntry>,
    pub(crate) is_pin_configured: bool,
}

pub(crate) fn load_vault_content_blocking(vault_dir: &Path) -> LoadedVaultContent {
    let all = load_all_vault_documents(vault_dir).unwrap_or_default();
    let mut active_notes = Vec::new();
    let mut trashed_notes = Vec::new();
    for doc in all {
        if doc.meta.is_trashed.unwrap_or(false) {
            trashed_notes.push(doc);
        } else if !doc.meta.is_template.unwrap_or(false) {
            active_notes.push(doc);
        }
    }
    active_notes.sort_by_key(|a| std::cmp::Reverse(a.meta.updated_at));
    trashed_notes.sort_by_key(|a| std::cmp::Reverse(a.meta.updated_at));
    let templates = list_templates(vault_dir).unwrap_or_default();
    let tree = scan_workspace_tree(vault_dir).unwrap_or_default();
    let diary_entries = list_diary_entries(vault_dir).unwrap_or_default();
    let is_pin_configured = is_diary_pin_configured(vault_dir);
    LoadedVaultContent {
        active_notes,
        trashed_notes,
        templates,
        tree,
        diary_entries,
        is_pin_configured,
    }
}

fn reindex_and_summarize(vault_dir: &Path) {
    if let Ok(mut idx) = VaultSearchIndex::open_for_vault(vault_dir)
        && let Err(err) = idx.sync_vault(vault_dir)
    {
        log::warn!("Vault FTS5 reindex warning: {err}");
    }
}

impl NotoShell {
    pub(crate) fn active_editor(&self) -> &BlockEditorState {
        if self.active_section == NavSection::Diary {
            &self.diary_editor
        } else {
            &self.notes_editor
        }
    }

    pub(crate) fn active_editor_mut(&mut self) -> &mut BlockEditorState {
        if self.active_section == NavSection::Diary {
            &mut self.diary_editor
        } else {
            &mut self.notes_editor
        }
    }

    pub(crate) fn flush_editor_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(title) = self.notes_ui.pending_title_sync.take() {
            self.notes_ui
                .note_title_input
                .update(cx, |s, c| s.set_value(title, window, c));
        }
        if let Some((title, loc)) = self.diary_ui.pending_fields_sync.take() {
            self.diary_ui
                .title_input
                .update(cx, |s, c| s.set_value(title, window, c));
            self.diary_ui
                .location_input
                .update(cx, |s, c| s.set_value(loc, window, c));
        }
        for ed in [&mut self.notes_editor, &mut self.diary_editor] {
            if let Some(val) = ed.pending_input_sync.take() {
                ed.active_input
                    .update(cx, |s, c| s.set_value(val, window, c));
            }
            if ed.pending_focus_active {
                ed.pending_focus_active = false;
                ed.active_input.update(cx, |s, c| s.focus(window, c));
            }
        }
    }

    pub(crate) fn apply_loaded_vault_content(
        &mut self,
        content: LoadedVaultContent,
        cx: &mut Context<Self>,
    ) {
        self.notes_ui.all_notes = content.active_notes;
        self.notes_ui.trashed_notes = content.trashed_notes;
        self.notes_ui.templates = content.templates;
        self.notes_ui.workspace_tree = content.tree;
        self.diary_ui.entries = content.diary_entries;
        self.diary_ui.is_pin_configured = content.is_pin_configured;
        if self.diary_ui.force_locked_preview {
            self.diary_ui.is_unlocked = false;
        } else if !content.is_pin_configured {
            self.diary_ui.is_unlocked = true;
        }

        if self.notes_ui.active_note().is_none()
            && let Some(first) = self.notes_ui.all_notes.first()
        {
            let rel = first.meta.rel_path.clone();
            self.open_note_by_rel_path(&rel, cx);
        }
        if self.notes_ui.preserve_slash_once {
            self.notes_editor.slash_open = true;
            self.notes_ui.preserve_slash_once = false;
        }
        if self.diary_ui.active_entry().is_none()
            && let Some(first) = self.diary_ui.entries.first().cloned()
        {
            self.select_diary_entry(&first.id, cx);
        }
        if self.delete_preview_mode == crate::shell::DeletePreviewMode::ConfirmDeleteOnLoad {
            self.delete_preview_mode = crate::shell::DeletePreviewMode::Normal;
            if let Some(trashed) = self.notes_ui.trashed_notes.first() {
                self.notes_ui.pending_purge_rel_path = Some(trashed.meta.rel_path.clone());
            }
            if let Some(entry) = self.diary_ui.entries.first() {
                self.diary_ui.pending_delete_id = Some(entry.id.clone());
            }
        }
    }

    pub(crate) fn refresh_vault_content_async(&self, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let (content, summary) = async_cx
                .background_executor()
                .spawn(async move {
                    reindex_and_summarize(&vault_dir);
                    let content = load_vault_content_blocking(&vault_dir);
                    let summary = summarize_vault(&vault_dir).unwrap_or_default();
                    (content, summary)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.vault_summary = summary;
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn open_note_by_rel_path(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        if self.notes_editor.is_dirty && self.notes_ui.active_rel_path.as_deref() != Some(rel_path)
        {
            self.save_active_note(cx);
        }
        let Some(doc) = self
            .notes_ui
            .all_notes
            .iter()
            .find(|n| n.meta.rel_path == rel_path)
            .cloned()
        else {
            return;
        };
        if self.notes_ui.active_rel_path.is_some() {
            self.notes_ui.show_move_menu = false;
        }
        self.notes_ui.active_rel_path = Some(doc.meta.rel_path.clone());
        self.notes_ui.pending_title_sync = Some(doc.meta.title.clone());
        self.notes_editor.load_markdown(&doc.body_markdown);
        self.refresh_backlinks_async(doc.meta.id, doc.meta.title, cx);
        cx.notify();
    }

    pub(crate) fn open_note_by_id(&mut self, note_id: &str, cx: &mut Context<Self>) {
        if let Some(doc) = self
            .notes_ui
            .all_notes
            .iter()
            .find(|n| n.meta.id == note_id)
            .cloned()
        {
            self.active_section = NavSection::AllDocs;
            self.open_note_by_rel_path(&doc.meta.rel_path, cx);
        }
    }

    fn refresh_backlinks_async(&self, note_id: String, note_title: String, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let backlinks = async_cx
                .background_executor()
                .spawn(async move {
                    VaultSearchIndex::open_for_vault(&vault_dir)
                        .and_then(|idx| idx.incoming_backlinks(&note_id, &note_title))
                        .unwrap_or_default()
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.notes_ui.incoming_backlinks = backlinks;
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn focus_note_block_by_id(
        &mut self,
        block_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(idx) = self
            .notes_editor
            .history
            .document()
            .blocks
            .iter()
            .position(|b| b.id == block_id)
        {
            self.notes_editor.focus_block(idx);
            self.flush_editor_inputs(window, cx);
            cx.notify();
        }
    }

    pub(crate) fn create_new_markdown_note(&mut self, cx: &mut Context<Self>) {
        if self.notes_editor.is_dirty {
            self.save_active_note(cx);
        }
        let vault_dir = self.active_vault_path();
        let folder = self.notes_ui.selected_folder.clone();
        let title = "Untitled Note".to_string();
        let body = "# Untitled Note\n\n";
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let created = async_cx
                .background_executor()
                .spawn(async move {
                    let doc = create_markdown_note(&vault_dir, folder.as_deref(), &title, body);
                    reindex_and_summarize(&vault_dir);
                    (doc, load_vault_content_blocking(&vault_dir))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(created.1, inner_cx);
                if let Ok(doc) = created.0 {
                    shell.active_section = NavSection::AllDocs;
                    shell.open_note_by_rel_path(&doc.meta.rel_path, inner_cx);
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn create_folder_from_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .notes_ui
            .new_folder_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        self.notes_ui
            .new_folder_input
            .update(cx, |s, c| s.set_value("", window, c));
        let vault_dir = self.active_vault_path();
        let parent = self.notes_ui.selected_folder.clone();
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = create_workspace_folder(&vault_dir, parent.as_deref(), &name);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(res, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_active_note(&mut self, cx: &mut Context<Self>) {
        let Some(rel_path) = self.notes_ui.active_rel_path.clone() else {
            return;
        };
        let title = self
            .notes_ui
            .note_title_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let effective_title = if title.is_empty() {
            "Untitled".to_string()
        } else {
            title
        };
        let markdown = self.notes_editor.to_markdown();
        self.notes_editor.is_dirty = false;
        self.auto_save_seq = self.auto_save_seq.wrapping_add(1);
        self.notes_save_in_flight = self.notes_save_in_flight.saturating_add(1);
        let _ = self.dirty_tracker.mark_dirty();
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    let saved = update_markdown_note_content(
                        &vault_dir,
                        &rel_path,
                        &effective_title,
                        &markdown,
                    );
                    reindex_and_summarize(&vault_dir);
                    (saved, load_vault_content_blocking(&vault_dir))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.notes_save_in_flight = shell.notes_save_in_flight.saturating_sub(1);
                shell.apply_loaded_vault_content(outcome.1, inner_cx);
                if let Ok(doc) = outcome.0 {
                    shell.refresh_backlinks_async(doc.meta.id, doc.meta.title, inner_cx);
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_note_favorite(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let rel = rel_path.to_string();
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = toggle_markdown_note_favorite(&vault_dir, &rel);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn trash_note(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let rel = rel_path.to_string();
        if self.notes_ui.active_rel_path.as_deref() == Some(rel_path) {
            self.notes_ui.active_rel_path = None;
            self.notes_ui.show_move_menu = false;
            self.notes_editor.is_dirty = false;
        }
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = set_markdown_note_trashed(&vault_dir, &rel, true);
                    reindex_and_summarize(&vault_dir);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn restore_trashed_note(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let rel = rel_path.to_string();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = set_markdown_note_trashed(&vault_dir, &rel, false);
                    reindex_and_summarize(&vault_dir);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_trashed_note_forever(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let rel = rel_path.to_string();
        self.notes_ui.pending_purge_rel_path = None;
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = delete_markdown_note_permanently(&vault_dir, &rel);
                    reindex_and_summarize(&vault_dir);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn move_note_to_folder(
        &mut self,
        rel_path: &str,
        target_folder: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if self.notes_editor.is_dirty && self.notes_ui.active_rel_path.as_deref() == Some(rel_path)
        {
            self.save_active_note(cx);
        }
        let vault_dir = self.active_vault_path();
        let old_rel = rel_path.to_string();
        let target = target_folder.map(str::to_string);
        let was_active = self.notes_ui.active_rel_path.as_deref() == Some(rel_path);
        self.notes_ui.show_move_menu = false;
        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    let res = move_workspace_entry(&vault_dir, &old_rel, target.as_deref());
                    if res.is_ok() {
                        reindex_and_summarize(&vault_dir);
                    }
                    (res, load_vault_content_blocking(&vault_dir))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match outcome.0 {
                    Ok(new_rel) => {
                        let _ = shell.dirty_tracker.mark_dirty();
                        if was_active {
                            shell.notes_ui.active_rel_path = Some(new_rel);
                        }
                        shell.status_note = None;
                    }
                    Err(err) => {
                        shell.status_note = Some(err.to_string());
                    }
                }
                shell.apply_loaded_vault_content(outcome.1, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_active_note_as_template(&mut self, cx: &mut Context<Self>) {
        let title = self
            .notes_ui
            .note_title_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let body = self.notes_editor.to_markdown();
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = save_markdown_template(&vault_dir, &title, &body);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn instantiate_template_note(
        &mut self,
        title: &str,
        body_markdown: &str,
        cx: &mut Context<Self>,
    ) {
        let vault_dir = self.active_vault_path();
        let t = title.to_string();
        let body = body_markdown.to_string();
        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move {
                    let doc = create_note_from_template(&vault_dir, None, &t, &body);
                    reindex_and_summarize(&vault_dir);
                    (doc, load_vault_content_blocking(&vault_dir))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(res.1, inner_cx);
                if let Ok(doc) = res.0 {
                    shell.active_section = NavSection::AllDocs;
                    shell.open_note_by_rel_path(&doc.meta.rel_path, inner_cx);
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn export_active_note(&mut self, as_html: bool, cx: &mut Context<Self>) {
        let Some(note) = self.notes_ui.active_note() else {
            return;
        };
        let title = if note.meta.title.trim().is_empty() {
            "note".to_string()
        } else {
            note.meta.title.clone()
        };
        let doc = self.notes_editor.history.document().clone();
        let (default_name, label, ext, content) = if as_html {
            (
                format!("{title}.html"),
                "HTML Document",
                "html",
                export_safe_html(&title, &doc),
            )
        } else {
            (
                format!("{title}.md"),
                "Markdown",
                "md",
                export_clean_markdown(&title, &doc),
            )
        };
        cx.spawn(async move |this, async_cx| {
            let written = async_cx
                .background_executor()
                .spawn(async move {
                    let picked = pick_export_save_file("Export Note", &default_name, label, &[ext])
                        .ok()
                        .flatten()?;
                    std::fs::write(&picked, content.as_bytes()).ok()?;
                    Some(picked.display().to_string())
                })
                .await;
            if let Some(dest) = written {
                let _ = this.update(async_cx, |shell, inner_cx| {
                    shell.status_note = Some(format!("Exported to {dest}"));
                    inner_cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn editor_focus_block(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_editor_mut().focus_block(idx);
        self.flush_editor_inputs(window, cx);
        cx.notify();
    }

    pub(crate) fn editor_move_block(
        &mut self,
        from_idx: usize,
        to_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from_idx == to_idx {
            return;
        }
        let ed = self.active_editor_mut();
        if ed
            .history
            .apply(EditorTransaction::MoveBlock {
                from_index: from_idx,
                to_index: to_idx,
                new_indent: None,
            })
            .is_ok()
        {
            ed.is_dirty = true;
            ed.focus_block(to_idx);
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn editor_toggle_checkbox(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ed = self.active_editor_mut();
        if let Some(node) = ed.history.document().blocks.get(idx).cloned()
            && let BlockKind::CheckItem { checked, spans } = node.kind
            && ed
                .history
                .apply(EditorTransaction::UpdateBlock {
                    block_id: node.id,
                    kind: BlockKind::CheckItem {
                        checked: !checked,
                        spans,
                    },
                    indent: None,
                })
                .is_ok()
        {
            ed.is_dirty = true;
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn editor_toggle_slash_menu(&mut self, cx: &mut Context<Self>) {
        let ed = self.active_editor_mut();
        ed.slash_open = !ed.slash_open;
        ed.slash_filter.clear();
        ed.slash_selected = 0;
        cx.notify();
    }

    pub(crate) fn editor_apply_slash_command(
        &mut self,
        cmd: SlashCommandKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_editor_mut().apply_slash_command(cmd);
        self.flush_editor_inputs(window, cx);
        self.schedule_local_auto_save(cx);
        cx.notify();
    }

    pub(crate) fn editor_undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_editor_mut().undo() {
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn editor_redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_editor_mut().redo() {
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn editor_delete_block(
        &mut self,
        idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_editor_mut().delete_block(idx) {
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn editor_merge_with_previous(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.active_editor_mut().merge_active_with_previous() {
            self.flush_editor_inputs(window, cx);
            self.schedule_local_auto_save(cx);
            cx.notify();
            return true;
        }
        false
    }

    pub(crate) fn editor_adjust_indent(&mut self, delta: i8, cx: &mut Context<Self>) -> bool {
        if self.active_editor_mut().adjust_active_indent(delta) {
            self.schedule_local_auto_save(cx);
            cx.notify();
            return true;
        }
        false
    }

    pub(crate) fn editor_move_focus_vertical(
        &mut self,
        delta: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.active_editor_mut().move_focus_vertical(delta) {
            self.flush_editor_inputs(window, cx);
            cx.notify();
            return true;
        }
        false
    }

    pub(crate) fn editor_shift_viewport(&mut self, start: usize, cx: &mut Context<Self>) {
        let ed = self.active_editor_mut();
        let max_start = ed
            .history
            .document()
            .blocks
            .len()
            .saturating_sub(crate::editor::MAX_RENDERED_BLOCKS);
        ed.viewport_start = start.min(max_start);
        cx.notify();
    }

    pub(crate) fn editor_open_attachment(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        if let Err(err) = open_vault_attachment(&vault_dir, rel_path) {
            self.status_note = Some(err.to_string());
            cx.notify();
        }
    }

    pub(crate) fn schedule_local_auto_save(&mut self, cx: &mut Context<Self>) {
        self.auto_save_seq = self.auto_save_seq.wrapping_add(1);
        let seq = self.auto_save_seq;
        cx.spawn(async move |this, async_cx| {
            async_cx
                .background_executor()
                .timer(std::time::Duration::from_millis(1600))
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                if shell.auto_save_seq != seq {
                    return;
                }
                if shell.notes_editor.is_dirty {
                    shell.save_active_note(inner_cx);
                }
                if shell.diary_editor.is_dirty {
                    shell.save_active_diary_entry(inner_cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn flush_dirty_editors_blocking(&mut self, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        self.auto_save_seq = self.auto_save_seq.wrapping_add(1);
        if (self.notes_editor.is_dirty || self.notes_save_in_flight > 0)
            && let Some(rel_path) = self.notes_ui.active_rel_path.clone()
        {
            let title = self
                .notes_ui
                .note_title_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let effective = if title.is_empty() {
                "Untitled".to_string()
            } else {
                title
            };
            let markdown = self.notes_editor.to_markdown();
            if update_markdown_note_content(&vault_dir, &rel_path, &effective, &markdown).is_ok() {
                self.notes_editor.is_dirty = false;
                let _ = self.dirty_tracker.mark_dirty();
            }
        }
        if (self.diary_editor.is_dirty || self.diary_save_in_flight > 0)
            && let Some(existing) = self.diary_ui.active_entry().cloned()
        {
            let title = self
                .diary_ui
                .title_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let loc_str = self
                .diary_ui
                .location_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let updated = DiaryEntry {
                id: existing.id,
                title: if title.is_empty() {
                    "Diary".to_string()
                } else {
                    title
                },
                emotion: self.diary_ui.selected_emotion.clone(),
                weather: self.diary_ui.selected_weather.clone(),
                location: (!loc_str.is_empty()).then(|| serde_json::json!({ "name": loc_str })),
                tags: existing.tags,
                created_at: existing.created_at,
                updated_at: Utc::now().timestamp_millis(),
                body_markdown: self.diary_editor.to_markdown(),
                extra: existing.extra,
            };
            if save_diary_entry_atomic(&vault_dir, &updated).is_ok() {
                self.diary_editor.is_dirty = false;
                let _ = self.dirty_tracker.mark_dirty();
            }
        }
    }

    pub(crate) fn editor_append_table_row(&mut self, block_idx: usize, cx: &mut Context<Self>) {
        let ed = self.active_editor_mut();
        if let Some(node) = ed.history.document().blocks.get(block_idx).cloned()
            && let BlockKind::Table { headers, mut rows } = node.kind
        {
            rows.push(vec!["Item".to_string(); headers.len().max(1)]);
            if ed
                .history
                .apply(EditorTransaction::UpdateBlock {
                    block_id: node.id,
                    kind: BlockKind::Table { headers, rows },
                    indent: None,
                })
                .is_ok()
            {
                ed.is_dirty = true;
                if ed.active_block_idx == Some(block_idx) {
                    ed.sync_active_text_for_current_block();
                }
                self.schedule_local_auto_save(cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn editor_append_table_col(&mut self, block_idx: usize, cx: &mut Context<Self>) {
        let ed = self.active_editor_mut();
        if let Some(node) = ed.history.document().blocks.get(block_idx).cloned()
            && let BlockKind::Table {
                mut headers,
                mut rows,
            } = node.kind
        {
            let col_num = headers.len() + 1;
            headers.push(format!("Col {col_num}"));
            for r in &mut rows {
                r.push(String::new());
            }
            if ed
                .history
                .apply(EditorTransaction::UpdateBlock {
                    block_id: node.id,
                    kind: BlockKind::Table { headers, rows },
                    indent: None,
                })
                .is_ok()
            {
                ed.is_dirty = true;
                if ed.active_block_idx == Some(block_idx) {
                    ed.sync_active_text_for_current_block();
                }
                self.schedule_local_auto_save(cx);
                cx.notify();
            }
        }
    }

    pub(crate) fn editor_attach_file(&mut self, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let insert_idx = self
            .active_editor()
            .active_block_idx
            .map_or(0, |idx| idx + 1);
        let is_diary = self.active_section == NavSection::Diary;
        cx.spawn(async move |this, async_cx| {
            let imported = async_cx
                .background_executor()
                .spawn(async move {
                    let src = pick_attachment_file("Select Attachment", None)
                        .ok()
                        .flatten()?;
                    let alt = src
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("attachment")
                        .to_string();
                    let rel = import_attachment(&vault_dir, &src).ok()?;
                    Some((rel, alt))
                })
                .await;
            if let Some((rel_path, alt)) = imported {
                let _ = this.update(async_cx, |shell, inner_cx| {
                    let kind = AttachmentKind::from_path(&rel_path);
                    let ed = if is_diary {
                        &mut shell.diary_editor
                    } else {
                        &mut shell.notes_editor
                    };
                    let node = notoplus_editor_core::BlockNode::new(BlockKind::Attachment {
                        rel_path,
                        alt,
                        kind,
                    });
                    if ed
                        .history
                        .apply(EditorTransaction::InsertBlock {
                            index: insert_idx.min(ed.history.document().blocks.len()),
                            node,
                        })
                        .is_ok()
                    {
                        ed.is_dirty = true;
                    }
                    shell.schedule_local_auto_save(inner_cx);
                    inner_cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn unlock_diary_with_pin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pin = self.diary_ui.pin_input.read(cx).value().to_string();
        let strings = desktop_strings_for(self.locale);
        let vault_dir = self.active_vault_path();
        if verify_diary_pin(&vault_dir, &pin).unwrap_or(false) {
            self.diary_ui.is_unlocked = true;
            self.diary_ui.force_locked_preview = false;
            self.diary_ui.pin_error = None;
            self.diary_ui
                .pin_input
                .update(cx, |s, c| s.set_value("", window, c));
        } else {
            self.diary_ui.pin_error = Some(strings.diary_pin_invalid.to_string());
        }
        cx.notify();
    }

    pub(crate) fn apply_diary_pin_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pin = self.diary_ui.pin_input.read(cx).value().trim().to_string();
        let strings = desktop_strings_for(self.locale);
        let vault_dir = self.active_vault_path();
        if self.diary_ui.is_pin_configured {
            if clear_diary_pin(&vault_dir, &pin).unwrap_or(false) {
                self.diary_ui.is_pin_configured = false;
                self.diary_ui.show_set_pin_form = false;
                self.diary_ui.pin_error = None;
                self.diary_ui
                    .pin_input
                    .update(cx, |s, c| s.set_value("", window, c));
            } else {
                self.diary_ui.pin_error = Some(strings.diary_pin_invalid.to_string());
            }
        } else if pin.len() < 4 {
            self.diary_ui.pin_error = Some(strings.diary_pin_too_short.to_string());
        } else if set_diary_pin(&vault_dir, &pin).is_ok() {
            self.diary_ui.is_pin_configured = true;
            self.diary_ui.show_set_pin_form = false;
            self.diary_ui.pin_error = None;
            self.diary_ui
                .pin_input
                .update(cx, |s, c| s.set_value("", window, c));
        }
        cx.notify();
    }

    pub(crate) fn select_diary_entry(&mut self, entry_id: &str, cx: &mut Context<Self>) {
        if self.diary_editor.is_dirty && self.diary_ui.active_entry_id.as_deref() != Some(entry_id)
        {
            self.save_active_diary_entry(cx);
        }
        let Some(entry) = self
            .diary_ui
            .entries
            .iter()
            .find(|e| e.id == entry_id)
            .cloned()
        else {
            return;
        };
        self.diary_ui.active_entry_id = Some(entry.id);
        self.diary_ui.pending_delete_id = None;
        self.diary_ui.selected_emotion = if entry.emotion.is_empty() {
            "happy".to_string()
        } else {
            entry.emotion
        };
        self.diary_ui.selected_weather = entry.weather;
        let loc = entry
            .location
            .as_ref()
            .and_then(|v| v.get("name").and_then(|n| n.as_str()))
            .unwrap_or("")
            .to_string();
        self.diary_ui.pending_fields_sync = Some((entry.title, loc));
        self.diary_editor.load_markdown(&entry.body_markdown);
        cx.notify();
    }

    pub(crate) fn create_new_diary_entry(&mut self, cx: &mut Context<Self>) {
        if self.diary_editor.is_dirty {
            self.save_active_diary_entry(cx);
        }
        let now_ms = Utc::now().timestamp_millis();
        let entry = DiaryEntry {
            id: format!("diary-{}", Uuid::new_v4()),
            title: "Nhật ký hôm nay".to_string(),
            emotion: self.diary_ui.selected_emotion.clone(),
            weather: self.diary_ui.selected_weather.clone(),
            location: None,
            tags: Vec::new(),
            created_at: now_ms,
            updated_at: now_ms,
            body_markdown: "## Highlights\n\n- ".to_string(),
            extra: std::collections::BTreeMap::new(),
        };
        let eid = entry.id.clone();
        let vault_dir = self.active_vault_path();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = save_diary_entry_atomic(&vault_dir, &entry);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                shell.select_diary_entry(&eid, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn save_active_diary_entry(&mut self, cx: &mut Context<Self>) {
        let Some(existing) = self.diary_ui.active_entry().cloned() else {
            return;
        };
        let title = self
            .diary_ui
            .title_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let loc_str = self
            .diary_ui
            .location_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let updated = DiaryEntry {
            id: existing.id,
            title: if title.is_empty() {
                "Diary".to_string()
            } else {
                title
            },
            emotion: self.diary_ui.selected_emotion.clone(),
            weather: self.diary_ui.selected_weather.clone(),
            location: (!loc_str.is_empty()).then(|| serde_json::json!({ "name": loc_str })),
            tags: existing.tags,
            created_at: existing.created_at,
            updated_at: Utc::now().timestamp_millis(),
            body_markdown: self.diary_editor.to_markdown(),
            extra: existing.extra,
        };
        let vault_dir = self.active_vault_path();
        self.diary_editor.is_dirty = false;
        self.auto_save_seq = self.auto_save_seq.wrapping_add(1);
        self.diary_save_in_flight = self.diary_save_in_flight.saturating_add(1);
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = save_diary_entry_atomic(&vault_dir, &updated);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.diary_save_in_flight = shell.diary_save_in_flight.saturating_sub(1);
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn delete_diary_entry_by_id(&mut self, id: &str, cx: &mut Context<Self>) {
        let vault_dir = self.active_vault_path();
        let entry_id = id.to_string();
        self.diary_ui.pending_delete_id = None;
        if self.diary_ui.active_entry_id.as_deref() == Some(id) {
            self.diary_ui.active_entry_id = None;
            self.diary_editor.is_dirty = false;
        }
        let _ = self.dirty_tracker.mark_dirty();
        cx.spawn(async move |this, async_cx| {
            let content = async_cx
                .background_executor()
                .spawn(async move {
                    let _ = delete_diary_entry(&vault_dir, &entry_id);
                    load_vault_content_blocking(&vault_dir)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.apply_loaded_vault_content(content, inner_cx);
                inner_cx.notify();
            });
        })
        .detach();
    }
}
