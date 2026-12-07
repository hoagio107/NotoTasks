use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, AppContext as _, Context, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{FolderNode, NoteDocument};
use notoplus_editor_core::{extract_tags, markdown_to_document};

#[derive(Clone)]
pub(crate) struct DraggedNoteRelPath(pub(crate) String);

struct NoteDragGhost {
    title: String,
    p: NotoPalette,
}

impl Render for NoteDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(self.p.card)
            .border_1()
            .border_color(self.p.ring)
            .text_size(px(FS_XS))
            .text_color(self.p.foreground)
            .child(self.title.clone())
    }
}

pub(crate) fn collect_workspace_folders(
    nodes: &[FolderNode],
    depth: usize,
    out: &mut Vec<(String, String, usize)>,
) {
    for node in nodes {
        if node.is_dir {
            out.push((node.path.clone(), node.name.clone(), depth));
            collect_workspace_folders(&node.children, depth + 1, out);
        }
    }
}

fn note_matches_tag(note: &NoteDocument, tag: Option<&str>) -> bool {
    let Some(target) = tag.map(str::trim).filter(|t| !t.is_empty()) else {
        return true;
    };
    let target_lower = target.to_lowercase();
    if note
        .meta
        .tags
        .iter()
        .any(|t| t.to_lowercase() == target_lower)
    {
        return true;
    }
    let parsed = markdown_to_document(&note.body_markdown);
    extract_tags(&parsed)
        .into_iter()
        .any(|t| t.to_lowercase() == target_lower)
}

fn note_matches_filter(
    note: &NoteDocument,
    folder: Option<&str>,
    tag: Option<&str>,
    only_fav: bool,
) -> bool {
    if only_fav && !note.meta.is_favorite.unwrap_or(false) {
        return false;
    }
    if !note_matches_tag(note, tag) {
        return false;
    }
    if let Some(f) = folder {
        return note.meta.rel_path.starts_with(&format!("{f}/")) || note.meta.notebook_id == f;
    }
    true
}

fn render_tree_filter_tabs(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .gap(px(4.))
        .child(
            div()
                .id("notes-filter-all")
                .flex_1()
                .h(px(26.))
                .rounded(px(6.))
                .bg(
                    if shell.notes_ui.selected_folder.is_none()
                        && shell.notes_ui.selected_tag.is_none()
                        && !shell.notes_ui.only_favorites
                    {
                        p.selected
                    } else {
                        p.card
                    },
                )
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.notes_ui.selected_folder = None;
                    this.notes_ui.selected_tag = None;
                    this.notes_ui.only_favorites = false;
                    inner_cx.notify();
                }))
                .on_drop(
                    cx.listener(|this, dragged: &DraggedNoteRelPath, _, inner_cx| {
                        this.move_note_to_folder(&dragged.0, None, inner_cx);
                    }),
                )
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_all_filter),
                ),
        )
        .child(
            div()
                .id("notes-filter-fav")
                .flex_1()
                .h(px(26.))
                .rounded(px(6.))
                .bg(if shell.notes_ui.only_favorites {
                    p.selected
                } else {
                    p.card
                })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.notes_ui.only_favorites = !this.notes_ui.only_favorites;
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/star.svg", 11.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(strings.notes_favorites_filter),
                ),
        )
        .into_any_element()
}

fn render_tree_header_and_filters(
    shell: &NotoShell,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(heading_text(strings.notes_folders_heading, p))
                .child(
                    div()
                        .id("btn-notes-new-note")
                        .h(px(24.))
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(p.primary)
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.create_new_markdown_note(inner_cx);
                        }))
                        .child(svg_icon("icons/plus.svg", 12.0, p.primary_fg))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.primary_fg)
                                .child(strings.task_quick_add_btn),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.notes_ui.new_folder_input)),
                )
                .child(
                    div()
                        .id("btn-notes-add-folder")
                        .size(px(28.))
                        .flex_shrink_0()
                        .rounded(px(6.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, w, c| this.create_folder_from_input(w, c)))
                        .child(svg_icon("icons/folder.svg", 13.0, p.foreground)),
                ),
        )
        .child(render_tree_filter_tabs(shell, strings, p, cx))
        .into_any_element()
}

