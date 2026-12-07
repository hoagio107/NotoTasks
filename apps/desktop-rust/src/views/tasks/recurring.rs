use crate::shell::NotoShell;
use crate::shell::sidebar::{heading_text, pill_chip, svg_icon};
use crate::theme::{FS_SM, FS_XS, NotoPalette};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use notoplus_domain::i18n::{WidgetStrings, desktop_strings_for, strings_for};
use notoplus_domain::models::{RepeatUnit, TaskRecord};
use notoplus_domain::tasks_analytics::partition_recurring_tasks;

fn repeat_badge_text(task: &TaskRecord, wstrings: &WidgetStrings) -> String {
    let Some(cfg) = &task.repeat_config else {
        return String::new();
    };
    let unit = match cfg.repeat_unit {
        RepeatUnit::Day => wstrings.repeat_day,
        RepeatUnit::Week => wstrings.repeat_week,
        RepeatUnit::Month => wstrings.repeat_month,
        RepeatUnit::Year => wstrings.repeat_year,
    };
    let cal = if cfg.calendar_type.as_deref() == Some("lunar") {
        wstrings.calendar_lunar
    } else {
        wstrings.calendar_solar
    };
    format!("{} {unit} • {cal}", cfg.repeat_interval)
}

fn render_recurring_list(
    prefix: &'static str,
    items: &[TaskRecord],
    selected_id: Option<&str>,
    empty_label: &'static str,
    wstrings: &WidgetStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let mut col = div().flex().flex_col().gap(px(6.));
    if items.is_empty() {
        return col
            .child(
                div()
                    .p(px(14.))
                    .rounded(px(8.))
                    .bg(p.card)
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(FS_XS))
                    .text_color(p.muted_fg)
                    .child(empty_label),
            )
            .into_any_element();
    }
    for (idx, t) in items.iter().enumerate() {
        let tid = t.id.clone();
        let is_sel = selected_id == Some(t.id.as_str());
        col = col.child(
            div()
                .id(SharedString::from(format!("{prefix}-{idx}")))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(8.))
                .bg(if is_sel { p.selected } else { p.card })
                .border_1()
                .border_color(if is_sel { p.ring } else { p.border })
                .flex()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .on_click(cx.listener(move |this, _, _, inner_cx| {
                    this.select_task(Some(tid.clone()), inner_cx);
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(svg_icon("icons/repeat.svg", 14.0, p.muted_fg))
                        .child(
                            div()
                                .text_size(px(FS_SM))
                                .text_color(p.foreground)
                                .child(t.title.clone()),
                        ),
                )
                .child(pill_chip(repeat_badge_text(t, wstrings), p)),
        );
    }
    col.into_any_element()
}

pub(crate) fn render_recurring_view(
    shell: &NotoShell,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let strings = desktop_strings_for(shell.locale);
    let wstrings = strings_for(shell.locale);
    let overview = partition_recurring_tasks(&shell.snapshot);
    let sel = shell.tasks_ui.selected_task_id.as_deref();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(svg_icon("icons/repeat.svg", 18.0, p.foreground))
                .child(heading_text(strings.task_nav_recurring, p)),
        )
        .child(
            div()
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(format!(
                    "{} ({})",
                    strings.recurring_active_heading,
                    overview.active.len()
                )),
        )
        .child(render_recurring_list(
            "rec-act",
            &overview.active,
            sel,
            strings.empty_tasks_preview,
            wstrings,
            p,
            cx,
        ))
        .child(
            div()
                .pt(px(6.))
                .text_size(px(FS_XS))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(p.muted_fg)
                .child(format!(
                    "{} ({})",
                    strings.recurring_ended_heading,
                    overview.ended.len()
                )),
        )
        .child(render_recurring_list(
            "rec-end",
            &overview.ended,
            sel,
            strings.empty_tasks_preview,
            wstrings,
            p,
            cx,
        ))
        .into_any_element()
}
