//! UTF-8 safe single/multi-line text buffer with Vietnamese IME composition and Undo/Redo.

use std::ops::Range;

const MAX_UNDO_HISTORY: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeComposition {
    pub start_byte: usize,
    pub text: String,
    pub cursor_in_comp: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BufferSnapshot {
    text: String,
    cursor: usize,
    anchor: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextBuffer {
    text: String,
    cursor: usize,
    anchor: usize,
    multiline: bool,
    composition: Option<ImeComposition>,
    undo_stack: Vec<BufferSnapshot>,
    redo_stack: Vec<BufferSnapshot>,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new(false)
    }
}

fn clamp_to_char_boundary(s: &str, idx: usize) -> usize {
    let mut b = idx.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    b
}

fn prev_char_boundary(s: &str, idx: usize) -> usize {
    let b = clamp_to_char_boundary(s, idx);
    s[..b].char_indices().next_back().map_or(0, |(i, _)| i)
}

fn next_char_boundary(s: &str, idx: usize) -> usize {
    let b = clamp_to_char_boundary(s, idx);
    s[b..]
        .chars()
        .next()
        .map_or(s.len(), |ch| b + ch.len_utf8())
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn prev_word_boundary(s: &str, idx: usize) -> usize {
    let mut b = clamp_to_char_boundary(s, idx);
    while b > 0 {
        let p = prev_char_boundary(s, b);
        if s[p..b].chars().all(char::is_whitespace) {
            b = p;
        } else {
            break;
        }
    }
    if b == 0 {
        return 0;
    }
    let p0 = prev_char_boundary(s, b);
    let target_word = s[p0..b].chars().all(is_word_char);
    while b > 0 {
        let p = prev_char_boundary(s, b);
        let slice = &s[p..b];
        let matches = if target_word {
            slice.chars().all(is_word_char)
        } else {
            slice
                .chars()
                .all(|c| !c.is_whitespace() && !is_word_char(c))
        };
        if matches {
            b = p;
        } else {
            break;
        }
    }
    b
}

fn next_word_boundary(s: &str, idx: usize) -> usize {
    let mut b = clamp_to_char_boundary(s, idx);
    if b >= s.len() {
        return s.len();
    }
    let n0 = next_char_boundary(s, b);
    let starts_word = s[b..n0].chars().all(is_word_char);
    let starts_space = s[b..n0].chars().all(char::is_whitespace);
    if !starts_space {
        while b < s.len() {
            let n = next_char_boundary(s, b);
            let slice = &s[b..n];
            let matches = if starts_word {
                slice.chars().all(is_word_char)
            } else {
                slice
                    .chars()
                    .all(|c| !c.is_whitespace() && !is_word_char(c))
            };
            if matches {
                b = n;
            } else {
                break;
            }
        }
    }
    while b < s.len() {
        let n = next_char_boundary(s, b);
        if s[b..n].chars().all(char::is_whitespace) {
            b = n;
        } else {
            break;
        }
    }
    b
}

impl TextBuffer {
    #[must_use]
    pub const fn new(multiline: bool) -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            anchor: 0,
            multiline,
            composition: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[must_use]
    pub fn from_text(text: impl Into<String>, multiline: bool) -> Self {
        let text = text.into();
        let len = text.len();
        Self {
            text,
            cursor: len,
            anchor: len,
            multiline,
            composition: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub const fn is_multiline(&self) -> bool {
        self.multiline
    }

    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    #[must_use]
    pub const fn selection_range(&self) -> Range<usize> {
        if self.cursor <= self.anchor {
            self.cursor..self.anchor
        } else {
            self.anchor..self.cursor
        }
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        let r = self.selection_range();
        let s = clamp_to_char_boundary(&self.text, r.start);
        let e = clamp_to_char_boundary(&self.text, r.end);
        &self.text[s..e]
    }

    #[must_use]
    pub const fn composition(&self) -> Option<&ImeComposition> {
        self.composition.as_ref()
    }

    /// Returns `(rendered_text, optional_ime_underline_byte_range, display_caret_byte_index)`.
    #[must_use]
    pub fn display_text_and_ranges(&self) -> (String, Option<Range<usize>>, usize) {
        let Some(comp) = &self.composition else {
            return (
                self.text.clone(),
                None,
                clamp_to_char_boundary(&self.text, self.cursor),
            );
        };
        let at = clamp_to_char_boundary(&self.text, comp.start_byte);
        let mut out = String::with_capacity(self.text.len() + comp.text.len());
        out.push_str(&self.text[..at]);
        out.push_str(&comp.text);
        out.push_str(&self.text[at..]);
        let comp_end = at + comp.text.len();
        let caret = at + clamp_to_char_boundary(&comp.text, comp.cursor_in_comp);
        (out, Some(at..comp_end), caret)
    }

    pub fn set_text(&mut self, next: impl Into<String>) {
        self.composition = None;
        self.text = next.into();
        self.cursor = self.text.len();
        self.anchor = self.cursor;
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    pub fn clear(&mut self) {
        if !self.text.is_empty() {
            self.push_undo();
        }
        self.text.clear();
        self.cursor = 0;
        self.anchor = 0;
        self.composition = None;
    }

    pub fn set_cursor(&mut self, byte_idx: usize, keep_selection: bool) {
        self.composition = None;
        self.cursor = clamp_to_char_boundary(&self.text, byte_idx);
        if !keep_selection {
            self.anchor = self.cursor;
        }
    }

    pub fn select_all(&mut self) {
        self.composition = None;
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(BufferSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
        });
        if self.undo_stack.len() > MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn delete_selection_raw(&mut self) -> bool {
        let r = self.selection_range();
        if r.start == r.end {
            return false;
        }
        let s = clamp_to_char_boundary(&self.text, r.start);
        let e = clamp_to_char_boundary(&self.text, r.end);
        self.text.replace_range(s..e, "");
        self.cursor = s;
        self.anchor = s;
        true
    }

    fn sanitize_insert(&self, raw: &str) -> String {
        if self.multiline {
            raw.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            raw.replace("\r\n", " ").replace(['\r', '\n'], " ")
        }
    }

    pub fn insert_str(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        self.composition = None;
        let clean = self.sanitize_insert(raw);
        if clean.is_empty() {
            return;
        }
        self.push_undo();
        let _ = self.delete_selection_raw();
        let at = clamp_to_char_boundary(&self.text, self.cursor);
        self.text.insert_str(at, &clean);
        self.cursor = at + clean.len();
        self.anchor = self.cursor;
    }

    pub fn backspace(&mut self, by_word: bool) {
        self.composition = None;
        if self.selection_range().start != self.selection_range().end {
            self.push_undo();
            let _ = self.delete_selection_raw();
            return;
        }
        if self.cursor == 0 {
            return;
        }
        self.push_undo();
        let prev = if by_word {
            prev_word_boundary(&self.text, self.cursor)
        } else {
            prev_char_boundary(&self.text, self.cursor)
        };
        let end = clamp_to_char_boundary(&self.text, self.cursor);
        self.text.replace_range(prev..end, "");
        self.cursor = prev;
        self.anchor = prev;
    }

    pub fn delete_forward(&mut self, by_word: bool) {
        self.composition = None;
        if self.selection_range().start != self.selection_range().end {
            self.push_undo();
            let _ = self.delete_selection_raw();
            return;
        }
        if self.cursor >= self.text.len() {
            return;
        }
        self.push_undo();
        let start = clamp_to_char_boundary(&self.text, self.cursor);
        let next = if by_word {
            next_word_boundary(&self.text, start)
        } else {
            next_char_boundary(&self.text, start)
        };
        self.text.replace_range(start..next, "");
        self.cursor = start;
        self.anchor = start;
    }

    pub fn move_left(&mut self, by_word: bool, extend_sel: bool) {
        self.composition = None;
        if !extend_sel && self.cursor != self.anchor {
            let start = self.selection_range().start;
            self.cursor = start;
            self.anchor = start;
            return;
        }
        self.cursor = if by_word {
            prev_word_boundary(&self.text, self.cursor)
        } else {
            prev_char_boundary(&self.text, self.cursor)
        };
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    pub fn move_right(&mut self, by_word: bool, extend_sel: bool) {
        self.composition = None;
        if !extend_sel && self.cursor != self.anchor {
            let end = self.selection_range().end;
            self.cursor = end;
            self.anchor = end;
            return;
        }
        self.cursor = if by_word {
            next_word_boundary(&self.text, self.cursor)
        } else {
            next_char_boundary(&self.text, self.cursor)
        };
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    pub fn move_home(&mut self, extend_sel: bool) {
        self.composition = None;
        let line_start = if self.multiline {
            let cur = clamp_to_char_boundary(&self.text, self.cursor);
            self.text[..cur].rfind('\n').map_or(0, |idx| idx + 1)
        } else {
            0
        };
        self.cursor = line_start;
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    pub fn move_end(&mut self, extend_sel: bool) {
        self.composition = None;
        let line_end = if self.multiline {
            let cur = clamp_to_char_boundary(&self.text, self.cursor);
            self.text[cur..]
                .find('\n')
                .map_or(self.text.len(), |off| cur + off)
        } else {
            self.text.len()
        };
        self.cursor = line_end;
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    /// Moves caret one logical line up in multiline buffers (no-op on single-line or line 0).
    pub fn move_up(&mut self, extend_sel: bool) {
        if !self.multiline {
            return;
        }
        self.composition = None;
        let cur = clamp_to_char_boundary(&self.text, self.cursor);
        let cur_line_start = self.text[..cur].rfind('\n').map_or(0, |i| i + 1);
        if cur_line_start == 0 {
            self.cursor = 0;
        } else {
            let col_chars = self.text[cur_line_start..cur].chars().count();
            let prev_end = cur_line_start - 1;
            let prev_start = self.text[..prev_end].rfind('\n').map_or(0, |i| i + 1);
            let prev_line = &self.text[prev_start..prev_end];
            let byte_off = prev_line
                .char_indices()
                .nth(col_chars)
                .map_or(prev_line.len(), |(i, _)| i);
            self.cursor = prev_start + byte_off;
        }
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    /// Moves caret one logical line down in multiline buffers (no-op on single-line or last line).
    pub fn move_down(&mut self, extend_sel: bool) {
        if !self.multiline {
            return;
        }
        self.composition = None;
        let cur = clamp_to_char_boundary(&self.text, self.cursor);
        let cur_line_start = self.text[..cur].rfind('\n').map_or(0, |i| i + 1);
        let col_chars = self.text[cur_line_start..cur].chars().count();
        let Some(rel_nl) = self.text[cur..].find('\n') else {
            self.cursor = self.text.len();
            if !extend_sel {
                self.anchor = self.cursor;
            }
            return;
        };
        let next_start = cur + rel_nl + 1;
        let next_end = self.text[next_start..]
            .find('\n')
            .map_or(self.text.len(), |off| next_start + off);
        let next_line = &self.text[next_start..next_end];
        let byte_off = next_line
            .char_indices()
            .nth(col_chars)
            .map_or(next_line.len(), |(i, _)| i);
        self.cursor = next_start + byte_off;
        if !extend_sel {
            self.anchor = self.cursor;
        }
    }

    /// Selects the word (or contiguous whitespace/punctuation run) containing `byte_idx`.
    pub fn select_word_at(&mut self, byte_idx: usize) {
        self.composition = None;
        if self.text.is_empty() {
            self.cursor = 0;
            self.anchor = 0;
            return;
        }
        let mut at = clamp_to_char_boundary(&self.text, byte_idx);
        if at == self.text.len() && at > 0 {
            at = prev_char_boundary(&self.text, at);
        }
        let ch = self.text[at..].chars().next().unwrap_or(' ');
        let same_class = |c: char| -> bool {
            if is_word_char(ch) {
                is_word_char(c)
            } else if ch.is_whitespace() {
                c.is_whitespace()
            } else {
                !c.is_whitespace() && !is_word_char(c)
            }
        };
        let mut start = at;
        while start > 0 {
            let p = prev_char_boundary(&self.text, start);
            if self.text[p..start].chars().all(same_class) {
                start = p;
            } else {
                break;
            }
        }
        let mut end = next_char_boundary(&self.text, at);
        while end < self.text.len() {
            let n = next_char_boundary(&self.text, end);
            if self.text[end..n].chars().all(same_class) {
                end = n;
            } else {
                break;
            }
        }
        self.anchor = start;
        self.cursor = end;
    }

    /// Splits any string into `(line_start_byte, line_end_byte)` logical lines split by `\n`.
    #[must_use]
    pub fn line_ranges(text: &str) -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut start = 0_usize;
        for (idx, ch) in text.char_indices() {
            if ch == '\n' {
                out.push(start..idx);
                start = idx + 1;
            }
        }
        out.push(start..text.len());
        out
    }

    /// Maps a visual local `(x_rel, y_rel)` click inside a text box to the nearest UTF-8 byte index.
    #[must_use]
    pub fn hit_test_byte_offset(
        &self,
        x_rel: f32,
        y_rel: f32,
        font_size: f32,
        weight: crate::draw::FontWeight,
        measurer: &dyn crate::draw::TextMeasurer,
    ) -> usize {
        let lines = Self::line_ranges(&self.text);
        let line_h = (font_size * 1.42).max(16.0);
        let line_idx = if self.multiline {
            let raw = (y_rel.max(0.0) / line_h).floor();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Non-negative bounded line index fits cleanly in usize"
            )]
            let idx = (raw.max(0.0) as usize).min(lines.len().saturating_sub(1));
            idx
        } else {
            0
        };
        let range = lines.get(line_idx).cloned().unwrap_or(0..self.text.len());
        let line_slice = &self.text[range.clone()];
        let target_x = x_rel.max(0.0);
        let mut best_byte = range.start;
        let mut prev_w = 0.0_f32;
        for (rel_idx, ch) in line_slice.char_indices() {
            let next_rel = rel_idx + ch.len_utf8();
            let next_w = measurer.measure_width(&line_slice[..next_rel], font_size, weight, false);
            let mid = f32::midpoint(prev_w, next_w);
            if target_x < mid {
                return range.start + rel_idx;
            }
            best_byte = range.start + next_rel;
            prev_w = next_w;
        }
        best_byte
    }

    /// Updates live IME preedit text (Windows Telex/VNI, `UniKey`, CJK) without mutating committed text.
    pub fn set_composition(&mut self, preedit: &str, cursor_in_comp: usize) {
        if self.selection_range().start != self.selection_range().end {
            self.push_undo();
            let _ = self.delete_selection_raw();
        }
        if preedit.is_empty() {
            self.composition = None;
            return;
        }
        let start_byte = self.composition.as_ref().map_or_else(
            || clamp_to_char_boundary(&self.text, self.cursor),
            |c| clamp_to_char_boundary(&self.text, c.start_byte),
        );
        let clean = self.sanitize_insert(preedit);
        let clamped_cur = clamp_to_char_boundary(&clean, cursor_in_comp);
        self.composition = Some(ImeComposition {
            start_byte,
            text: clean,
            cursor_in_comp: clamped_cur,
        });
    }

    /// Commits finalized IME result text cleanly at the composition start position.
    pub fn commit_composition(&mut self, committed: &str) {
        let start = self.composition.take().map_or(self.cursor, |c| {
            clamp_to_char_boundary(&self.text, c.start_byte)
        });
        self.cursor = clamp_to_char_boundary(&self.text, start);
        self.anchor = self.cursor;
        if !committed.is_empty() {
            self.insert_str(committed);
        }
    }

    pub fn cancel_composition(&mut self) {
        self.composition = None;
    }

    pub fn undo(&mut self) -> bool {
        self.composition = None;
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(BufferSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
        });
        self.text = prev.text;
        self.cursor = clamp_to_char_boundary(&self.text, prev.cursor);
        self.anchor = clamp_to_char_boundary(&self.text, prev.anchor);
        true
    }

    pub fn redo(&mut self) -> bool {
        self.composition = None;
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(BufferSnapshot {
            text: self.text.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
        });
        self.text = next.text;
        self.cursor = clamp_to_char_boundary(&self.text, next.cursor);
        self.anchor = clamp_to_char_boundary(&self.text, next.anchor);
        true
    }
}