pub(crate) fn render_notes_sidebar_tree(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let mut folders = Vec::new();
    collect_workspace_folders(&shell.notes_ui.workspace_tree, 0, &mut folders);
    let filtered_notes: Vec<&NoteDocument> = shell
        .notes_ui
        .all_notes
        .iter()
        .filter(|n| {
            note_matches_filter(
                n,
                shell.notes_ui.selected_folder.as_deref(),
                shell.notes_ui.selected_tag.as_deref(),
                shell.notes_ui.only_favorites,
            )
        })
        .collect();

    let mut panel = div()
        .id("notes-tree-scroll")
        .w(px(236.))
        .h_full()
        .flex_shrink_0()
        .overflow_y_scroll()
        .pr(px(10.))
        .border_r_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(render_tree_header_and_filters(shell, strings, p, cx));

    if let Some(tag) = shell.notes_ui.selected_tag.as_deref() {
        panel = panel.child(
            div()
                .id("notes-active-tag-filter")
                .px(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .bg(p.selected)
                .border_1()
                .border_color(p.ring)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.notes_ui.selected_tag = None;
                    inner_cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(format!("{}: #{tag}", strings.notes_tag_filter_prefix)),
                )
                .child(svg_icon("icons/x.svg", 12.0, p.muted_fg)),
        );
    }

    for (idx, (path, name, depth)) in folders.into_iter().enumerate() {
        let sel = shell.notes_ui.selected_folder.as_deref() == Some(path.as_str());
        let indent = f32::from(u8::try_from(depth.min(3)).unwrap_or(0)) * 12.0;
        let click_path = path.clone();
        let drop_path = path;
        panel = panel.child(
            div()
                .id(SharedString::from(format!("notes-fld-{idx}")))
                .pl(px(8.0 + indent))
                .pr(px(8.))
                .py(px(5.))
                .rounded(px(6.))
                .bg(if sel {
                    p.selected
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.notes_ui.selected_folder = Some(click_path.clone());
                    inner_cx.notify();
                }))
                .on_drop(
                    cx.listener(move |this, dragged: &DraggedNoteRelPath, _, inner_cx| {
                        this.move_note_to_folder(&dragged.0, Some(&drop_path), inner_cx);
                    }),
                )
                .child(svg_icon(
                    if sel {
                        "icons/folder-open.svg"
                    } else {
                        "icons/folder.svg"
                    },
                    13.0,
                    p.muted_fg,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(name),
                ),
        );
    }

    panel = panel.child(div().h(px(1.)).bg(p.border).my(px(2.)));
    for (idx, note) in filtered_notes.into_iter().enumerate() {
        panel = panel.child(render_tree_note_card(
            idx,
            note,
            shell.notes_ui.active_rel_path.as_deref(),
            p,
            cx,
        ));
    }
    panel.into_any_element()
}

fn render_tree_note_card(
    idx: usize,
    note: &NoteDocument,
    active_rel_path: Option<&str>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let rel = note.meta.rel_path.clone();
    let drag_rel = rel.clone();
    let drag_title = if note.meta.title.trim().is_empty() {
        "Untitled".to_string()
    } else {
        note.meta.title.clone()
    };
    let is_active = active_rel_path == Some(rel.as_str());
    let is_fav = note.meta.is_favorite.unwrap_or(false);
    div()
        .id(SharedString::from(format!("notes-item-{idx}")))
        .w_full()
        .p(px(8.))
        .rounded(px(8.))
        .bg(if is_active { p.selected } else { p.card })
        .border_1()
        .border_color(if is_active { p.ring } else { p.border })
        .flex()
        .flex_col()
        .gap(px(3.))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .on_drag(DraggedNoteRelPath(drag_rel), move |_, _, _, inner_cx| {
            inner_cx.new(|_| NoteDragGhost {
                title: drag_title.clone(),
                p,
            })
        })
        .on_click(cx.listener(move |this, _, _, inner_cx| {
            this.open_note_by_rel_path(&rel, inner_cx);
        }))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(p.foreground)
                        .child(if note.meta.title.trim().is_empty() {
                            "Untitled".to_string()
                        } else {
                            note.meta.title.clone()
                        }),
                )
                .when_fav(is_fav, p),
        )
        .child(pill_chip(note.meta.notebook_id.clone(), p))
        .into_any_element()
}

trait FavIconExt: Sized {
    fn when_fav(self, is_fav: bool, p: NotoPalette) -> Self;
}

impl<E: ParentElement> FavIconExt for E {
    fn when_fav(self, is_fav: bool, p: NotoPalette) -> Self {
        if is_fav {
            self.child(svg_icon("icons/star.svg", 12.0, p.foreground))
        } else {
            self
        }
    }
}
