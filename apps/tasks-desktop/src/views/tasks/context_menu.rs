use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{
    ConfirmModalState, ContextMenuSub, DeleteConfirmState, DetailPopoverKind,
};
use crate::shell::ui_kit::{
    arke_danger_btn, arke_icon_btn, arke_primary_btn, arke_standard_btn, tauri_dialog_backdrop,
    tauri_dialog_card, tauri_dialog_footer, tauri_dialog_header, tauri_dropdown_shell,
    tauri_menu_divider, tauri_popover_shell,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::task_row::deterministic_tag_color;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::filters::{active_projects, find_tag_color_hex, project_color_hex};
use notoplus_domain::i18n::{DesktopStrings, desktop_strings_for};
use notoplus_domain::models::{LocaleMode, TaskRecord};
use notoplus_domain::recurrence::parse_virtual_task_id;

fn ctx_menu_row(
    id: impl Into<SharedString>,
    icon: &'static str,
    label: impl Into<SharedString>,
    flags: (bool, bool, bool), // (active, has_chevron, destructive)
    p: NotoPalette,
    on_click: impl Fn(&mut NotoShell, &gpui::ClickEvent, &mut gpui::Window, &mut Context<NotoShell>)
    + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (active, has_chevron, destructive) = flags;
    let fg = if destructive {
        p.destructive
    } else {
        p.foreground
    };
    let mut row = div()
        .id(id.into())
        .w_full()
        .h(px(30.))
        .px(px(6.))
        .rounded(px(6.))
        .bg(if active {
            p.wash_strong()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .cursor_pointer()
        .hover(move |s| {
            if destructive {
                s.bg(p.destructive_soft())
            } else {
                s.bg(p.wash())
            }
        })
        .active(move |s| s.bg(p.wash_strong()))
        .on_click(cx.listener(on_click))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon(icon, 16.0, fg))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(fg)
                        .child(label.into()),
                ),
        );
    if has_chevron {
        row = row.child(svg_icon("icons/chevron-right.svg", 14.0, p.muted_fg));
    }
    row.into_any_element()
}

