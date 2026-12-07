use crate::shell::NotoShell;
use crate::shell::sidebar::{pill_chip, svg_icon};
use crate::theme::{FS_LG, FS_SM, FS_XS, NotoPalette};
use chrono::{Local, TimeZone};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::ProjectRecord;
use notoplus_sync::{
    GoogleTaskListMapping, GoogleTaskTargetType, GoogleTasksSyncConfig, SyncReport,
};

pub(crate) fn format_epoch_ms(ms: Option<i64>, fallback: &str) -> String {
    ms.and_then(|v| Local.timestamp_millis_opt(v).single())
        .map_or_else(
            || fallback.to_string(),
            |dt| dt.format("%Y-%m-%d %H:%M").to_string(),
        )
}

fn resolve_target_label(
    mapping: &GoogleTaskListMapping,
    projects: &[ProjectRecord],
    strings: &DesktopStrings,
) -> String {
    if mapping.target_type == GoogleTaskTargetType::Inbox {
        return strings.sync_target_inbox.to_string();
    }
    let Some(pid) = mapping.project_id.as_deref() else {
        return strings.sync_target_inbox.to_string();
    };
    projects
        .iter()
        .find(|proj| proj.id == pid)
        .map_or_else(|| pid.to_string(), |proj| proj.name.clone())
}

fn render_sync_report_cell(label: &'static str, value: usize, p: NotoPalette) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(96.))
        .p(px(8.))
        .rounded(px(8.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(FS_XS))
                .text_color(p.muted_fg)
                .child(label),
        )
        .child(
            div()
                .text_size(px(FS_LG))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.foreground)
                .child(value.to_string()),
        )
        .into_any_element()
}

fn render_sync_report_card(
    report: &SyncReport,
    strings: &DesktopStrings,
    p: NotoPalette,
) -> AnyElement {
    let time_str = format_epoch_ms(Some(report.synced_at_ms), strings.sync_never_synced);
    let mut card = div()
        .w_full()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/check.svg", 15.0, p.foreground))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.foreground)
                                .child(strings.sync_report_heading),
                        ),
                )
                .child(pill_chip(time_str, p)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(render_sync_report_cell(
                    strings.sync_report_drive_pulled,
                    report.pulled_tasks,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_drive_pushed,
                    report.pushed_tasks,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_deduped,
                    report.deduplicated_count,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_gtasks_pulled,
                    report.google_tasks_pulled,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_gtasks_pushed,
                    report.google_tasks_pushed,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_gtasks_deleted,
                    report.google_tasks_deleted,
                    p,
                ))
                .child(render_sync_report_cell(
                    strings.sync_report_vault_notes,
                    report.vault_files_synced,
                    p,
                )),
        );

    if !report.warnings.is_empty() {
        let mut warn_box = div()
            .w_full()
            .p(px(10.))
            .rounded(px(8.))
            .bg(p.card)
            .border_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(svg_icon("icons/alert-circle.svg", 14.0, p.muted_fg))
                    .child(
                        div()
                            .text_size(px(FS_XS))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(p.foreground)
                            .child(strings.sync_warnings_heading),
                    ),
            );
        for warning in &report.warnings {
            warn_box = warn_box.child(
                div()
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(warning.clone()),
            );
        }
        card = card.child(warn_box);
    }

    card.into_any_element()
}

fn render_mapping_row(
    idx: usize,
    mapping: &GoogleTaskListMapping,
    projects: &[ProjectRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let list_id_toggle = mapping.google_task_list_id.clone();
    let list_id_cycle = mapping.google_task_list_id.clone();
    let target_label = resolve_target_label(mapping, projects, strings);
    let check_icon = if mapping.is_enabled {
        "icons/check.svg"
    } else {
        "icons/minus.svg"
    };

    div()
        .w_full()
        .p(px(10.))
        .rounded(px(8.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.))
        .child(
            div()
                .id(SharedString::from(format!("gt-map-toggle-{idx}")))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.toggle_task_list_mapping_enabled(&list_id_toggle, inner_cx);
                }))
                .child(
                    div()
                        .size(px(20.))
                        .rounded(px(5.))
                        .bg(if mapping.is_enabled {
                            p.primary
                        } else {
                            p.muted
                        })
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(
                            check_icon,
                            12.0,
                            if mapping.is_enabled {
                                p.primary_fg
                            } else {
                                p.muted_fg
                            },
                        )),
                )
                .child(
                    div()
                        .text_size(px(FS_SM))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(p.foreground)
                        .child(mapping.google_task_list_title.clone()),
                ),
        )
        .child(
            div()
                .id(SharedString::from(format!("gt-map-target-{idx}")))
                .h(px(26.))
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
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.cycle_task_list_target(&list_id_cycle, inner_cx);
                }))
                .child(svg_icon(
                    if mapping.target_type == GoogleTaskTargetType::Inbox {
                        "icons/inbox.svg"
                    } else {
                        "icons/folder.svg"
                    },
                    13.0,
                    p.muted_fg,
                ))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(target_label),
                ),
        )
        .into_any_element()
}

