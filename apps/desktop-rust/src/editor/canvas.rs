use crate::editor::blocks::attachment_block::render_attachment_block_card;
use crate::editor::blocks::code_block::render_code_block_card;
use crate::editor::blocks::math_block::render_math_block_card;
use crate::editor::blocks::table_block::render_table_block_card;
use crate::editor::drag_drop::{BlockDragGhost, DraggedBlockIdx, block_drag_summary};
use crate::editor::slash_menu::render_slash_menu;
use crate::editor::{BlockEditorState, MAX_RENDERED_BLOCKS};
use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_LG, FS_MD, FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::LocaleMode;
use notoplus_editor_core::{BlockKind, BlockNode, CalloutTone, spans_to_plain_text};
use std::path::Path;

fn text_prefix_badge(kind: &BlockKind) -> Option<&'static str> {
    match kind {
        BlockKind::Heading { level: 1, .. } => Some("H1"),
        BlockKind::Heading { level: 2, .. } => Some("H2"),
        BlockKind::Heading { .. } => Some("H3"),
        BlockKind::BulletItem { .. } => Some("•"),
        BlockKind::OrderedItem { .. } => Some("1."),
        BlockKind::Quote { .. } => Some("❝"),
        BlockKind::Callout { .. } => Some("INFO"),
        _ => None,
    }
}

fn callout_border_color(tone: CalloutTone, p: NotoPalette) -> gpui::Hsla {
    match tone {
        CalloutTone::Info | CalloutTone::Tip => p.ring,
        CalloutTone::Warning | CalloutTone::Danger => p.foreground,
    }
}

fn render_check_or_callout_body(
    idx: usize,
    node: &BlockNode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    match &node.kind {
        BlockKind::CheckItem { checked, spans } => Some(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id(SharedString::from(format!("ed-chk-{idx}")))
                        .size(px(16.))
                        .flex_shrink_0()
                        .rounded(px(4.))
                        .bg(if *checked { p.primary } else { p.muted })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, inner_cx| {
                            inner_cx.stop_propagation();
                            this.editor_toggle_checkbox(idx, window, inner_cx);
                        }))
                        .child(if *checked {
                            svg_icon("icons/check.svg", 10.0, p.primary_fg)
                        } else {
                            div().into_any_element()
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_SM))
                        .text_color(if *checked { p.muted_fg } else { p.foreground })
                        .child(spans_to_plain_text(spans)),
                )
                .into_any_element(),
        ),
        BlockKind::Callout { tone, title, spans } => Some(
            div()
                .flex_1()
                .min_w(px(0.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(p.muted)
                .border_l_2()
                .border_color(callout_border_color(*tone, p))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(p.foreground)
                        .child(format!("[{}] {title}", tone.gfm_tag())),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(spans_to_plain_text(spans)),
                )
                .into_any_element(),
        ),
        _ => None,
    }
}

fn render_readonly_block_body(
    idx: usize,
    node: &BlockNode,
    vault_dir: &Path,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if let Some(el) = render_check_or_callout_body(idx, node, p, cx) {
        return el;
    }
    match &node.kind {
        BlockKind::Heading { level, spans } => {
            let size = match *level {
                1 => FS_LG + 4.0,
                2 => FS_LG,
                _ => FS_MD,
            };
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(size))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(p.foreground)
                .child(spans_to_plain_text(spans))
                .into_any_element()
        }
        BlockKind::Quote { spans } => div()
            .flex_1()
            .min_w(px(0.))
            .pl(px(10.))
            .border_l_2()
            .border_color(p.ring)
            .text_size(px(FS_SM))
            .text_color(p.muted_fg)
            .child(spans_to_plain_text(spans))
            .into_any_element(),
        BlockKind::Code { language, content } => render_code_block_card(language, content, p),
        BlockKind::Table { headers, rows } => render_table_block_card(idx, headers, rows, p, cx),
        BlockKind::Math { latex } => render_math_block_card(latex, p),
        BlockKind::Attachment {
            rel_path,
            alt,
            kind,
        } => render_attachment_block_card(idx, rel_path, alt, *kind, vault_dir, p, cx),
        BlockKind::Divider => div()
            .flex_1()
            .py(px(8.))
            .child(div().w_full().h(px(1.)).bg(p.border))
            .into_any_element(),
        BlockKind::RawCustom { tag, payload } => div()
            .flex_1()
            .p(px(8.))
            .rounded(px(6.))
            .bg(p.muted)
            .border_1()
            .border_color(p.border)
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(format!("Custom [{tag}]: {payload}"))
            .into_any_element(),
        _ => {
            let text = node
                .kind
                .spans()
                .map_or_else(String::new, spans_to_plain_text);
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(FS_SM))
                .text_color(if text.trim().is_empty() {
                    p.muted_fg
                } else {
                    p.foreground
                })
                .child(if text.trim().is_empty() {
                    " ".to_string()
                } else {
                    text
                })
                .into_any_element()
        }
    }
}

