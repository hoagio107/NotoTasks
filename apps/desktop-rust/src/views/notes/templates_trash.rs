use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::desktop_strings_for;

pub(crate) fn render_templates_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let mut root = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading_text(strings.nav_templates, p));

    if shell.notes_ui.templates.is_empty() {
        return root
            .child(
                div()
                    .p(px(18.))
                    .rounded(px(10.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(strings.empty_docs_subtitle),
            )
            .into_any_element();
    }

    let mut grid = div().flex().flex_wrap().gap(px(12.));
    for (idx, tpl) in shell.notes_ui.templates.iter().enumerate() {
        let title = tpl.meta.title.clone();
        let body = tpl.body_markdown.clone();
        let snippet: String = body.chars().take(120).collect();
        grid = grid.child(
            div()
                .w(px(280.))
                .p(px(14.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.foreground)
                                .child(title.clone()),
                        )
                        .child(pill_chip("MD", p)),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(snippet),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("tpl-use-{idx}")))
                        .h(px(28.))
                        .px(px(10.))
                        .rounded(px(6.))
                        .bg(p.primary)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            this.instantiate_template_note(&title, &body, inner_cx);
                        }))
                        .child(svg_icon("icons/plus.svg", 12.0, p.primary_fg))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.primary_fg)
                                .child(strings.notes_templates_use_btn),
                        ),
                ),
        );
    }
    root = root.child(grid);
    root.into_any_element()
}

fn render_trash_row_actions(
    idx: usize,
    rel_path: &str,
    is_confirming: bool,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let rel_restore = rel_path.to_string();
    let rel_purge = rel_path.to_string();
    let mut actions = div().flex().items_center().gap(px(6.)).child(
        div()
            .id(SharedString::from(format!("trash-rest-{idx}")))
            .h(px(28.))
            .px(px(10.))
            .rounded(px(6.))
            .bg(p.muted)
            .border_1()
            .border_color(p.border)
            .flex()
            .items_center()
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .on_click(cx.listener(move |this, _, _, inner_cx| {
                this.restore_trashed_note(&rel_restore, inner_cx);
            }))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.foreground)
                    .child(strings.notes_restore_btn),
            ),
    );
    if is_confirming {
        actions = actions
            .child(
                div()
                    .id(SharedString::from(format!("trash-del-confirm-{idx}")))
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.primary)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, inner_cx| {
                        this.delete_trashed_note_forever(&rel_purge, inner_cx);
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.primary_fg)
                            .child(strings.notes_confirm_purge_btn),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!("trash-del-cancel-{idx}")))
                    .h(px(28.))
                    .px(px(10.))
                    .rounded(px(6.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, inner_cx| {
                        this.notes_ui.pending_purge_rel_path = None;
                        inner_cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .text_color(p.muted_fg)
                            .child(strings.common_cancel_btn),
                    ),
            );
    } else {
        actions = actions.child(
            div()
                .id(SharedString::from(format!("trash-del-{idx}")))
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.notes_ui.pending_purge_rel_path = Some(rel_purge.clone());
                    inner_cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_delete_forever_btn),
                ),
        );
    }
    actions.into_any_element()
}

pub(crate) fn render_trash_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let mut root = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading_text(strings.nav_trash, p));

    if shell.notes_ui.trashed_notes.is_empty() {
        return root
            .child(
                div()
                    .p(px(18.))
                    .rounded(px(10.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(strings.notes_trash_empty),
            )
            .into_any_element();
    }

    for (idx, doc) in shell.notes_ui.trashed_notes.iter().enumerate() {
        let rel = &doc.meta.rel_path;
        let is_confirming = shell.notes_ui.pending_purge_rel_path.as_deref() == Some(rel.as_str());
        let actions = render_trash_row_actions(idx, rel, is_confirming, strings, p, cx);
        root = root.child(
            div()
                .w_full()
                .p(px(12.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(p.foreground)
                                .child(doc.meta.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child(rel.clone()),
                        ),
                )
                .child(actions),
        );
    }

    root.into_any_element()
}
