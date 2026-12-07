use crate::shell::NotoShell;
use crate::shell::sidebar::svg_icon;
use crate::shell::tasks_state::QuickAddSchedule;
use crate::theme::{FS_XS, NotoPalette};
use chrono::{Datelike, Local};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::input::Input;
use notoplus_domain::i18n::DesktopStrings;
use notoplus_domain::models::Priority;

fn next_priority(p: Priority) -> Priority {
    match p {
        Priority::None => Priority::Low,
        Priority::Low => Priority::Medium,
        Priority::Medium => Priority::High,
        Priority::High => Priority::Urgent,
        Priority::Urgent => Priority::None,
    }
}

pub(crate) fn render_quick_add_bar(
    shell: &NotoShell,
    project_override: Option<String>,
    strings: &DesktopStrings,
    p: NotoPalette,
    cx: &mut Context<NotoShell>,
) -> AnyElement {
    let today = Local::now().date_naive();
    let sched_label = match shell.tasks_ui.quick_add_schedule {
        QuickAddSchedule::SelectedDay if shell.tasks_ui.selected_date != today => format!(
            "{:02}/{:02}",
            shell.tasks_ui.selected_date.day(),
            shell.tasks_ui.selected_date.month()
        ),
        QuickAddSchedule::SelectedDay | QuickAddSchedule::Today => {
            strings.task_today_btn.to_string()
        }
        QuickAddSchedule::Tomorrow => strings.task_tomorrow_btn.to_string(),
        QuickAddSchedule::Unplanned => strings.task_nav_unplanned.to_string(),
    };
    let prio_label = match shell.tasks_ui.quick_add_priority {
        Priority::None => "P0",
        Priority::Low => "P1",
        Priority::Medium => "P2",
        Priority::High => "P3",
        Priority::Urgent => "P4",
    };

    div()
        .w_full()
        .p(px(10.))
        .rounded(px(10.))
        .bg(p.card)
        .border_1()
        .border_color(p.border)
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div().flex_1().min_w(px(0.)).child(
                Input::new(&shell.tasks_ui.quick_add_input)
                    .prefix(svg_icon("icons/plus.svg", 14.0, p.muted_fg))
                    .cleanable(true),
            ),
        )
        .child(
            div()
                .id("btn-quick-add-sched")
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.quick_add_schedule = match this.tasks_ui.quick_add_schedule {
                        QuickAddSchedule::SelectedDay | QuickAddSchedule::Today => {
                            QuickAddSchedule::Tomorrow
                        }
                        QuickAddSchedule::Tomorrow => QuickAddSchedule::Unplanned,
                        QuickAddSchedule::Unplanned => QuickAddSchedule::Today,
                    };
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/calendar.svg", 13.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(sched_label),
                ),
        )
        .child(
            div()
                .id("btn-quick-add-prio")
                .h(px(30.))
                .px(px(8.))
                .rounded(px(6.))
                .bg(p.muted)
                .border_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, inner_cx| {
                    this.tasks_ui.quick_add_priority =
                        next_priority(this.tasks_ui.quick_add_priority);
                    inner_cx.notify();
                }))
                .child(svg_icon("icons/flag.svg", 12.0, p.muted_fg))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .text_color(p.foreground)
                        .child(prio_label),
                ),
        )
        .child(
            div()
                .id("btn-quick-add-submit")
                .h(px(30.))
                .px(px(12.))
                .rounded(px(6.))
                .bg(p.primary)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, inner_cx| {
                    this.submit_quick_add_task(project_override.clone(), window, inner_cx);
                }))
                .child(
                    div()
                        .text_size(px(FS_XS))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(p.primary_fg)
                        .child(strings.task_quick_add_btn),
                ),
        )
        .into_any_element()
}
