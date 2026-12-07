use crate::error::{EditorError, EditorResult};
use crate::model::{BlockDocument, BlockKind, BlockNode, parse_inline_markup};
use uuid::Uuid;

const MAX_HISTORY_STEPS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorTransaction {
    InsertBlock {
        index: usize,
        node: BlockNode,
    },
    DeleteBlock {
        index: usize,
    },
    UpdateBlock {
        block_id: String,
        kind: BlockKind,
        indent: Option<u8>,
    },
    MoveBlock {
        from_index: usize,
        to_index: usize,
        new_indent: Option<u8>,
    },
    SplitBlock {
        block_id: String,
        byte_offset: usize,
        new_block_id: Option<String>,
    },
    MergeWithPrevious {
        block_id: String,
    },
    ConvertBlockKind {
        block_id: String,
        target_kind: BlockKind,
        stripped_prefix_len: usize,
    },
}

#[derive(Debug, Clone)]
struct HistorySnapshot {
    doc: BlockDocument,
    focus_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EditorHistory {
    past: Vec<HistorySnapshot>,
    future: Vec<HistorySnapshot>,
    doc: BlockDocument,
    current_focus: Option<String>,
    last_coalesced_block_id: Option<String>,
}

impl Default for EditorHistory {
    fn default() -> Self {
        Self::new(BlockDocument::empty_paragraph())
    }
}

impl EditorHistory {
    #[must_use]
    pub fn new(mut initial: BlockDocument) -> Self {
        initial.ensure_non_empty();
        let current_focus = initial.blocks.first().map(|b| b.id.clone());
        Self {
            past: Vec::new(),
            future: Vec::new(),
            doc: initial,
            current_focus,
            last_coalesced_block_id: None,
        }
    }

    #[must_use]
    pub const fn document(&self) -> &BlockDocument {
        &self.doc
    }

    #[must_use]
    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    #[must_use]
    pub const fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Applies an immutable transaction onto the document, returning the resulting focused block ID.
    ///
    /// # Errors
    /// Returns `EditorError` if block IDs or indices are out of bounds or merge preconditions fail.
    pub fn apply(&mut self, tx: EditorTransaction) -> EditorResult<String> {
        let undo_focus = match &tx {
            EditorTransaction::UpdateBlock { block_id, .. }
            | EditorTransaction::ConvertBlockKind { block_id, .. }
            | EditorTransaction::SplitBlock { block_id, .. }
            | EditorTransaction::MergeWithPrevious { block_id } => Some(block_id.clone()),
            EditorTransaction::MoveBlock { from_index, .. }
            | EditorTransaction::DeleteBlock { index: from_index } => {
                self.doc.blocks.get(*from_index).map(|b| b.id.clone())
            }
            EditorTransaction::InsertBlock { index, .. } => {
                self.current_focus.clone().or_else(|| {
                    self.doc
                        .blocks
                        .get(index.saturating_sub(1))
                        .map(|b| b.id.clone())
                })
            }
        };
        let mut next = self.doc.clone();
        let focus_id = apply_tx_to_doc(&mut next, tx)?;
        next.ensure_non_empty();

        let prev_doc = std::mem::replace(&mut self.doc, next);
        self.current_focus = Some(focus_id.clone());
        self.past.push(HistorySnapshot {
            doc: prev_doc,
            focus_id: undo_focus,
        });
        if self.past.len() > MAX_HISTORY_STEPS {
            let drain_count = self.past.len() - MAX_HISTORY_STEPS;
            self.past.drain(0..drain_count);
        }
        self.future.clear();
        self.last_coalesced_block_id = None;
        Ok(focus_id)
    }

    /// Updates a block's kind while coalescing consecutive text edits on the same block into one undo step.
    ///
    /// # Errors
    /// Returns `EditorError::BlockNotFound` if `block_id` does not exist.
    pub fn apply_coalesced_text_update(
        &mut self,
        block_id: String,
        kind: BlockKind,
    ) -> EditorResult<String> {
        if self.last_coalesced_block_id.as_deref() == Some(block_id.as_str())
            && !self.past.is_empty()
        {
            let idx = find_index_by_id(&self.doc, &block_id)?;
            self.doc.blocks[idx].kind = kind;
            self.current_focus = Some(block_id.clone());
            self.future.clear();
            return Ok(block_id);
        }
        let focused = self.apply(EditorTransaction::UpdateBlock {
            block_id,
            kind,
            indent: None,
        })?;
        self.last_coalesced_block_id = Some(focused.clone());
        Ok(focused)
    }

