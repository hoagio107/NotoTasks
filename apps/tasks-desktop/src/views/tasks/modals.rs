use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::{DatePopoverSubView, ProjectSubPicker};
use crate::shell::ui_kit::{
    PROJECT_ICON_CATALOG, TAURI_COLOR_PALETTE, arke_icon_btn, arke_primary_btn, arke_quiet_btn,
    arke_standard_btn, tauri_dialog_backdrop, tauri_dialog_card, tauri_dialog_footer,
    tauri_dialog_header, tauri_popover_shell,
};
use crate::theme::px;
use crate::theme::{FS_SM, FS_XS, NotoPalette, hsla_from_hex};
use crate::views::tasks::board::project_icon_path;
use crate::views::tasks::calendar_picker::{TauriCalendarSpec, render_tauri_calendar_inline};
use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, div,
};
use gpui_component::input::Input;
use notoplus_domain::filters::{active_projects, project_color_hex};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::LocaleMode;

/// Shared Tauri 40-color `ColorPicker` grid (10 columns × 4 rows + Default Color reset).
pub(crate) fn render_tauri_color_picker_panel(
    id_prefix: &'static str,
    selected_hex: &str,
    locale: LocaleMode,
    p: NotoPalette,
    on_pick: impl Fn(&mut NotoShell, String, &mut Context<NotoShell>) + Clone + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = locale == LocaleMode::Vi;
    let on_default = on_pick.clone();
    let mut rows_col = div().flex().flex_col().gap(px(4.));
    for (r_idx, chunk) in TAURI_COLOR_PALETTE.chunks(10).enumerate() {
        let mut row = div().flex().items_center().gap(px(4.));
        for (c_idx, hex) in chunk.iter().enumerate() {
            let active = selected_hex.eq_ignore_ascii_case(hex);
            let picked = (*hex).to_string();
            let cb = on_pick.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-c-{r_idx}-{c_idx}")))
                    .size(px(22.))
                    .rounded(px(4.))
                    .bg(hsla_from_hex(hex))
                    .border_2()
                    .border_color(if active {
                        p.foreground
                    } else {
                        gpui::transparent_black()
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(p.foreground))
                    .on_click(cx.listener(move |this, _, _, c| {
                        cb(this, picked.clone(), c);
                    })),
            );
        }
        rows_col = rows_col.child(row);
    }

    tauri_popover_shell(
        SharedString::from(format!("{id_prefix}-color-pop")),
        272.0,
        p,
    )
    .p(px(10.))
    .gap(px(8.))
    .child(
        arke_standard_btn(SharedString::from(format!("{id_prefix}-c-def")), false, p)
            .w_full()
            .h(px(28.))
            .on_click(cx.listener(move |this, _, _, c| {
                on_default(this, "#3B82F6".to_string(), c);
            }))
            .child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.foreground)
                    .child(if is_vi {
                        "Màu mặc định"
                    } else {
                        "Default Color"
                    }),
            ),
    )
    .child(rows_col)
    .into_any_element()
}

/// Shared Tauri 16-icon `IconPicker` grid (`4×4` / `8×2`).
pub(crate) fn render_tauri_icon_picker_panel(
    id_prefix: &'static str,
    selected_icon: &str,
    accent_hex: &str,
    p: NotoPalette,
    on_pick: impl Fn(&mut NotoShell, String, &mut Context<NotoShell>) + Clone + 'static,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let accent = hsla_from_hex(accent_hex);
    let mut rows_col = div().flex().flex_col().gap(px(4.));
    for (r_idx, chunk) in PROJECT_ICON_CATALOG.chunks(8).enumerate() {
        let mut row = div().flex().items_center().gap(px(4.));
        for (c_idx, icon_name) in chunk.iter().enumerate() {
            let active = selected_icon == *icon_name;
            let picked = (*icon_name).to_string();
            let cb = on_pick.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("{id_prefix}-i-{r_idx}-{c_idx}")))
                    .size(px(30.))
                    .rounded(px(6.))
                    .bg(if active {
                        p.primary_soft()
                    } else {
                        gpui::transparent_black()
                    })
                    .border_1()
                    .border_color(if active { p.primary } else { p.border })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.wash()))
                    .on_click(cx.listener(move |this, _, _, c| {
                        cb(this, picked.clone(), c);
                    }))
                    .child(svg_icon(
                        project_icon_path(Some(*icon_name)),
                        16.0,
                        if active { accent } else { p.body_fg() },
                    )),
            );
        }
        rows_col = rows_col.child(row);
    }

    tauri_popover_shell(
        SharedString::from(format!("{id_prefix}-icon-pop")),
        286.0,
        p,
    )
    .p(px(10.))
    .child(rows_col)
    .into_any_element()
}

