pub(crate) mod inspector;
pub(crate) mod templates_trash;
pub(crate) mod tree;

use crate::editor::canvas::render_block_editor_canvas;
use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use inspector::render_notes_inspector;
use notoplus_domain::i18n::desktop_strings_for;
use tree::{collect_workspace_folders, render_notes_sidebar_tree};

fn render_search_hits_strip(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if shell.search_query.trim().is_empty() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let mut strip = div()
        .w_full()
        .p(px(10.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(6.));

    if shell.search_hits.is_empty() {
        return Some(
            strip
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(strings.vault_search_empty),
                )
                .into_any_element(),
        );
    }

    for (idx, hit) in shell.search_hits.iter().take(6).enumerate() {
        let target_id = hit.note_id.clone();
        strip = strip.child(
            div()
                .id(SharedString::from(format!("notes-hit-{idx}")))
                .px(px(8.))
                .py(px(6.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.open_note_by_id(&target_id, inner_cx);
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(p.foreground)
                                .child(hit.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child(hit.snippet.clone()),
                        ),
                )
                .child(pill_chip(hit.folder.clone(), p)),
        );
    }
    Some(strip.into_any_element())
}

fn render_note_header_actions(
    shell: &NotoShell,
    rel_path: &str,
    is_fav: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let rel_fav = rel_path.to_string();
    let rel_trash = rel_path.to_string();
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .id("btn-note-fav")
                .size(px(32.))
                .rounded(px(6.))
                .bg(if is_fav { p.selected } else { p.card })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.toggle_note_favorite(&rel_fav, inner_cx);
                }))
                .child(svg_icon("icons/star.svg", 14.0, p.foreground)),
        )
        .child(
            div()
                .id("btn-note-inspector-toggle")
                .h(px(32.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(if shell.notes_ui.show_inspector {
                    p.selected
                } else {
                    p.card
                })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.notes_ui.show_inspector = !this.notes_ui.show_inspector;
                    inner_cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child("TOC"),
                ),
        )
        .child(
            div()
                .id("btn-note-move")
                .size(px(32.))
                .rounded(px(6.))
                .bg(if shell.notes_ui.show_move_menu {
                    p.selected
                } else {
                    p.card
                })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.notes_ui.show_move_menu = !this.notes_ui.show_move_menu;
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/folder.svg", 14.0, p.foreground)),
        )
        .child(
            div()
                .id("btn-note-trash")
                .size(px(32.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.trash_note(&rel_trash, inner_cx);
                }))
                .child(svg_icon("icons/trash.svg", 14.0, p.muted_fg)),
        )
        .into_any_element()
}

fn render_note_header_bar(
    shell: &NotoShell,
    rel_path: &str,
    is_fav: bool,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .flex_1()
                .min_w(px(140.))
                .child(Input::new(&shell.notes_ui.note_title_input)),
        )
        .child(
            div()
                .id("btn-note-save")
                .h(px(32.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(p.primary)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.save_active_note(inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.primary_fg)
                        .child(if shell.notes_editor.is_dirty {
                            strings.notes_save_btn
                        } else {
                            strings.notes_saved_badge
                        }),
                ),
        )
        .child(render_note_header_actions(shell, rel_path, is_fav, p, cx))
        .into_any_element()
}

fn render_move_folder_bar(
    shell: &NotoShell,
    rel_path: &str,
    strings: &notoplus_domain::i18n::DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.notes_ui.show_move_menu {
        return None;
    }
    let mut folders = Vec::new();
    collect_workspace_folders(&shell.notes_ui.workspace_tree, 0, &mut folders);
    let rel_root = rel_path.to_string();
    let mut strip = div()
        .w_full()
        .p(px(8.))
        .rounded(px(8.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(format!("{}:", strings.notes_move_to_label)),
        )
        .child(
            div()
                .id("btn-move-root")
                .px(px(8.))
                .py(px(3.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.move_note_to_folder(&rel_root, None, inner_cx);
                }))
                .child(strings.notes_move_root_label),
        );

    for (idx, (folder_path, name, _)) in folders.into_iter().enumerate() {
        let rel_target = rel_path.to_string();
        let dest = folder_path;
        strip = strip.child(
            div()
                .id(SharedString::from(format!("btn-move-fld-{idx}")))
                .px(px(8.))
                .py(px(3.))
                .rounded(px(6.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .text_size(px(FS_XS))
                .text_color(p.foreground)
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.move_note_to_folder(&rel_target, Some(&dest), inner_cx);
                }))
                .child(name),
        );
    }
    Some(strip.into_any_element())
}

pub(crate) fn render_notes_workspace(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let tree_col = render_notes_sidebar_tree(shell, p, cx);
    let active_note = shell.notes_ui.active_note();

    let mut center = div()
        .id("notes-editor-scroll")
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(10.));

    if let Some(search_strip) = render_search_hits_strip(shell, p, cx) {
        center = center.child(search_strip);
    }

    if let Some(doc) = active_note {
        let vault_dir = shell.active_vault_path();
        center = center.child(render_note_header_bar(
            shell,
            &doc.meta.rel_path,
            doc.meta.is_favorite.unwrap_or(false),
            strings,
            p,
            cx,
        ));
        if let Some(move_bar) = render_move_folder_bar(shell, &doc.meta.rel_path, strings, p, cx) {
            center = center.child(move_bar);
        }
        center = center.child(render_block_editor_canvas(
            &shell.notes_editor,
            &vault_dir,
            shell.locale,
            p,
            cx,
        ));
    } else {
        center = center.child(
            div()
                .w_full()
                .p(px(24.))
                .rounded(px(10.))
                .bg(p.card)
                .border_1()
                .border_color(p.border)
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.foreground)
                        .child(strings.empty_docs_title),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.muted_fg)
                        .child(strings.empty_docs_subtitle),
                ),
        );
    }

    let mut layout = div()
        .w_full()
        .h_full()
        .flex()
        .gap(px(14.))
        .child(tree_col)
        .child(center);

    if let Some(insp) = render_notes_inspector(shell, p, cx) {
        layout = layout.child(insp);
    }
    layout.into_any_element()
}
