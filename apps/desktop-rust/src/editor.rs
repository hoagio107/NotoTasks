use gpui::{AppContext as _, Context, Entity, Window};
use gpui_component::input::InputState;
use notoplus_editor_core::{
    BlockDocument, BlockKind, CalloutTone, EditorHistory, EditorTransaction,
    detect_markdown_shortcut, document_to_markdown, markdown_to_document, parse_inline_markup,
};

pub(crate) mod blocks;
pub(crate) mod canvas;
pub(crate) mod drag_drop;
pub(crate) mod slash_menu;

use slash_menu::{SlashCommandKind, filtered_slash_commands, target_block_kind};

pub(crate) const MAX_RENDERED_BLOCKS: usize = 120;

pub(crate) struct BlockEditorState {
    pub(crate) history: EditorHistory,
    pub(crate) active_block_idx: Option<usize>,
    pub(crate) active_input: Entity<InputState>,
    pub(crate) pending_input_sync: Option<String>,
    pub(crate) pending_focus_active: bool,
    pub(crate) viewport_start: usize,
    pub(crate) slash_open: bool,
    pub(crate) slash_selected: usize,
    pub(crate) slash_filter: String,
    pub(crate) is_dirty: bool,
}

impl BlockEditorState {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<crate::shell::NotoShell>) -> Self {
        let active_input = cx.new(|input_cx| {
            InputState::new(window, input_cx)
                .placeholder("Type '/' for blocks or write Markdown...")
        });
        Self {
            history: EditorHistory::new(BlockDocument::empty_paragraph()),
            active_block_idx: Some(0),
            active_input,
            pending_input_sync: Some(String::new()),
            pending_focus_active: false,
            viewport_start: 0,
            slash_open: false,
            slash_selected: 0,
            slash_filter: String::new(),
            is_dirty: false,
        }
    }

    pub(crate) fn load_markdown(&mut self, markdown: &str) {
        let doc = markdown_to_document(markdown);
        let first_text = doc
            .blocks
            .first()
            .map_or_else(String::new, |b| b.kind.editable_text());
        self.history = EditorHistory::new(doc);
        self.active_block_idx = Some(0);
        self.pending_input_sync = Some(first_text);
        self.pending_focus_active = false;
        self.viewport_start = 0;
        self.slash_open = false;
        self.slash_filter.clear();
        self.slash_selected = 0;
        self.is_dirty = false;
    }

    pub(crate) fn to_markdown(&self) -> String {
        document_to_markdown(self.history.document())
    }

    pub(crate) fn sync_active_text_for_current_block(&mut self) {
        if let Some(idx) = self.active_block_idx
            && let Some(node) = self.history.document().blocks.get(idx)
        {
            self.pending_input_sync = Some(node.kind.editable_text());
        }
    }

    fn ensure_block_visible(&mut self, idx: usize) {
        let total = self.history.document().blocks.len();
        if total <= MAX_RENDERED_BLOCKS {
            self.viewport_start = 0;
            return;
        }
        if idx < self.viewport_start || idx >= self.viewport_start + MAX_RENDERED_BLOCKS {
            let max_start = total.saturating_sub(MAX_RENDERED_BLOCKS);
            self.viewport_start = idx.saturating_sub(MAX_RENDERED_BLOCKS / 3).min(max_start);
        }
    }

    pub(crate) fn focus_block(&mut self, idx: usize) {
        let total = self.history.document().blocks.len();
        if idx >= total {
            return;
        }
        self.active_block_idx = Some(idx);
        self.ensure_block_visible(idx);
        self.slash_open = false;
        self.slash_filter.clear();
        self.sync_active_text_for_current_block();
        self.pending_focus_active = true;
    }

    pub(crate) fn apply_live_input(&mut self, text: &str) -> bool {
        let Some(idx) = self.active_block_idx else {
            return false;
        };
        let Some(node) = self.history.document().blocks.get(idx).cloned() else {
            return false;
        };
        let is_user_edit = text != node.kind.editable_text();

        if is_user_edit
            && let Some(filter) = text.strip_prefix('/')
            && !filter.contains(' ')
        {
            self.slash_open = true;
            self.slash_filter = filter.to_string();
            self.slash_selected = 0;
            let updated_kind = update_kind_from_text(&node.kind, text);
            if updated_kind != node.kind
                && self
                    .history
                    .apply_coalesced_text_update(node.id, updated_kind)
                    .is_ok()
            {
                self.is_dirty = true;
            }
            return true;
        }
        self.slash_open = false;
        self.slash_filter.clear();

        if matches!(node.kind, BlockKind::Paragraph { .. })
            && let Some((target_kind, prefix_len)) = detect_markdown_shortcut(text)
            && self
                .history
                .apply(EditorTransaction::ConvertBlockKind {
                    block_id: node.id.clone(),
                    target_kind,
                    stripped_prefix_len: prefix_len,
                })
                .is_ok()
        {
            self.is_dirty = true;
            self.sync_active_text_for_current_block();
            return true;
        }

        let updated_kind = update_kind_from_text(&node.kind, text);
        if updated_kind != node.kind
            && self
                .history
                .apply_coalesced_text_update(node.id, updated_kind)
                .is_ok()
        {
            self.is_dirty = true;
            return true;
        }
        false
    }

    pub(crate) fn navigate_slash_menu(&mut self, delta: isize) -> bool {
        if !self.slash_open {
            return false;
        }
        let count = filtered_slash_commands(&self.slash_filter).len();
        if count == 0 {
            self.slash_selected = 0;
            return false;
        }
        if delta >= 0 {
            let step = usize::try_from(delta).unwrap_or(1);
            self.slash_selected = (self.slash_selected + step) % count;
        } else {
            let step = delta.unsigned_abs() % count;
            self.slash_selected = (self.slash_selected + count - step) % count;
        }
        true
    }

    pub(crate) fn handle_enter(&mut self) -> bool {
        if self.slash_open {
            let matches = filtered_slash_commands(&self.slash_filter);
            if let Some(spec) = matches.get(self.slash_selected).or_else(|| matches.first()) {
                self.apply_slash_command(spec.kind);
                return true;
            }
            self.slash_open = false;
            self.slash_filter.clear();
            return true;
        }
        self.split_active_block_on_enter()
    }

    pub(crate) fn delete_block(&mut self, idx: usize) -> bool {
        if let Ok(focus_id) = self
            .history
            .apply(EditorTransaction::DeleteBlock { index: idx })
        {
            self.is_dirty = true;
            self.slash_open = false;
            self.slash_filter.clear();
            self.focus_by_block_id(&focus_id);
            self.sync_active_text_for_current_block();
            self.pending_focus_active = true;
            return true;
        }
        false
    }

    fn focus_by_block_id(&mut self, block_id: &str) {
        let pos_opt = self
            .history
            .document()
            .blocks
            .iter()
            .position(|b| b.id == block_id);
        let len = self.history.document().blocks.len();
        if let Some(pos) = pos_opt {
            self.active_block_idx = Some(pos);
            self.ensure_block_visible(pos);
        } else if let Some(idx) = self.active_block_idx
            && idx >= len
        {
            let clamped = len.saturating_sub(1);
            self.active_block_idx = Some(clamped);
            self.ensure_block_visible(clamped);
        }
    }

    pub(crate) fn merge_active_with_previous(&mut self) -> bool {
        let Some(idx) = self.active_block_idx else {
            return false;
        };
        let Some(node) = self.history.document().blocks.get(idx).cloned() else {
            return false;
        };
        if matches!(
            node.kind,
            BlockKind::Attachment { .. } | BlockKind::Table { .. } | BlockKind::Divider
        ) || !node.kind.editable_text().is_empty()
        {
            return false;
        }
        if idx == 0 {
            if !matches!(node.kind, BlockKind::Paragraph { .. })
                && self
                    .history
                    .apply(EditorTransaction::ConvertBlockKind {
                        block_id: node.id,
                        target_kind: BlockKind::paragraph(""),
                        stripped_prefix_len: 0,
                    })
                    .is_ok()
            {
                self.is_dirty = true;
                self.sync_active_text_for_current_block();
                self.pending_focus_active = true;
                return true;
            }
            return false;
        }
        if let Ok(prev_id) = self
            .history
            .apply(EditorTransaction::MergeWithPrevious { block_id: node.id })
        {
            self.is_dirty = true;
            self.slash_open = false;
            self.slash_filter.clear();
            self.focus_by_block_id(&prev_id);
            self.sync_active_text_for_current_block();
            self.pending_focus_active = true;
            return true;
        }
        false
    }

    pub(crate) fn adjust_active_indent(&mut self, delta: i8) -> bool {
        let Some(idx) = self.active_block_idx else {
            return false;
        };
        let Some(node) = self.history.document().blocks.get(idx).cloned() else {
            return false;
        };
        if !matches!(
            node.kind,
            BlockKind::BulletItem { .. }
                | BlockKind::OrderedItem { .. }
                | BlockKind::CheckItem { .. }
        ) {
            return false;
        }
        let next_indent = if delta > 0 {
            node.indent.saturating_add(1).min(4)
        } else {
            node.indent.saturating_sub(1)
        };
        if next_indent == node.indent {
            return false;
        }
        if self
            .history
            .apply(EditorTransaction::UpdateBlock {
                block_id: node.id,
                kind: node.kind,
                indent: Some(next_indent),
            })
            .is_ok()
        {
            self.is_dirty = true;
            return true;
        }
        false
    }

    pub(crate) fn move_focus_vertical(&mut self, delta: isize) -> bool {
        let Some(idx) = self.active_block_idx else {
            return false;
        };
        let blocks = &self.history.document().blocks;
        let Some(node) = blocks.get(idx) else {
            return false;
        };
        if matches!(node.kind, BlockKind::Code { .. } | BlockKind::Table { .. })
            || node.kind.editable_text().contains('\n')
        {
            return false;
        }
        if delta < 0 && idx > 0 {
            self.focus_block(idx - 1);
            return true;
        }
        if delta > 0 && idx + 1 < blocks.len() {
            self.focus_block(idx + 1);
            return true;
        }
        false
    }

    pub(crate) fn split_active_block_on_enter(&mut self) -> bool {
        let Some(idx) = self.active_block_idx else {
            return false;
        };
        let Some(node) = self.history.document().blocks.get(idx).cloned() else {
            return false;
        };
        let byte_offset = node.kind.editable_text().len();
        if self
            .history
            .apply(EditorTransaction::SplitBlock {
                block_id: node.id,
                byte_offset,
                new_block_id: None,
            })
            .is_ok()
        {
            self.is_dirty = true;
            self.active_block_idx = Some(idx + 1);
            self.ensure_block_visible(idx + 1);
            self.slash_open = false;
            self.slash_filter.clear();
            self.sync_active_text_for_current_block();
            self.pending_focus_active = true;
            return true;
        }
        false
    }

    pub(crate) fn apply_slash_command(&mut self, cmd: SlashCommandKind) {
        let target = target_block_kind(cmd);
        let idx = self.active_block_idx.unwrap_or(0);
        if let Some(node) = self.history.document().blocks.get(idx).cloned() {
            let prefix_len = node.kind.editable_text().len();
            let applied = self.history.apply(EditorTransaction::ConvertBlockKind {
                block_id: node.id,
                target_kind: target,
                stripped_prefix_len: prefix_len,
            });
            if applied.is_ok() {
                self.is_dirty = true;
            }
        }
        self.slash_open = false;
        self.slash_filter.clear();
        self.sync_active_text_for_current_block();
        self.pending_focus_active = true;
    }

    pub(crate) fn undo(&mut self) -> bool {
        if let Some(focus_id) = self.history.undo() {
            self.is_dirty = true;
            self.slash_open = false;
            self.slash_filter.clear();
            self.focus_by_block_id(&focus_id);
            self.sync_active_text_for_current_block();
            true
        } else {
            false
        }
    }

    pub(crate) fn redo(&mut self) -> bool {
        if let Some(focus_id) = self.history.redo() {
            self.is_dirty = true;
            self.slash_open = false;
            self.slash_filter.clear();
            self.focus_by_block_id(&focus_id);
            self.sync_active_text_for_current_block();
            true
        } else {
            false
        }
    }
}