fn render_ctx_move_project_list(
    shell: &NotoShell,
    task: &TaskRecord,
    query: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let tid = task.id.clone();
    let tid_none = tid.clone();
    let mut projects = active_projects(&shell.snapshot);
    projects.sort_by_key(|a| a.name.to_lowercase());

    let mut list = div()
        .id("ctx-sub-move-scroll")
        .max_h(px(240.))
        .overflow_y_scroll()
        .p(px(6.))
        .flex()
        .flex_col()
        .gap(px(2.));

    if query.is_empty() {
        let is_none = task.project_id.is_none();
        list = list.child(
            div()
                .id("ctx-sub-proj-none")
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.assign_task_project(&tid_none, None, c);
                    this.tasks_ui.context_menu = None;
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/inbox.svg", 16.0, p.body_fg()))
                        .child(div().text_size(px(FS_SM)).text_color(p.foreground).child(
                            if is_vi {
                                "Không có dự án"
                            } else {
                                "No Project"
                            },
                        )),
                )
                .child(if is_none {
                    svg_icon("icons/check.svg", 14.0, p.primary)
                } else {
                    div().w(px(14.)).into_any_element()
                }),
        );
    }

    for (idx, proj) in projects.into_iter().enumerate() {
        if !query.is_empty() && !proj.name.to_lowercase().contains(query) {
            continue;
        }
        let target_task_id = tid.clone();
        let pid = proj.id.clone();
        let active = task.project_id.as_deref() == Some(proj.id.as_str());
        let accent = hsla_from_hex(&project_color_hex(&proj));
        list = list.child(
            div()
                .id(SharedString::from(format!("ctx-sub-proj-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash()))
                .on_click(cx.listener(move |this, _, _, c| {
                    this.assign_task_project(&target_task_id, Some(pid.clone()), c);
                    this.tasks_ui.context_menu = None;
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon(
                            project_icon_path(proj.icon.as_deref()),
                            16.0,
                            accent,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .truncate()
                                .text_size(px(FS_SM))
                                .font_weight(if active {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(p.foreground)
                                .child(proj.name),
                        ),
                )
                .child(if active {
                    svg_icon("icons/check.svg", 14.0, p.primary)
                } else {
                    div().w(px(14.)).into_any_element()
                }),
        );
    }
    list.into_any_element()
}

fn render_ctx_move_submenu(
    shell: &NotoShell,
    task: &TaskRecord,
    pos: (f32, f32),
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (sub_x, sub_y) = pos;
    let query = shell
        .tasks_ui
        .detail_popovers
        .project_search_query
        .trim()
        .to_lowercase();

    tauri_popover_shell("ctx-sub-move-pop", 256.0, p)
        .absolute()
        .left(px(sub_x))
        .top(px(sub_y))
        .overflow_hidden()
        .child(
            div()
                .px(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/search.svg", 15.0, p.muted_fg))
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        Input::new(&shell.tasks_ui.detail_popovers.project_search_input)
                            .appearance(false),
                    ),
                ),
        )
        .child(render_ctx_move_project_list(shell, task, &query, p, cx))
        .into_any_element()
}

fn render_ctx_tags_list(
    shell: &NotoShell,
    draft_tags: &[String],
    query: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut tags: Vec<_> = shell.snapshot.tags.iter().collect();
    tags.sort_by_key(|a| a.name.to_lowercase());

    let mut list = div()
        .id("ctx-sub-tags-scroll")
        .max_h(px(240.))
        .overflow_y_scroll()
        .p(px(4.))
        .flex()
        .flex_col()
        .gap(px(2.));

    let mut shown = 0_usize;
    for (idx, tag) in tags.into_iter().enumerate() {
        let clean = tag.name.trim().trim_start_matches('#');
        if clean.is_empty() || (!query.is_empty() && !clean.to_lowercase().contains(query)) {
            continue;
        }
        shown += 1;
        let is_on = draft_tags.iter().any(|t| t.eq_ignore_ascii_case(clean));
        let tag_str = clean.to_string();
        let accent = find_tag_color_hex(&shell.snapshot, clean)
            .map_or_else(|| deterministic_tag_color(clean), hsla_from_hex);
        list = list.child(
            div()
                .id(SharedString::from(format!("ctx-sub-tag-{idx}")))
                .w_full()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(if is_on {
                    p.wash()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    if let Some(cm) = this.tasks_ui.context_menu.as_mut() {
                        if let Some(pos) = cm
                            .draft_tags
                            .iter()
                            .position(|t| t.eq_ignore_ascii_case(&tag_str))
                        {
                            cm.draft_tags.remove(pos);
                        } else {
                            cm.draft_tags.push(tag_str.clone());
                        }
                        c.notify();
                    }
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(div().size(px(12.)).rounded(px(3.)).bg(accent))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(if is_on {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(p.foreground)
                                .child(clean.to_string()),
                        ),
                )
                .child(if is_on {
                    svg_icon("icons/check.svg", 14.0, p.primary)
                } else {
                    div().w(px(14.)).into_any_element()
                }),
        );
    }
    if shown == 0 {
        list = list.child(
            div()
                .py(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(if is_vi {
                    "Không tìm thấy thẻ nào."
                } else {
                    "No tags found."
                }),
        );
    }
    list.into_any_element()
}

fn render_ctx_tags_submenu(
    shell: &NotoShell,
    task: &TaskRecord,
    draft_tags: &[String],
    pos: (f32, f32),
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (sub_x, sub_y) = pos;
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let query = shell
        .tasks_ui
        .detail_tag_input
        .read(cx)
        .value()
        .trim()
        .trim_start_matches('#')
        .to_lowercase();
    let tid = task.id.clone();

    tauri_popover_shell("ctx-sub-tags-pop", 256.0, p)
        .absolute()
        .left(px(sub_x))
        .top(px(sub_y))
        .overflow_hidden()
        .child(
            div()
                .px(px(10.))
                .py(px(6.))
                .border_b_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/search.svg", 15.0, p.muted_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.tasks_ui.detail_tag_input).appearance(false)),
                ),
        )
        .child(render_ctx_tags_list(shell, draft_tags, &query, p, cx))
        .child(
            div()
                .p(px(8.))
                .border_t_1()
                .border_color(p.border)
                .bg(p.muted)
                .flex()
                .gap(px(6.))
                .child(
                    arke_standard_btn("ctx-sub-tags-cancel", false, p)
                        .flex_1()
                        .on_click(cx.listener(|this, _, _, c| {
                            if let Some(cm) = this.tasks_ui.context_menu.as_mut() {
                                cm.active_sub = None;
                                c.notify();
                            }
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(strings.common_cancel_btn),
                        ),
                )
                .child(
                    arke_primary_btn("ctx-sub-tags-save", p)
                        .flex_1()
                        .on_click(cx.listener(move |this, _, _, c| {
                            let next_tags = this
                                .tasks_ui
                                .context_menu
                                .take()
                                .map_or_default(|cm| cm.draft_tags);
                            this.set_task_tags(&tid, next_tags, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.primary_fg)
                                .child(if is_vi { "Lưu thẻ" } else { "Save Tags" }),
                        ),
                ),
        )
        .into_any_element()
}

fn render_task_context_menu_card(
    task: &TaskRecord,
    action_id: String,
    active_sub: Option<ContextMenuSub>,
    pos: (f32, f32),
    locale: LocaleMode,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let (left_x, top_y) = pos;
    let is_vi = locale == LocaleMode::Vi;
    let is_wont_do = task.is_cancelled();
    let tid_open = task.id.clone();
    let tid_dup = task.id.clone();
    let tid_wont = action_id.clone();
    let tid_del = action_id;
    let init_tags = task.tags.clone().unwrap_or_default();

    tauri_dropdown_shell("task-context-menu-card", 224.0, p)
        .absolute()
        .left(px(left_x))
        .top(px(top_y))
        .child(ctx_menu_row(
            "ctx-edit",
            "icons/pencil.svg",
            if is_vi { "Chỉnh sửa" } else { "Edit" },
            (false, false, false),
            p,
            move |this, _, _, c| {
                this.tasks_ui.context_menu = None;
                this.select_task(Some(tid_open.clone()), c);
            },
            cx,
        ))
        .child(ctx_menu_row(
            "ctx-wont",
            "icons/circle-x.svg",
            if is_wont_do {
                strings.detail_restore_btn
            } else {
                strings.detail_wont_do_btn
            },
            (false, false, false),
            p,
            move |this, _, _, c| {
                this.tasks_ui.context_menu = None;
                this.toggle_task_cancelled(&tid_wont, c);
            },
            cx,
        ))
        .child(ctx_menu_row(
            "ctx-move-to",
            "icons/folder.svg",
            if is_vi {
                "Di chuyển đến"
            } else {
                "Move to"
            },
            (active_sub == Some(ContextMenuSub::MoveTo), true, false),
            p,
            |this, _, w, c| {
                if let Some(cm) = this.tasks_ui.context_menu.as_mut() {
                    cm.active_sub = if cm.active_sub == Some(ContextMenuSub::MoveTo) {
                        None
                    } else {
                        Some(ContextMenuSub::MoveTo)
                    };
                }
                this.tasks_ui.detail_popovers.project_search_query.clear();
                this.tasks_ui
                    .detail_popovers
                    .project_search_input
                    .update(c, |s, ic| s.set_value("", w, ic));
                c.notify();
            },
            cx,
        ))
        .child(ctx_menu_row(
            "ctx-tags",
            "icons/tag.svg",
            strings.task_nav_tags,
            (active_sub == Some(ContextMenuSub::Tags), true, false),
            p,
            move |this, _, w, c| {
                if let Some(cm) = this.tasks_ui.context_menu.as_mut() {
                    if cm.active_sub == Some(ContextMenuSub::Tags) {
                        cm.active_sub = None;
                    } else {
                        cm.active_sub = Some(ContextMenuSub::Tags);
                        cm.draft_tags.clone_from(&init_tags);
                    }
                }
                this.tasks_ui
                    .detail_tag_input
                    .update(c, |s, ic| s.set_value("", w, ic));
                c.notify();
            },
            cx,
        ))
        .child(tauri_menu_divider(p))
        .child(ctx_menu_row(
            "ctx-dup",
            "icons/copy.svg",
            strings.detail_duplicate_btn,
            (false, false, false),
            p,
            move |this, _, _, c| {
                this.tasks_ui.context_menu = None;
                this.duplicate_task_by_id(&tid_dup, c);
            },
            cx,
        ))
        .child(ctx_menu_row(
            "ctx-del",
            "icons/trash.svg",
            strings.detail_delete_btn,
            (false, false, true),
            p,
            move |this, _, _, c| {
                this.tasks_ui.context_menu = None;
                this.request_delete_task_by_id(&tid_del, c);
            },
            cx,
        ))
        .into_any_element()
}

pub(crate) fn render_task_context_menu_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let cm = shell.tasks_ui.context_menu.as_ref()?;
    let lookup_id = parse_virtual_task_id(&cm.task_id).map_or(cm.task_id.as_str(), |(src, _)| src);
    let task = shell.snapshot.tasks.iter().find(|t| t.id == lookup_id)?;
    let strings = desktop_strings_for(shell.locale);
    let zoom = crate::theme::current_ui_zoom();
    let left_x = (cm.anchor_x / zoom)
        .min((shell.viewport_width - 236.0).max(8.0))
        .max(8.0);
    let top_y = (cm.anchor_y / zoom).clamp(48.0, (shell.viewport_height - 260.0).max(48.0));

    let sub_x = if left_x + 228.0 + 260.0 <= shell.viewport_width {
        left_x + 228.0
    } else {
        (left_x - 260.0).max(8.0)
    };
    let sub_y = (top_y + 44.0).min((shell.viewport_height - 340.0).max(48.0));

    let mut backdrop = div()
        .id("task-context-menu-backdrop")
        .absolute()
        .inset_0()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, c| {
                this.tasks_ui.context_menu = None;
                c.notify();
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, _, _, c| {
                this.tasks_ui.context_menu = None;
                c.notify();
            }),
        )
        .child(render_task_context_menu_card(
            task,
            cm.task_id.clone(),
            cm.active_sub,
            (left_x, top_y),
            shell.locale,
            strings,
            p,
            cx,
        ));

    match cm.active_sub {
        Some(ContextMenuSub::MoveTo) => {
            backdrop = backdrop.child(render_ctx_move_submenu(shell, task, (sub_x, sub_y), p, cx));
        }
        Some(ContextMenuSub::Tags) => {
            backdrop = backdrop.child(render_ctx_tags_submenu(
                shell,
                task,
                &cm.draft_tags,
                (sub_x, sub_y),
                p,
                cx,
            ));
        }
        None => {}
    }

    Some(backdrop.into_any_element())
}

/// Exact Tauri `AlertDialog` for deleting tasks (both list & detail panel, `384px`, no `×`).
pub(crate) fn render_task_delete_confirm_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let DeleteConfirmState::Pending {
        task_id,
        is_recurring,
    } = &shell.tasks_ui.delete_confirm
    else {
        return None;
    };
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let recurring = *is_recurring;
    let lookup_id = parse_virtual_task_id(task_id).map_or(task_id.as_str(), |(src, _)| src);
    let task_title = shell
        .snapshot
        .tasks
        .iter()
        .find(|t| t.id == lookup_id)
        .map_or("", |t| t.title.as_str());

    let title = if recurring {
        if is_vi {
            "Xoá công việc lặp lại?"
        } else {
            "Delete recurring task?"
        }
    } else if is_vi {
        "Bạn có chắc chắn muốn xoá?"
    } else {
        "Are you absolutely sure?"
    };
    let desc = if recurring {
        if is_vi {
            format!("Chọn xoá chỉ phiên này hay toàn bộ chuỗi lặp của \"{task_title}\".")
        } else {
            format!(
                "Choose whether to delete only this occurrence of \"{task_title}\" or the entire series."
            )
        }
    } else if is_vi {
        "Hành động này không thể hoàn tác. Công việc sẽ bị xoá vĩnh viễn.".to_string()
    } else {
        "This action cannot be undone. This will permanently delete the task.".to_string()
    };

    let mut actions = div().flex().flex_wrap().justify_end().gap(px(8.)).child(
        arke_standard_btn("root-del-cancel", false, p)
            .on_click(cx.listener(|this, _, _, c| {
                this.tasks_ui.delete_confirm = DeleteConfirmState::None;
                c.notify();
            }))
            .child(
                div()
                    .text_size(px(FS_SM))
                    .text_color(p.foreground)
                    .child(strings.auth_cancel),
            ),
    );
    if recurring {
        actions = actions
            .child(
                arke_standard_btn("root-del-single", false, p)
                    .on_click(cx.listener(|this, _, _, c| this.confirm_delete_task(false, c)))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .text_color(p.foreground)
                            .child(strings.detail_delete_single),
                    ),
            )
            .child(
                arke_danger_btn("root-del-series", p)
                    .on_click(cx.listener(|this, _, _, c| this.confirm_delete_task(true, c)))
                    .child(
                        div()
                            .text_size(px(FS_SM))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(NotoPalette::destructive_fg())
                            .child(strings.detail_delete_series),
                    ),
            );
    } else {
        actions = actions.child(
            arke_danger_btn("root-del-confirm", p)
                .on_click(cx.listener(|this, _, _, c| this.confirm_delete_task(false, c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NotoPalette::destructive_fg())
                        .child(if is_vi { "Xoá" } else { "Delete" }),
                ),
        );
    }

    let dialog = tauri_dialog_card("root-task-del-card", 384.0, p)
        .child(tauri_dialog_header(
            title,
            Some(SharedString::from(desc)),
            None,
            None,
            p,
        ))
        .child(tauri_dialog_footer(None, actions.into_any_element(), p));

    Some(
        tauri_dialog_backdrop("root-task-del-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.delete_confirm = DeleteConfirmState::None;
                    c.notify();
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}

/// Exact Tauri `TaskRepeatEditConfirmPopover`: `320px` non-modal popover (NO dim veil),
/// `32×32` circular `IconRepeat` badge, description, and 2 stacked full-width secondary buttons.
pub(crate) fn render_repeat_edit_scope_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if shell.tasks_ui.detail_popovers.kind != DetailPopoverKind::RepeatEditScope {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let desc = if is_vi {
        "Công việc này nằm trong chuỗi lặp. Sửa chỉ phiên này hay tất cả các phiên tiếp theo?"
    } else {
        "This task is part of a repeating series. Edit this occurrence or all future ones?"
    };

    let pop = tauri_popover_shell("repeat-edit-scope-card", 320.0, p)
        .absolute()
        .top(px(108.))
        .right(px(28.))
        .p(px(12.))
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(32.))
                        .flex_none()
                        .rounded(px(999.))
                        .bg(p.muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon("icons/repeat.svg", 16.0, p.foreground)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.heading_fg())
                                .child(strings.detail_repeat_edit_title),
                        )
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.muted_fg)
                                .child(desc),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .id("modal-split-single")
                        .w_full()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(p.muted)
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.apply_pending_repeat_edit_scope(true, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.heading_fg())
                                .child(strings.detail_repeat_edit_single),
                        ),
                )
                .child(
                    div()
                        .id("modal-split-series")
                        .w_full()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(8.))
                        .bg(p.muted)
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.apply_pending_repeat_edit_scope(false, c);
                        }))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.heading_fg())
                                .child(strings.detail_repeat_edit_series),
                        ),
                ),
        );

    Some(
        div()
            .id("repeat-edit-scope-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.detail_popovers.pending_repeat_action = None;
                    this.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
                    c.notify();
                }),
            )
            .child(pop)
            .into_any_element(),
    )
}