    /// Reverts the most recent transaction if history is non-empty, returning the restored focused block ID.
    pub fn undo(&mut self) -> Option<String> {
        let prev = self.past.pop()?;
        let current = HistorySnapshot {
            doc: std::mem::replace(&mut self.doc, prev.doc),
            focus_id: std::mem::replace(&mut self.current_focus, prev.focus_id),
        };
        self.future.push(current);
        self.last_coalesced_block_id = None;
        self.current_focus
            .clone()
            .or_else(|| self.doc.blocks.first().map(|b| b.id.clone()))
    }

    /// Re-applies the most recently undone transaction if redo stack is non-empty.
    pub fn redo(&mut self) -> Option<String> {
        let next = self.future.pop()?;
        let current = HistorySnapshot {
            doc: std::mem::replace(&mut self.doc, next.doc),
            focus_id: std::mem::replace(&mut self.current_focus, next.focus_id),
        };
        self.past.push(current);
        self.last_coalesced_block_id = None;
        self.current_focus
            .clone()
            .or_else(|| self.doc.blocks.first().map(|b| b.id.clone()))
    }
}

fn find_index_by_id(doc: &BlockDocument, block_id: &str) -> EditorResult<usize> {
    doc.blocks
        .iter()
        .position(|b| b.id == block_id)
        .ok_or_else(|| EditorError::BlockNotFound(block_id.to_string()))
}

fn clamp_char_boundary(s: &str, offset: usize) -> usize {
    let mut pos = offset.min(s.len());
    while pos > 0 && !s.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}

fn apply_tx_to_doc(doc: &mut BlockDocument, tx: EditorTransaction) -> EditorResult<String> {
    match tx {
        EditorTransaction::InsertBlock { index, node } => {
            if index > doc.blocks.len() {
                return Err(EditorError::InvalidIndex(index));
            }
            let id = node.id.clone();
            doc.blocks.insert(index, node);
            Ok(id)
        }
        EditorTransaction::DeleteBlock { index } => {
            if index >= doc.blocks.len() {
                return Err(EditorError::InvalidIndex(index));
            }
            doc.blocks.remove(index);
            doc.ensure_non_empty();
            let target = index.min(doc.blocks.len().saturating_sub(1));
            Ok(doc.blocks[target].id.clone())
        }
        EditorTransaction::UpdateBlock {
            block_id,
            kind,
            indent,
        } => {
            let idx = find_index_by_id(doc, &block_id)?;
            doc.blocks[idx].kind = kind;
            if let Some(level) = indent {
                doc.blocks[idx].indent = level.min(4);
            }
            Ok(block_id)
        }
        EditorTransaction::MoveBlock {
            from_index,
            to_index,
            new_indent,
        } => apply_move(doc, from_index, to_index, new_indent),
        EditorTransaction::SplitBlock {
            block_id,
            byte_offset,
            new_block_id,
        } => apply_split(doc, &block_id, byte_offset, new_block_id),
        EditorTransaction::MergeWithPrevious { block_id } => apply_merge(doc, &block_id),
        EditorTransaction::ConvertBlockKind {
            block_id,
            target_kind,
            stripped_prefix_len,
        } => apply_convert(doc, &block_id, target_kind, stripped_prefix_len),
    }
}

fn apply_move(
    doc: &mut BlockDocument,
    from_index: usize,
    to_index: usize,
    new_indent: Option<u8>,
) -> EditorResult<String> {
    if from_index >= doc.blocks.len() {
        return Err(EditorError::InvalidIndex(from_index));
    }
    let mut node = doc.blocks.remove(from_index);
    if let Some(level) = new_indent {
        node.indent = level.min(4);
    }
    let target = to_index.min(doc.blocks.len());
    let id = node.id.clone();
    doc.blocks.insert(target, node);
    Ok(id)
}

fn next_continuation_kind(cur: &BlockKind, right_text: &str) -> BlockKind {
    let spans = parse_inline_markup(right_text);
    match cur {
        BlockKind::BulletItem { .. } => BlockKind::BulletItem { spans },
        BlockKind::OrderedItem { index, .. } => BlockKind::OrderedItem {
            index: index.saturating_add(1),
            spans,
        },
        BlockKind::CheckItem { .. } => BlockKind::CheckItem {
            checked: false,
            spans,
        },
        BlockKind::Quote { .. } if !right_text.is_empty() => BlockKind::Quote { spans },
        _ => BlockKind::Paragraph { spans },
    }
}

fn apply_split(
    doc: &mut BlockDocument,
    block_id: &str,
    byte_offset: usize,
    new_block_id: Option<String>,
) -> EditorResult<String> {
    let idx = find_index_by_id(doc, block_id)?;
    let current = &doc.blocks[idx];
    let text = current.kind.editable_text();
    let split_at = clamp_char_boundary(&text, byte_offset);
    let (left, right) = text.split_at(split_at);

    let updated_left = current.kind.with_editable_text(left);
    let next_kind = next_continuation_kind(&current.kind, right);
    let next_indent = current.indent;
    let new_id = new_block_id.unwrap_or_else(|| Uuid::new_v4().to_string());

    doc.blocks[idx].kind = updated_left;
    doc.blocks.insert(
        idx + 1,
        BlockNode {
            id: new_id.clone(),
            kind: next_kind,
            indent: next_indent,
        },
    );
    Ok(new_id)
}

fn apply_merge(doc: &mut BlockDocument, block_id: &str) -> EditorResult<String> {
    let idx = find_index_by_id(doc, block_id)?;
    if idx == 0 {
        return Err(EditorError::CannotMergeFirstBlock);
    }
    let cur_text = doc.blocks[idx].kind.editable_text();
    let prev = &doc.blocks[idx - 1];
    let prev_text = prev.kind.editable_text();
    let combined = if prev_text.is_empty() {
        cur_text
    } else if cur_text.is_empty() {
        prev_text
    } else {
        format!("{prev_text}{cur_text}")
    };
    let prev_id = prev.id.clone();
    doc.blocks[idx - 1].kind = prev.kind.with_editable_text(&combined);
    doc.blocks.remove(idx);
    Ok(prev_id)
}

fn apply_convert(
    doc: &mut BlockDocument,
    block_id: &str,
    target_kind: BlockKind,
    stripped_prefix_len: usize,
) -> EditorResult<String> {
    let idx = find_index_by_id(doc, block_id)?;
    let existing = doc.blocks[idx].kind.editable_text();
    let trim_at = clamp_char_boundary(&existing, stripped_prefix_len);
    let body = existing[trim_at..].to_string();
    doc.blocks[idx].kind = match target_kind {
        BlockKind::Code { .. }
        | BlockKind::Table { .. }
        | BlockKind::Math { .. }
        | BlockKind::Attachment { .. }
        | BlockKind::Divider
        | BlockKind::RawCustom { .. } => target_kind,
        other => other.with_editable_text(&body),
    };
    Ok(block_id.to_string())
}

/// Detects Markdown block trigger prefixes at the start of an editable block string.
#[must_use]
pub fn detect_markdown_shortcut(raw: &str) -> Option<(BlockKind, usize)> {
    let rules: &[(&str, BlockKind)] = &[
        (
            "### ",
            BlockKind::Heading {
                level: 3,
                spans: Vec::new(),
            },
        ),
        (
            "## ",
            BlockKind::Heading {
                level: 2,
                spans: Vec::new(),
            },
        ),
        (
            "# ",
            BlockKind::Heading {
                level: 1,
                spans: Vec::new(),
            },
        ),
        (
            "- [ ] ",
            BlockKind::CheckItem {
                checked: false,
                spans: Vec::new(),
            },
        ),
        (
            "- [x] ",
            BlockKind::CheckItem {
                checked: true,
                spans: Vec::new(),
            },
        ),
        ("- ", BlockKind::BulletItem { spans: Vec::new() }),
        ("* ", BlockKind::BulletItem { spans: Vec::new() }),
        (
            "1. ",
            BlockKind::OrderedItem {
                index: 1,
                spans: Vec::new(),
            },
        ),
        ("> ", BlockKind::Quote { spans: Vec::new() }),
    ];
    for (prefix, template) in rules {
        if raw.starts_with(prefix) {
            return Some((template.clone(), prefix.len()));
        }
    }
    if let Some(lang) = raw.strip_prefix("```")
        && !lang.contains('\n')
    {
        return Some((
            BlockKind::Code {
                language: lang.trim().to_string(),
                content: String::new(),
            },
            raw.len(),
        ));
    }
    if raw == "---" {
        return Some((BlockKind::Divider, 3));
    }
    None
}