fn update_kind_from_text(existing: &BlockKind, text: &str) -> BlockKind {
    match existing {
        BlockKind::Paragraph { .. } => BlockKind::Paragraph {
            spans: parse_inline_markup(text),
        },
        BlockKind::Heading { level, .. } => BlockKind::Heading {
            level: *level,
            spans: parse_inline_markup(text),
        },
        BlockKind::BulletItem { .. } => BlockKind::BulletItem {
            spans: parse_inline_markup(text),
        },
        BlockKind::OrderedItem { index, .. } => BlockKind::OrderedItem {
            index: *index,
            spans: parse_inline_markup(text),
        },
        BlockKind::CheckItem { checked, .. } => BlockKind::CheckItem {
            checked: *checked,
            spans: parse_inline_markup(text),
        },
        BlockKind::Quote { .. } => BlockKind::Quote {
            spans: parse_inline_markup(text),
        },
        BlockKind::Callout { tone, title, .. } => BlockKind::Callout {
            tone: CalloutTone::from_marker(tone.gfm_tag()).unwrap_or(*tone),
            title: title.clone(),
            spans: parse_inline_markup(text),
        },
        BlockKind::Code { language, .. } => BlockKind::Code {
            language: language.clone(),
            content: text.to_string(),
        },
        BlockKind::Math { .. } => BlockKind::Math {
            latex: text.to_string(),
        },
        BlockKind::Table { .. } => parse_table_editable_text(text),
        BlockKind::Attachment { rel_path, kind, .. } => BlockKind::Attachment {
            rel_path: rel_path.clone(),
            alt: text.to_string(),
            kind: *kind,
        },
        other => other.clone(),
    }
}

fn parse_table_editable_text(text: &str) -> BlockKind {
    let mut lines = text.lines();
    let headers: Vec<String> = lines
        .next()
        .map(|line| {
            line.split('|')
                .map(|cell| cell.trim().to_string())
                .collect()
        })
        .filter(|cols: &Vec<String>| !cols.is_empty())
        .unwrap_or_else(|| vec!["Column 1".to_string()]);
    let col_count = headers.len().max(1);
    let mut rows = Vec::new();
    for line in lines {
        let mut cells: Vec<String> = line
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
        cells.resize(col_count, String::new());
        rows.push(cells);
    }
    BlockKind::Table { headers, rows }
}
