use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, svg_icon};
use crate::theme::{FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_editor_core::{TocHeading, extract_tags, extract_toc};

fn render_toc_section(
    toc: Vec<TocHeading>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if toc.is_empty() {
        return div()
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(strings.notes_no_toc)
            .into_any_element();
    }
    let mut toc_col = div().flex().flex_col().gap(px(4.));
    for (idx, h) in toc.into_iter().enumerate() {
        let block_id = h.block_id.clone();
        let indent = f32::from(h.level.saturating_sub(1)) * 10.0;
        toc_col = toc_col.child(
            div()
                .id(SharedString::from(format!("toc-item-{idx}")))
                .pl(px(indent))
                .py(px(3.))
                .px(px(6.))
                .rounded(px(5.))
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, window, inner_cx| {
                    this.focus_note_block_by_id(&block_id, window, inner_cx);
                }))
                .child(format!("H{} {}", h.level, h.text)),
        );
    }
    toc_col.into_any_element()
}

fn render_backlinks_section(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if shell.notes_ui.incoming_backlinks.is_empty() {
        return div()
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(strings.notes_no_backlinks)
            .into_any_element();
    }
    let mut bl_col = div().flex().flex_col().gap(px(4.));
    for (idx, bl) in shell.notes_ui.incoming_backlinks.iter().enumerate() {
        let source_id = bl.source_note_id.clone();
        bl_col = bl_col.child(
            div()
                .id(SharedString::from(format!("bl-item-{idx}")))
                .px(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.open_note_by_id(&source_id, inner_cx);
                }))
                .child(svg_icon("icons/external-link.svg", 12.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(bl.raw_link.clone()),
                ),
        );
    }
    bl_col.into_any_element()
}

fn render_inspector_actions(
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .id("btn-note-save-tpl")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.save_active_note_as_template(inner_cx);
                }))
                .child(svg_icon("icons/template.svg", 13.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_templates_save_btn),
                ),
        )
        .child(
            div()
                .id("btn-note-export-md")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.export_active_note(false, inner_cx);
                }))
                .child(svg_icon("icons/download.svg", 13.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_export_md_btn),
                ),
        )
        .child(
            div()
                .id("btn-note-export-html")
                .h(px(28.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.export_active_note(true, inner_cx);
                }))
                .child(svg_icon("icons/download.svg", 13.0, p.foreground))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_export_html_btn),
                ),
        )
        .into_any_element()
}

pub(crate) fn render_notes_inspector(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.notes_ui.show_inspector || shell.notes_ui.active_note().is_none() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let doc = shell.notes_editor.history.document();
    let toc = extract_toc(doc);
    let tags = extract_tags(doc);

    let mut panel = div()
        .id("notes-inspector-scroll")
        .w(px(248.))
        .h_full()
        .flex_shrink_0()
        .overflow_y_scroll()
        .p(px(12.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(heading_text(strings.notes_toc_heading, p))
        .child(render_toc_section(toc, strings, p, cx))
        .child(div().h(px(1.)).bg(p.border))
        .child(heading_text(strings.notes_backlinks_heading, p))
        .child(render_backlinks_section(shell, strings, p, cx));

    if !tags.is_empty() {
        let active_tag = shell.notes_ui.selected_tag.as_deref();
        panel = panel
            .child(div().h(px(1.)).bg(p.border))
            .child(heading_text(strings.notes_tags_heading, p))
            .child(div().flex().flex_wrap().gap(px(4.)).children(
                tags.into_iter().enumerate().map(|(idx, t)| {
                    let is_selected = active_tag.is_some_and(|cur| cur.eq_ignore_ascii_case(&t));
                    let tag_val = t.clone();
                    div()
                        .id(SharedString::from(format!("insp-tag-{idx}")))
                        .px(px(8.))
                        .py(px(2.))
                        .rounded(px(999.))
                        .bg(if is_selected { p.primary } else { p.muted })
                        .border_1()
                        .border_color(if is_selected { p.ring } else { p.border })
                        .text_size(px(FS_XS))
                        .text_color(if is_selected {
                            p.primary_fg
                        } else {
                            p.foreground
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, inner_cx| {
                            let already = this
                                .notes_ui
                                .selected_tag
                                .as_deref()
                                .is_some_and(|cur| cur.eq_ignore_ascii_case(&tag_val));
                            this.notes_ui.selected_tag =
                                if already { None } else { Some(tag_val.clone()) };
                            inner_cx.notify();
                        }))
                        .child(format!("#{t}"))
                }),
            ));
    }

    panel = panel
        .child(div().h(px(1.)).bg(p.border))
        .child(render_inspector_actions(strings, p, cx));

    Some(panel.into_any_element())
}