fn render_edit_project_pickers_row(
    cur_icon: &str,
    cur_color: &str,
    sub_picker: Option<ProjectSubPicker>,
    is_vi: bool,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(28.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(if is_vi { "Biểu tượng" } else { "Icon" }),
                )
                .child(
                    div()
                        .id("ep-trigger-icon")
                        .size(px(44.))
                        .rounded(px(8.))
                        .bg(p.muted)
                        .border_1()
                        .border_color(if sub_picker == Some(ProjectSubPicker::Icon) {
                            p.primary
                        } else {
                            p.border
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.board_ui.project_modal_sub_picker =
                                if this.tasks_ui.board_ui.project_modal_sub_picker
                                    == Some(ProjectSubPicker::Icon)
                                {
                                    None
                                } else {
                                    Some(ProjectSubPicker::Icon)
                                };
                            c.notify();
                        }))
                        .child(svg_icon(
                            project_icon_path(Some(cur_icon)),
                            24.0,
                            hsla_from_hex(cur_color),
                        )),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(if is_vi { "Màu sắc" } else { "Color" }),
                )
                .child(
                    div()
                        .id("ep-trigger-color")
                        .size(px(44.))
                        .p(px(6.))
                        .rounded(px(8.))
                        .bg(p.muted)
                        .border_1()
                        .border_color(if sub_picker == Some(ProjectSubPicker::Color) {
                            p.primary
                        } else {
                            p.border
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.wash_strong()))
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.board_ui.project_modal_sub_picker =
                                if this.tasks_ui.board_ui.project_modal_sub_picker
                                    == Some(ProjectSubPicker::Color)
                                {
                                    None
                                } else {
                                    Some(ProjectSubPicker::Color)
                                };
                            c.notify();
                        }))
                        .child(
                            div()
                                .size(px(30.))
                                .rounded(px(4.))
                                .bg(hsla_from_hex(cur_color))
                                .border_1()
                                .border_color(p.border),
                        ),
                ),
        )
        .into_any_element()
}

#[derive(Clone, Copy)]
struct ProjectDateFieldSpec {
    id: &'static str,
    clear_id: &'static str,
    label: &'static str,
    value: Option<chrono::NaiveDate>,
    target: ProjectSubPicker,
}

fn render_project_date_trigger(
    spec: ProjectDateFieldSpec,
    sub_picker: Option<ProjectSubPicker>,
    df: notoplus_domain::models::DateFormatMode,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let text = spec
        .value
        .map_or_else(|| spec.label.to_string(), |d| df.format_naive_date(d));
    let is_active = sub_picker == Some(spec.target);
    let target = spec.target;
    div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.muted_fg)
                .child(spec.label),
        )
        .child(
            div()
                .id(spec.id)
                .w_full()
                .h(px(34.))
                .px(px(10.))
                .rounded(px(7.))
                .bg(p.muted)
                .border_1()
                .border_color(if is_active { p.primary } else { p.border })
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(p.wash_strong()))
                .on_click(cx.listener(move |this, _, _, c| {
                    let bu = &mut this.tasks_ui.board_ui;
                    bu.project_modal_sub_picker = if bu.project_modal_sub_picker == Some(target) {
                        None
                    } else {
                        let fallback = match target {
                            ProjectSubPicker::StartDate => bu.editing_project_start_date,
                            ProjectSubPicker::EndDate => bu
                                .editing_project_end_date
                                .or(bu.editing_project_start_date),
                            _ => None,
                        };
                        bu.editing_project_cal_anchor =
                            fallback.unwrap_or_else(|| Local::now().date_naive());
                        bu.editing_project_cal_sub = DatePopoverSubView::Date;
                        Some(target)
                    };
                    c.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(svg_icon(
                            "icons/calendar.svg",
                            14.0,
                            if spec.value.is_some() {
                                p.readable_accent
                            } else {
                                p.muted_fg
                            },
                        ))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(FS_XS))
                                .text_color(if spec.value.is_some() {
                                    p.foreground
                                } else {
                                    p.muted_fg
                                })
                                .child(text),
                        ),
                )
                .when(spec.value.is_some(), |el| {
                    el.child(
                        div()
                            .id(spec.clear_id)
                            .size(px(18.))
                            .rounded(px(4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(move |s| s.bg(p.wash_strong()))
                            .on_click(cx.listener(move |this, _, _, c| {
                                c.stop_propagation();
                                match target {
                                    ProjectSubPicker::StartDate => {
                                        this.tasks_ui.board_ui.editing_project_start_date = None;
                                    }
                                    ProjectSubPicker::EndDate => {
                                        this.tasks_ui.board_ui.editing_project_end_date = None;
                                    }
                                    _ => {}
                                }
                                c.notify();
                            }))
                            .child(svg_icon("icons/x.svg", 11.0, p.muted_fg)),
                    )
                }),
        )
        .into_any_element()
}