fn confirm_modal_copy(
    state: &ConfirmModalState,
    is_vi: bool,
) -> Option<(&'static str, String, &'static str)> {
    match state {
        ConfirmModalState::DeleteTag(name) => Some((
            if is_vi { "Xoá thẻ" } else { "Delete Tag" },
            if is_vi {
                format!("Bạn có chắc muốn xoá thẻ \"{name}\"? Thẻ sẽ bị gỡ khỏi tất cả công việc.")
            } else {
                format!(
                    "Are you sure you want to delete tag \"{name}\"? It will be removed from all tasks."
                )
            },
            if is_vi { "Xoá" } else { "Delete" },
        )),
        ConfirmModalState::DeleteProject { name, .. } => Some((
            if is_vi {
                "Xoá dự án"
            } else {
                "Delete Project"
            },
            if is_vi {
                format!(
                    "Bạn có chắc muốn xoá dự án \"{name}\"? Các công việc bên trong sẽ chuyển về Hộp thư đến."
                )
            } else {
                format!(
                    "Are you sure you want to delete project \"{name}\"? Tasks inside will move to No Project."
                )
            },
            if is_vi { "Xoá" } else { "Delete" },
        )),
        ConfirmModalState::BulkDeleteTasks(count) => Some((
            if is_vi {
                "Xoá nhiều công việc"
            } else {
                "Delete Selected Tasks"
            },
            if is_vi {
                format!("Bạn có chắc chắn muốn xoá vĩnh viễn {count} công việc đã chọn?")
            } else {
                format!("Are you sure you want to permanently delete {count} selected task(s)?")
            },
            if is_vi { "Xoá" } else { "Delete" },
        )),
        ConfirmModalState::None => None,
    }
}