pub(crate) fn render_sync_settings_section(
    gtasks_config: &GoogleTasksSyncConfig,
    last_report: Option<&SyncReport>,
    last_synced_at: Option<i64>,
    pending_dirty: u64,
    projects: &[ProjectRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut section = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(render_gtasks_panel(
            gtasks_config,
            last_synced_at,
            pending_dirty,
            projects,
            strings,
            p,
            cx,
        ));

    if let Some(report) = last_report {
        section = section.child(render_sync_report_card(report, strings, p));
    }

    section.into_any_element()
}

fn render_gtasks_panel(
    gtasks_config: &GoogleTasksSyncConfig,
    last_synced_at: Option<i64>,
    pending_dirty: u64,
    projects: &[ProjectRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let toggle_label = if gtasks_config.is_enabled {
        strings.sync_gtasks_toggle_on
    } else {
        strings.sync_gtasks_toggle_off
    };
    let last_sync_str = format_epoch_ms(last_synced_at, strings.sync_never_synced);

    div()
        .w_full()
        .p(px(14.))
        .rounded(px(10.))
        .bg(p.muted)
        .border_1()
        .border_color(p.border)
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/cloud.svg", 16.0, p.foreground))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.foreground)
                                .child(strings.sync_section_heading),
                        ),
                )
                .child(pill_chip(strings.sync_shortcut_hint, p)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(pill_chip(
                    format!("{}: {last_sync_str}", strings.sync_last_synced_label),
                    p,
                ))
                .child(pill_chip(
                    format!("{}: {pending_dirty}", strings.sync_dirty_changes_label),
                    p,
                )),
        )
        .child(render_gtasks_toolbar(
            gtasks_config.is_enabled,
            toggle_label,
            strings,
            p,
            cx,
        ))
        .child(render_mapping_list_container(
            gtasks_config,
            projects,
            strings,
            p,
            cx,
        ))
        .into_any_element()
}

fn render_gtasks_toolbar(
    is_enabled: bool,
    toggle_label: &str,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(
            div()
                .id("btn-gtasks-master-toggle")
                .h(px(30.))
                .px(px(10.))
                .rounded(px(8.))
                .bg(if is_enabled { p.primary } else { p.card })
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.toggle_google_tasks_enabled(inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(if is_enabled {
                            p.primary_fg
                        } else {
                            p.foreground
                        })
                        .child(format!("{}: {toggle_label}", strings.sync_gtasks_toggle)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .id("btn-gtasks-refresh-lists")
                        .h(px(30.))
                        .px(px(10.))
                        .rounded(px(8.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.fetch_google_task_lists(inner_cx);
                        }))
                        .child(svg_icon("icons/refresh.svg", 13.0, p.foreground))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.sync_refresh_lists),
                        ),
                )
                .child(
                    div()
                        .id("btn-gtasks-force-full-sync")
                        .h(px(30.))
                        .px(px(10.))
                        .rounded(px(8.))
                        .bg(p.card)
                        .border_1()
                        .border_color(p.border)
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.hover))
                        .on_click(cx.listener(|this, _, _, inner_cx| {
                            this.trigger_force_full_google_tasks_sync(inner_cx);
                        }))
                        .child(svg_icon("icons/cloud.svg", 13.0, p.foreground))
                        .child(
                            div()
                                .text_size(px(FS_XS))
                                .text_color(p.foreground)
                                .child(strings.sync_force_full_gtasks),
                        ),
                ),
        )
        .into_any_element()
}

fn render_mapping_list_container(
    gtasks_config: &GoogleTasksSyncConfig,
    projects: &[ProjectRecord],
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    if gtasks_config.mappings.is_empty() {
        return div()
            .text_size(px(FS_XS))
            .text_color(p.muted_fg)
            .child(strings.sync_empty_lists)
            .into_any_element();
    }
    let mut col = div().flex().flex_col().gap(px(6.));
    for (idx, m) in gtasks_config.mappings.iter().enumerate() {
        col = col.child(render_mapping_row(idx, m, projects, strings, p, cx));
    }
    col.into_any_element()
}