fn render_edit_project_dates_row(
    shell: &NotoShell,
    sub_picker: Option<ProjectSubPicker>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let bu = &shell.tasks_ui.board_ui;
    let df = shell.prefs.date_format;
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(render_project_date_trigger(
            ProjectDateFieldSpec {
                id: "ep-trigger-start-date",
                clear_id: "ep-clear-start-date",
                label: strings.project_start_date,
                value: bu.editing_project_start_date,
                target: ProjectSubPicker::StartDate,
            },
            sub_picker,
            df,
            p,
            cx,
        ))
        .child(render_project_date_trigger(
            ProjectDateFieldSpec {
                id: "ep-trigger-end-date",
                clear_id: "ep-clear-end-date",
                label: strings.project_end_date,
                value: bu.editing_project_end_date,
                target: ProjectSubPicker::EndDate,
            },
            sub_picker,
            df,
            p,
            cx,
        ))
        .into_any_element()
}

fn render_edit_project_modal_body(
    shell: &NotoShell,
    cur_icon: &str,
    cur_color: &str,
    sub_picker: Option<ProjectSubPicker>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut body = div()
        .px(px(16.))
        .pb(px(16.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.muted_fg)
                        .child(if is_vi {
                            "Tên dự án"
                        } else {
                            "Project name"
                        }),
                )
                .child(Input::new(
                    &shell.tasks_ui.board_ui.editing_project_name_input,
                )),
        )
        .child(render_edit_project_pickers_row(
            cur_icon, cur_color, sub_picker, is_vi, p, cx,
        ))
        .child(render_edit_project_dates_row(shell, sub_picker, p, cx));

    match sub_picker {
        Some(ProjectSubPicker::Icon) => {
            body = body.child(render_tauri_icon_picker_panel(
                "ep-mod",
                cur_icon,
                cur_color,
                p,
                |this, ico, c| {
                    this.tasks_ui.board_ui.editing_project_icon = Some(ico);
                    this.tasks_ui.board_ui.project_modal_sub_picker = None;
                    c.notify();
                },
                cx,
            ));
        }
        Some(ProjectSubPicker::Color) => {
            body = body.child(render_tauri_color_picker_panel(
                "ep-mod",
                cur_color,
                shell.locale,
                p,
                |this, hex, c| {
                    this.tasks_ui.board_ui.editing_project_color_hex = hex;
                    this.tasks_ui.board_ui.project_modal_sub_picker = None;
                    c.notify();
                },
                cx,
            ));
        }
        Some(kind @ (ProjectSubPicker::StartDate | ProjectSubPicker::EndDate)) => {
            let bu = &shell.tasks_ui.board_ui;
            let spec = TauriCalendarSpec {
                id_prefix: "ep-cal",
                anchor_month: bu.editing_project_cal_anchor,
                selected_start: bu.editing_project_start_date,
                selected_end: bu.editing_project_end_date,
                sub_view: bu.editing_project_cal_sub,
                show_lunar: shell.prefs.task_view_prefs.show_lunar_calendar,
                locale: shell.locale,
            };
            let cal = render_tauri_calendar_inline(
                &spec,
                p,
                move |this, picked, c| {
                    let b = &mut this.tasks_ui.board_ui;
                    if kind == ProjectSubPicker::StartDate {
                        b.editing_project_start_date = Some(picked);
                        if b.editing_project_end_date.is_some_and(|e| e < picked) {
                            b.editing_project_end_date = Some(picked);
                        }
                    } else {
                        b.editing_project_end_date = Some(picked);
                        if b.editing_project_start_date.is_none_or(|s| picked < s) {
                            b.editing_project_start_date = Some(picked);
                        }
                    }
                    b.editing_project_cal_anchor = picked;
                    b.project_modal_sub_picker = None;
                    c.notify();
                },
                |this, next_anchor, next_sub, c| {
                    this.tasks_ui.board_ui.editing_project_cal_anchor = next_anchor;
                    this.tasks_ui.board_ui.editing_project_cal_sub = next_sub;
                    c.notify();
                },
                cx,
            );
            body = body.child(
                div()
                    .w_full()
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(p.lists_bg())
                    .border_1()
                    .border_color(p.border)
                    .child(cal),
            );
        }
        None => {}
    }
    body.into_any_element()
}