fn render_block_row(
    idx: usize,
    node: &BlockNode,
    is_active: bool,
    editor: &BlockEditorState,
    vault_dir: &Path,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let drag_summary = block_drag_summary(&node.kind.editable_text());
    let indent_px = f32::from(node.indent.min(6)) * 18.0;
    let badge = text_prefix_badge(&node.kind);

    let body: AnyElement = if is_active && !matches!(node.kind, BlockKind::Divider) {
        let mut active_col = div().flex_1().min_w(px(0.)).flex().flex_col().gap(px(6.));
        active_col = active_col.child(
            div()
                .w_full()
                .child(Input::new(&editor.active_input).cleanable(false)),
        );
        match &node.kind {
            BlockKind::Math { latex } => {
                active_col = active_col.child(render_math_block_card(latex, p));
            }
            BlockKind::Table { headers, rows } => {
                active_col = active_col.child(render_table_block_card(idx, headers, rows, p, cx));
            }
            _ => {}
        }
        active_col.into_any_element()
    } else {
        render_readonly_block_body(idx, node, vault_dir, p, cx)
    };

    div()
        .id(SharedString::from(format!("ed-blk-{idx}")))
        .w_full()
        .pl(px(indent_px))
        .py(px(4.))
        .px(px(6.))
        .rounded(px(8.))
        .bg(if is_active {
            p.selected
        } else {
            gpui::transparent_black()
        })
        .border_1()
        .border_color(if is_active {
            p.ring
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_start()
        .gap(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, window, inner_cx| {
            this.editor_focus_block(idx, window, inner_cx);
        }))
        .on_drop(
            cx.listener(move |this, dragged: &DraggedBlockIdx, window, inner_cx| {
                this.editor_move_block(dragged.0, idx, window, inner_cx);
            }),
        )
        .child(
            div()
                .id(SharedString::from(format!("ed-grip-{idx}")))
                .size(px(22.))
                .mt(px(2.))
                .flex_shrink_0()
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(p.muted))
                .on_drag(DraggedBlockIdx(idx), move |_, _, _, inner_cx| {
                    inner_cx.new(|_| BlockDragGhost {
                        label: drag_summary.clone(),
                        p,
                    })
                })
                .child(svg_icon("icons/grip-vertical.svg", 13.0, p.muted_fg)),
        )
        .when_some(badge, |el, b| {
            el.child(div().mt(px(3.)).flex_shrink_0().child(pill_chip(b, p)))
        })
        .child(body)
        .when_some(is_active.then_some(idx), |el, del_idx| {
            el.child(
                div()
                    .id(SharedString::from(format!("ed-del-{del_idx}")))
                    .size(px(22.))
                    .mt(px(2.))
                    .flex_shrink_0()
                    .rounded(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.muted))
                    .on_click(cx.listener(move |this, _, window, inner_cx| {
                        inner_cx.stop_propagation();
                        this.editor_delete_block(del_idx, window, inner_cx);
                    }))
                    .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
            )
        })
        .into_any_element()
}

trait DivWhenExt: Sized {
    fn when_some<T>(self, opt: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match opt {
            Some(v) => f(self, v),
            None => self,
        }
    }
}