/// Exact Tauri `ConfirmModal` (`448px` Dialog, `IconInfoCircle` + title + muted body + recessed footer).
pub(crate) fn render_global_confirm_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let state = shell.tasks_ui.confirm_modal.clone();
    let is_vi = shell.locale == LocaleMode::Vi;
    let (title, message, confirm_lbl) = confirm_modal_copy(&state, is_vi)?;
    let strings = desktop_strings_for(shell.locale);

    let close_btn = arke_icon_btn("gcm-close-x", 32.0, false, p)
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.confirm_modal = ConfirmModalState::None;
            c.notify();
        }))
        .child(svg_icon("icons/x.svg", 16.0, p.muted_fg))
        .into_any_element();

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_standard_btn("gcm-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.confirm_modal = ConfirmModalState::None;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.common_cancel_btn),
                ),
        )
        .child(
            arke_danger_btn("gcm-confirm", p)
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.confirm_modal = ConfirmModalState::None;
                    match &state {
                        ConfirmModalState::DeleteTag(name) => this.delete_global_tag(name, c),
                        ConfirmModalState::DeleteProject { project_id, .. } => {
                            this.delete_project(project_id, c);
                        }
                        ConfirmModalState::BulkDeleteTasks(_) => {
                            this.bulk_delete_selected_tasks(c);
                        }
                        ConfirmModalState::None => {}
                    }
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NotoPalette::destructive_fg())
                        .child(confirm_lbl),
                ),
        )
        .into_any_element();

    let dialog = tauri_dialog_card("global-confirm-card", 448.0, p)
        .child(tauri_dialog_header(
            title,
            None,
            Some(("icons/info-circle.svg", p.primary)),
            Some(close_btn),
            p,
        ))
        .child(
            div()
                .px(px(16.))
                .pb(px(16.))
                .text_size(px(FS_SM))
                .text_color(p.muted_fg)
                .child(message),
        )
        .child(tauri_dialog_footer(None, footer_right, p));

    Some(
        tauri_dialog_backdrop("global-confirm-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.confirm_modal = ConfirmModalState::None;
                    c.notify();
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}

/// Floating `160px` Tauri `BoardProjectCard` `⋮` dropdown menu (never shifts project list layout).
pub(crate) fn render_board_project_menu_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let pid = shell.tasks_ui.board_ui.project_menu_id.as_ref()?;
    let proj = shell.snapshot.projects.iter().find(|pr| pr.id == *pid)?;
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let zoom = crate::theme::current_ui_zoom();
    let (anchor_x, anchor_y) = shell
        .tasks_ui
        .board_ui
        .project_menu_anchor
        .unwrap_or((380.0 * zoom, 140.0 * zoom));
    let left_x = (anchor_x / zoom).clamp(8.0, (shell.viewport_width - 172.0).max(8.0));
    let top_y = (anchor_y / zoom + 6.0).clamp(48.0, (shell.viewport_height - 130.0).max(48.0));

    let pid_edit = proj.id.clone();
    let pid_arch = proj.id.clone();
    let pid_del = proj.id.clone();
    let pname_del = proj.name.clone();

    let menu = tauri_dropdown_shell("board-proj-float-menu", 160.0, p)
        .absolute()
        .left(px(left_x))
        .top(px(top_y))
        .child(ctx_menu_row(
            "bpm-edit",
            "icons/pencil.svg",
            if is_vi { "Sửa" } else { "Edit" },
            (false, false, false),
            p,
            move |this, _, _, c| {
                this.tasks_ui.board_ui.project_menu_id = None;
                this.tasks_ui.board_ui.project_menu_anchor = None;
                this.open_edit_project_modal(&pid_edit, c);
            },
            cx,
        ))
        .child(ctx_menu_row(
            "bpm-archive",
            "icons/archive.svg",
            if is_vi { "Lưu trữ" } else { "Archive" },
            (false, false, false),
            p,
            move |this, _, _, c| {
                this.tasks_ui.board_ui.project_menu_id = None;
                this.tasks_ui.board_ui.project_menu_anchor = None;
                this.toggle_project_archive(&pid_arch, c);
            },
            cx,
        ))
        .child(ctx_menu_row(
            "bpm-delete",
            "icons/trash.svg",
            strings.detail_delete_btn,
            (false, false, true),
            p,
            move |this, _, _, c| {
                this.tasks_ui.board_ui.project_menu_id = None;
                this.tasks_ui.board_ui.project_menu_anchor = None;
                this.tasks_ui.confirm_modal = ConfirmModalState::DeleteProject {
                    project_id: pid_del.clone(),
                    name: pname_del.clone(),
                };
                c.notify();
            },
            cx,
        ));

    Some(
        div()
            .id("board-proj-menu-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.board_ui.project_menu_id = None;
                    this.tasks_ui.board_ui.project_menu_anchor = None;
                    c.notify();
                }),
            )
            .child(menu)
            .into_any_element(),
    )
}