/// Exact Tauri `TaskProjectCreateModal` (`425px` Dialog, labeled Name input, side-by-side
/// Icon + Color preview buttons opening Tauri pickers, recessed Cancel/Save footer).
pub(crate) fn render_edit_project_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    let is_creating = shell.tasks_ui.board_ui.creating_project;
    if !is_creating && shell.tasks_ui.board_ui.editing_project_id.is_none() {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let modal_title = if is_creating {
        if is_vi {
            "Thêm dự án mới"
        } else {
            "Add new project"
        }
    } else if is_vi {
        "Sửa dự án"
    } else {
        "Edit project"
    };
    let cur_color = shell.tasks_ui.board_ui.editing_project_color_hex.as_str();
    let cur_icon = shell
        .tasks_ui
        .board_ui
        .editing_project_icon
        .as_deref()
        .unwrap_or("folder");
    let sub_picker = shell.tasks_ui.board_ui.project_modal_sub_picker;
    let name_blank = shell
        .tasks_ui
        .board_ui
        .editing_project_name_input
        .read(cx)
        .value()
        .trim()
        .is_empty();

    let close_btn = arke_icon_btn("ep-close-x", 32.0, false, p)
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.board_ui.creating_project = false;
            this.tasks_ui.board_ui.editing_project_id = None;
            this.tasks_ui.board_ui.project_modal_sub_picker = None;
            c.notify();
        }))
        .child(svg_icon("icons/x.svg", 16.0, p.muted_fg))
        .into_any_element();

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_quiet_btn("ep-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.board_ui.creating_project = false;
                    this.tasks_ui.board_ui.editing_project_id = None;
                    this.tasks_ui.board_ui.project_modal_sub_picker = None;
                    c.notify();
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .text_color(p.foreground)
                        .child(strings.auth_cancel),
                ),
        )
        .child(
            arke_primary_btn("ep-save", p)
                .when(name_blank, |b| b.opacity(0.45))
                .on_click(cx.listener(|this, _, _, c| this.commit_edit_project(c)))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(strings.detail_save_btn),
                ),
        )
        .into_any_element();

    let dialog = tauri_dialog_card("edit-project-modal-card", 425.0, p)
        .child(tauri_dialog_header(
            modal_title,
            None,
            None,
            Some(close_btn),
            p,
        ))
        .child(render_edit_project_modal_body(
            shell, cur_icon, cur_color, sub_picker, p, cx,
        ))
        .child(tauri_dialog_footer(None, footer_right, p));

    Some(
        tauri_dialog_backdrop("edit-project-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.board_ui.creating_project = false;
                    this.tasks_ui.board_ui.editing_project_id = None;
                    this.tasks_ui.board_ui.project_modal_sub_picker = None;
                    c.notify();
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}

fn render_edit_tag_modal_body(
    shell: &NotoShell,
    cur_color: &str,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut body = div()
        .px(px(16.))
        .pb(px(16.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_size(px(FS_SM))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.heading_fg())
                .child(if is_vi { "Tên" } else { "Name" }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .id("et-color-trigger")
                        .size(px(36.))
                        .flex_none()
                        .rounded(px(6.))
                        .bg(hsla_from_hex(cur_color))
                        .border_1()
                        .border_color(if shell.tasks_ui.edit_tag_color_picker_open {
                            p.foreground
                        } else {
                            p.border
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, c| {
                            this.tasks_ui.edit_tag_color_picker_open =
                                !this.tasks_ui.edit_tag_color_picker_open;
                            c.notify();
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(Input::new(&shell.tasks_ui.tag_rename_input)),
                ),
        );

    if shell.tasks_ui.edit_tag_color_picker_open {
        body = body.child(render_tauri_color_picker_panel(
            "et-mod",
            cur_color,
            shell.locale,
            p,
            |this, hex, c| {
                this.tasks_ui.edit_tag_color_hex = hex;
                this.tasks_ui.edit_tag_color_picker_open = false;
                c.notify();
            },
            cx,
        ));
    }
    body.into_any_element()
}

/// Exact Tauri `EditGlobalTagModal` (`425px` Dialog: 36×36 Color square trigger + Name input
/// + expandable Tauri `ColorPicker` + recessed Cancel / Save Changes footer).
pub(crate) fn render_edit_global_tag_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.edit_tag_modal_open {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let is_edit = shell.tasks_ui.renaming_tag.is_some();
    let title = if is_edit {
        if is_vi { "Sửa thẻ" } else { "Edit Tag" }
    } else if is_vi {
        "Tạo thẻ mới"
    } else {
        "Create Tag"
    };
    let cur_color = shell.tasks_ui.edit_tag_color_hex.as_str();
    let name_blank = shell
        .tasks_ui
        .tag_rename_input
        .read(cx)
        .value()
        .trim()
        .is_empty();

    let close_btn = arke_icon_btn("et-close-x", 32.0, false, p)
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.edit_tag_modal_open = false;
            this.tasks_ui.edit_tag_color_picker_open = false;
            this.tasks_ui.renaming_tag = None;
            c.notify();
        }))
        .child(svg_icon("icons/x.svg", 16.0, p.muted_fg))
        .into_any_element();

    let save_lbl = if is_edit {
        if is_vi {
            "Lưu thay đổi"
        } else {
            "Save Changes"
        }
    } else if is_vi {
        "Tạo"
    } else {
        "Create"
    };

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_standard_btn("et-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.edit_tag_modal_open = false;
                    this.tasks_ui.edit_tag_color_picker_open = false;
                    this.tasks_ui.renaming_tag = None;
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
            arke_primary_btn("et-save", p)
                .when(name_blank, |b| b.opacity(0.45))
                .on_click(cx.listener(|this, _, _, c| {
                    this.commit_edit_global_tag_modal(c);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(save_lbl),
                ),
        )
        .into_any_element();

    let dialog = tauri_dialog_card("edit-tag-modal-card", 425.0, p)
        .child(tauri_dialog_header(title, None, None, Some(close_btn), p))
        .child(render_edit_tag_modal_body(shell, cur_color, p, cx))
        .child(tauri_dialog_footer(None, footer_right, p));

    Some(
        tauri_dialog_backdrop("edit-tag-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.edit_tag_modal_open = false;
                    this.tasks_ui.edit_tag_color_picker_open = false;
                    this.tasks_ui.renaming_tag = None;
                    c.notify();
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}

fn render_move_projects_list(
    shell: &NotoShell,
    query: &str,
    selected_pid: Option<&str>,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let is_vi = shell.locale == LocaleMode::Vi;
    let mut projects = active_projects(&shell.snapshot);
    projects.sort_by_key(|a| a.name.to_lowercase());
    let filtered: Vec<_> = projects
        .into_iter()
        .filter(|pr| query.is_empty() || pr.name.to_lowercase().contains(query))
        .collect();

    let mut list = div()
        .id("bm-proj-scroll")
        .max_h(px(320.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(4.));

    if query.is_empty() {
        let no_proj_sel = selected_pid.is_none();
        list = list.child(
            div()
                .id("bm-item-none")
                .w_full()
                .h(px(40.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(if no_proj_sel {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .gap(px(12.))
                .cursor_pointer()
                .hover(move |s| if no_proj_sel { s } else { s.bg(p.wash()) })
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.bulk_move_selected_project_id = None;
                    c.notify();
                }))
                .child(svg_icon("icons/inbox.svg", 16.0, p.body_fg()))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(if no_proj_sel {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(p.heading_fg())
                        .child(if is_vi {
                            "Không có dự án"
                        } else {
                            "No Project"
                        }),
                ),
        );
    }

    if filtered.is_empty() && !query.is_empty() {
        return list
            .child(
                div()
                    .py(px(32.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(FS_SM))
                    .text_color(p.muted_fg)
                    .child(if is_vi {
                        "Không tìm thấy dự án nào."
                    } else {
                        "No projects found."
                    }),
            )
            .into_any_element();
    }

    for (idx, proj) in filtered.into_iter().enumerate() {
        let pid = proj.id.clone();
        let is_sel = selected_pid == Some(proj.id.as_str());
        let accent = hsla_from_hex(&project_color_hex(&proj));
        let ico = project_icon_path(proj.icon.as_deref());
        list = list.child(
            div()
                .id(SharedString::from(format!("bm-item-{idx}")))
                .w_full()
                .h(px(40.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(if is_sel {
                    p.wash_strong()
                } else {
                    gpui::transparent_black()
                })
                .flex()
                .items_center()
                .gap(px(12.))
                .cursor_pointer()
                .hover(move |s| if is_sel { s } else { s.bg(p.wash()) })
                .on_click(cx.listener(move |this, _, _, c| {
                    this.tasks_ui.bulk_move_selected_project_id = Some(pid.clone());
                    c.notify();
                }))
                .child(svg_icon(ico, 16.0, accent))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(FS_SM))
                        .font_weight(if is_sel {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(p.heading_fg())
                        .child(proj.name),
                ),
        );
    }
    list.into_any_element()
}

/// Exact Tauri `MoveTasksToProjectModal` (`425px` Dialog, task-count subtitle, search input,
/// selectable `40px` rows with `No Project` + iconized projects, recessed `Cancel / Move Here` footer).
pub(crate) fn render_move_tasks_to_project_modal_overlay(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> Option<AnyElement> {
    if !shell.tasks_ui.show_bulk_move_popover {
        return None;
    }
    let strings = desktop_strings_for(shell.locale);
    let is_vi = shell.locale == LocaleMode::Vi;
    let count = shell.tasks_ui.selected_task_ids.len();
    let query = shell.tasks_ui.bulk_move_search_query.trim().to_lowercase();
    let selected_pid = shell.tasks_ui.bulk_move_selected_project_id.as_deref();

    let close_btn = arke_icon_btn("bm-close-x", 32.0, false, p)
        .on_click(cx.listener(|this, _, _, c| {
            this.tasks_ui.show_bulk_move_popover = false;
            c.notify();
        }))
        .child(svg_icon("icons/x.svg", 16.0, p.muted_fg))
        .into_any_element();

    let subtitle = SharedString::from(if is_vi {
        format!("Chọn dự án để di chuyển {count} công việc.")
    } else {
        format!("Select a project to move {count} task(s) to.")
    });

    let list = render_move_projects_list(shell, &query, selected_pid, p, cx);

    let search_bar = div()
        .h(px(36.))
        .px(px(10.))
        .rounded(px(8.))
        .border_1()
        .border_color(p.border)
        .bg(p.paper_solid())
        .flex()
        .items_center()
        .gap(px(8.))
        .child(svg_icon("icons/search.svg", 16.0, p.muted_fg))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .child(Input::new(&shell.tasks_ui.bulk_move_search_input).appearance(false)),
        );

    let footer_right = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            arke_standard_btn("bm-cancel", false, p)
                .on_click(cx.listener(|this, _, _, c| {
                    this.tasks_ui.show_bulk_move_popover = false;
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
            arke_primary_btn("bm-confirm", p)
                .on_click(cx.listener(|this, _, _, c| {
                    let target = this.tasks_ui.bulk_move_selected_project_id.clone();
                    this.bulk_move_selected_to_project(target.as_deref(), c);
                }))
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.primary_fg)
                        .child(if is_vi {
                            "Chuyển vào đây"
                        } else {
                            "Move Here"
                        }),
                ),
        )
        .into_any_element();

    let dialog = tauri_dialog_card("bulk-move-modal-card", 425.0, p)
        .child(tauri_dialog_header(
            if is_vi {
                "Di chuyển vào dự án"
            } else {
                "Move to Project"
            },
            Some(subtitle),
            None,
            Some(close_btn),
            p,
        ))
        .child(
            div()
                .px(px(16.))
                .pb(px(16.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(search_bar)
                .child(list),
        )
        .child(tauri_dialog_footer(None, footer_right, p));

    Some(
        tauri_dialog_backdrop("bulk-move-backdrop", p)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, c| {
                    this.tasks_ui.show_bulk_move_popover = false;
                    c.notify();
                }),
            )
            .child(dialog)
            .into_any_element(),
    )
}