impl<E> DivWhenExt for E {}

fn toolbar_icon_btn(
    id: &'static str,
    icon: &'static str,
    label: &'static str,
    enabled: bool,
    p: NotoPalette,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(28.))
        .px(px(8.))
        .rounded(px(6.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .child(svg_icon(
            icon,
            13.0,
            if enabled { p.foreground } else { p.muted_fg },
        ))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .child(label),
        )
}

fn render_editor_toolbar(
    editor: &BlockEditorState,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .pb(px(8.))
        .border_b_1()
        .border_color(p.border)
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .child(
                    toolbar_icon_btn(
                        "ed-btn-undo",
                        "icons/undo.svg",
                        strings.editor_undo_btn,
                        editor.history.can_undo(),
                        p,
                    )
                    .on_click(cx.listener(|this, _, window, c| this.editor_undo(window, c))),
                )
                .child(
                    toolbar_icon_btn(
                        "ed-btn-redo",
                        "icons/redo.svg",
                        strings.editor_redo_btn,
                        editor.history.can_redo(),
                        p,
                    )
                    .on_click(cx.listener(|this, _, window, c| this.editor_redo(window, c))),
                )
                .child(
                    div()
                        .id("ed-btn-slash")
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(if editor.slash_open { p.primary } else { p.card })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| this.editor_toggle_slash_menu(c)))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(if editor.slash_open {
                                    p.primary_fg
                                } else {
                                    p.foreground
                                })
                                .child(strings.editor_add_block_btn),
                        ),
                )
                .child(
                    toolbar_icon_btn(
                        "ed-btn-attach",
                        "icons/paperclip.svg",
                        strings.editor_attach_file_btn,
                        false,
                        p,
                    )
                    .on_click(cx.listener(|this, _, _, c| this.editor_attach_file(c))),
                ),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(strings.editor_slash_hint),
        )
        .into_any_element()
}

fn render_window_pager(
    id: &'static str,
    summary: String,
    target_start: usize,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .px(px(10.))
        .py(px(5.))
        .rounded(px(6.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .text_size(px(FS_XS))
        .text_color(p.muted_fg)
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.editor_shift_viewport(target_start, inner_cx);
        }))
        .child(summary)
        .into_any_element()
}

pub(crate) fn render_block_editor_canvas(
    editor: &BlockEditorState,
    vault_dir: &Path,
    locale: LocaleMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(locale);
    let doc = editor.history.document();
    let total = doc.blocks.len();
    let (start, end) = if total > MAX_RENDERED_BLOCKS {
        let s = editor
            .viewport_start
            .min(total.saturating_sub(MAX_RENDERED_BLOCKS));
        (s, (s + MAX_RENDERED_BLOCKS).min(total))
    } else {
        (0, total)
    };

    let mut list = div().relative().w_full().flex().flex_col().gap(px(4.));
    if start > 0 {
        let prev_start = start.saturating_sub(60);
        list = list.child(render_window_pager(
            "ed-win-prev",
            format!(
                "▲ {} ({}-{} / {})",
                strings.editor_jump_top_blocks,
                start + 1,
                end,
                total
            ),
            prev_start,
            p,
            cx,
        ));
    }

    for (idx, node) in doc.blocks.iter().enumerate().take(end).skip(start) {
        let is_active = editor.active_block_idx == Some(idx);
        list = list.child(render_block_row(
            idx, node, is_active, editor, vault_dir, p, cx,
        ));
        if is_active && let Some(menu) = render_slash_menu(editor, locale, p, cx) {
            list = list.child(div().pl(px(28.)).pt(px(2.)).child(menu));
        }
    }

    if end < total {
        let next_start = (start + 60).min(total.saturating_sub(MAX_RENDERED_BLOCKS));
        list = list.child(render_window_pager(
            "ed-win-next",
            format!("▼ {} (+{})", strings.editor_load_more_blocks, total - end),
            next_start,
            p,
            cx,
        ));
    }

    div()
        .w_full()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(render_editor_toolbar(editor, strings, p, cx))
        .child(list)
        .into_any_element()
}
