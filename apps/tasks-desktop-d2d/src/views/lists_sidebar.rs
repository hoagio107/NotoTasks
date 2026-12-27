//! Column 2 for `NavSection::Tasks`: Collapsible Lists Sidebar with Embedded Solar+Lunar
//! Mini Calendar, Smart Lists, Tags, Archive & Pinned Widget Footer (1:1 GPUI `views/tasks.rs`).

use crate::actions::Action;
use crate::state::{AppState, TaskSubTab};
use crate::views::sidebar_calendar::{render_sidebar_mini_calendar, sidebar_calendar_height};
use chrono::{Days, Local};
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_domain::filters::{is_task_overdue, task_appears_on_date};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::tasks_analytics::{TagSortOrder, collect_tag_summaries};
use notoplus_domain::tasks_ops::trashed_root_tasks;

struct SmartCounts {
    today: usize,
    tomorrow: usize,
    next7: usize,
    inbox: usize,
    all_open: usize,
    overdue: usize,
    completed: usize,
    wont_do: usize,
    trash: usize,
}

fn compute_counts(state: &AppState) -> SmartCounts {
    let today = Local::now().date_naive();
    let tomorrow = today + Days::new(1);
    let now_ms = Local::now().timestamp_millis();
    let mut c = SmartCounts {
        today: 0,
        tomorrow: 0,
        next7: 0,
        inbox: 0,
        all_open: 0,
        overdue: 0,
        completed: 0,
        wont_do: 0,
        trash: trashed_root_tasks(&state.snapshot).len(),
    };
    for t in &state.snapshot.tasks {
        if t.parent_id.is_some() || t.is_trashed() {
            continue;
        }
        if t.is_cancelled() {
            c.wont_do += 1;
            continue;
        }
        if t.completed {
            c.completed += 1;
            continue;
        }
        c.all_open += 1;
        if is_task_overdue(t, today, now_ms) {
            c.overdue += 1;
        }
        if t.due_date.is_none() && t.scheduled_date.is_none() {
            c.inbox += 1;
        }
        if task_appears_on_date(t, today) {
            c.today += 1;
        }
        if task_appears_on_date(t, tomorrow) {
            c.tomorrow += 1;
        }
        if (0..7_u64).any(|d| task_appears_on_date(t, today + Days::new(d))) {
            c.next7 += 1;
        }
    }
    c
}

#[expect(
    clippy::too_many_arguments,
    reason = "List nav row draws icon, tint, label, badge count, danger style, active state, and action"
)]
fn render_list_row(
    ui: &mut Ui<'_, Action>,
    id: u64,
    rect: Rect,
    glyph: &str,
    icon_tint: Option<Color>,
    label: &str,
    count: usize,
    danger_count: bool,
    active: bool,
    action: Action,
) {
    let p = ui.palette;
    if active {
        ui.out.draw.fill_rect(rect, 7.0, p.lists_active_bg);
    } else if ui.is_hovered(id) {
        ui.out.draw.fill_rect(rect, 7.0, p.glow);
    }
    let mut row = rect.inset(10.0, 0.0);
    let ico_col = icon_tint.unwrap_or(if danger_count && count > 0 {
        p.danger
    } else if active {
        p.accent
    } else {
        p.muted
    });
    let ico_r = row.cut_left(20.0);
    ui.out.draw.icon(ico_r, glyph, 14.5, ico_col);
    let _ = row.cut_left(8.0);
    if count > 0 {
        let cnt_r = row.cut_right(30.0);
        ui.out.draw.text(
            cnt_r,
            count.to_string(),
            TextStyle::new(
                11.5,
                if danger_count {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if danger_count { p.danger } else { p.muted },
            )
            .align(TextAlign::Right)
            .tabular(),
        );
    }
    ui.out.draw.text(
        row,
        label,
        TextStyle::new(
            13.0,
            if active {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            if active { p.text } else { p.dim },
        ),
    );
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}

pub(crate) fn render_fern_lists_sidebar(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    rect: Rect,
    viewport_w: f32,
) {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let counts = compute_counts(state);
    let is_tablet = viewport_w <= 1024.0;
    let is_open = !state.settings_open;

    ui.out.draw.fill_rect(rect, 0.0, p.lists_bg);
    ui.out.draw.line(
        Point::new(rect.right(), rect.y),
        Point::new(rect.right(), rect.bottom()),
        1.0,
        p.hairline,
    );

    let mut area = rect;
    let top_drag = area.cut_top(10.0);
    ui.add_caption(top_drag);

    // Pinned bottom "Open Widget" footer
    render_lists_footer(ui, area.cut_bottom(42.0), strings.action_open_widget);

    // Compute scrollable content height
    let tags = collect_tag_summaries(&state.snapshot, "", TagSortOrder::NameAsc);
    let visible_tags = if state.lists_tags_collapsed {
        0
    } else {
        tags.len().min(16)
    };
    let top_block_h = if is_tablet {
        3.0 * 37.0 + 4.0
    } else {
        sidebar_calendar_height(state) + 12.0
    };
    let visible_tags_f = f32::from(u16::try_from(visible_tags).unwrap_or(0));
    let content_h =
        top_block_h + 3.0 * 37.0 + 16.0 + 30.0 + visible_tags_f * 35.0 + 16.0 + 3.0 * 37.0 + 24.0;

    let scroll_vp = area.inset(8.0, 0.0);
    let scroll_y = ui.register_scroll(widget_id("fern-lists-scroll"), scroll_vp, content_h);
    ui.push_clip(scroll_vp, 0.0);
    let y = render_lists_top_and_core(
        ui,
        state,
        &counts,
        is_tablet,
        is_open,
        scroll_vp,
        scroll_vp.y - scroll_y,
    );
    let _ = render_lists_tags_and_archive(ui, state, &counts, &tags, is_open, scroll_vp, y);
    ui.pop_clip();
}

fn render_lists_footer(ui: &mut Ui<'_, Action>, footer: Rect, label: &str) {
    let p = ui.palette;
    ui.out.draw.line(
        Point::new(footer.x, footer.y),
        Point::new(footer.right(), footer.y),
        1.0,
        p.hairline,
    );
    let w_btn = footer.inset(8.0, 6.0);
    let w_id = widget_id("lists-open-widget");
    if ui.is_hovered(w_id) {
        ui.out.draw.fill_rect(w_btn, 6.0, p.glow);
    }
    let mut w_row = w_btn.inset(10.0, 0.0);
    let w_ico = w_row.cut_left(18.0);
    ui.out.draw.icon(w_ico, icons::EXTERNAL_LINK, 13.0, p.muted);
    let _ = w_row.cut_left(6.0);
    ui.out.draw.text(
        w_row,
        label,
        TextStyle::new(12.0, FontWeight::Regular, p.muted),
    );
    ui.click_spot(w_id, w_btn, Action::OpenWidgetApp, CursorKind::Hand, None);
}

fn render_lists_top_and_core(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    counts: &SmartCounts,
    is_tablet: bool,
    is_open: bool,
    scroll_vp: Rect,
    mut y: f32,
) -> f32 {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let w = scroll_vp.w;

    if is_tablet {
        let rows = [
            (
                "sl-today",
                icons::SUN,
                strings.smart_today,
                counts.today,
                TaskSubTab::Today,
            ),
            (
                "sl-tmrw",
                icons::SUNRISE,
                strings.smart_tomorrow,
                counts.tomorrow,
                TaskSubTab::Tomorrow,
            ),
            (
                "sl-next7",
                icons::CALENDAR_DAY,
                strings.smart_next_7_days,
                counts.next7,
                TaskSubTab::Next7Days,
            ),
        ];
        for (k, gl, lbl, cnt, tab) in rows {
            render_list_row(
                ui,
                widget_id(k),
                Rect::new(scroll_vp.x, y, w, 36.0),
                gl,
                None,
                lbl,
                cnt,
                false,
                is_open && state.task_tab == tab,
                Action::SelectTaskTab(tab),
            );
            y += 37.0;
        }
    } else {
        let cal_h = sidebar_calendar_height(state);
        render_sidebar_mini_calendar(ui, state, Rect::new(scroll_vp.x, y, w, cal_h));
        y += cal_h + 6.0;
        ui.out.draw.line(
            Point::new(scroll_vp.x + 4.0, y),
            Point::new(scroll_vp.right() - 4.0, y),
            1.0,
            p.hairline,
        );
        y += 8.0;
    }

    let core_rows = [
        (
            "sl-inbox",
            icons::INBOX,
            strings.smart_inbox,
            counts.inbox,
            false,
            TaskSubTab::Inbox,
        ),
        (
            "sl-all",
            icons::LIST,
            strings.smart_all,
            counts.all_open,
            false,
            TaskSubTab::All,
        ),
        (
            "sl-overdue",
            icons::WARNING,
            strings.task_nav_overdue,
            counts.overdue,
            true,
            TaskSubTab::Overdue,
        ),
    ];
    for (k, gl, lbl, cnt, danger, tab) in core_rows {
        render_list_row(
            ui,
            widget_id(k),
            Rect::new(scroll_vp.x, y, w, 36.0),
            gl,
            None,
            lbl,
            cnt,
            danger,
            is_open && state.task_tab == tab,
            Action::SelectTaskTab(tab),
        );
        y += 37.0;
    }

    y += 5.0;
    ui.out.draw.line(
        Point::new(scroll_vp.x + 4.0, y),
        Point::new(scroll_vp.right() - 4.0, y),
        1.0,
        p.hairline,
    );
    y + 8.0
}

fn render_lists_tags_and_archive(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    counts: &SmartCounts,
    tags: &[notoplus_domain::tasks_analytics::TagSummaryRow],
    is_open: bool,
    scroll_vp: Rect,
    mut y: f32,
) -> f32 {
    let p = ui.palette;
    let strings = desktop_strings_for(state.prefs.locale);
    let w = scroll_vp.w;

    let mut thdr = Rect::new(scroll_vp.x, y, w, 28.0);
    let add_tag_r = thdr.cut_right(24.0).center(22.0, 22.0);
    let add_tag_id = widget_id("lists-manage-tags");
    if ui.is_hovered(add_tag_id) {
        ui.out.draw.fill_rect(add_tag_r, 5.0, p.glow);
    }
    ui.out.draw.icon(add_tag_r, icons::ADD, 11.5, p.muted);
    ui.click_spot(
        add_tag_id,
        add_tag_r,
        Action::SelectTagFilter(None),
        CursorKind::Hand,
        Some(strings.task_nav_tags.to_string()),
    );

    let tog_id = widget_id("lists-toggle-tags");
    let mut trow = thdr.inset(6.0, 0.0);
    let chev_r = trow.cut_left(16.0);
    ui.out.draw.icon(
        chev_r,
        if state.lists_tags_collapsed {
            icons::CHEVRON_RIGHT
        } else {
            icons::CHEVRON_DOWN
        },
        10.0,
        p.muted,
    );
    ui.out.draw.text(
        trow,
        strings.sidebar_tags,
        TextStyle::new(12.0, FontWeight::SemiBold, p.muted),
    );
    ui.click_spot(
        tog_id,
        thdr,
        Action::ToggleListsTagsCollapsed,
        CursorKind::Hand,
        None,
    );
    y += 30.0;

    if !state.lists_tags_collapsed {
        for (idx, tag) in tags.iter().take(16).enumerate() {
            let sel = is_open
                && state.task_tab == TaskSubTab::TagFilter
                && state
                    .selected_tag_filter
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case(&tag.name));
            let col = Color::from_hex(&tag.color).map(|c| p.badge_tint(c));
            render_list_row(
                ui,
                widget_id(("lists-tag", idx)),
                Rect::new(scroll_vp.x, y, w, 34.0),
                icons::TAG,
                col,
                &tag.name,
                tag.task_count,
                false,
                sel,
                Action::SelectTagFilter(Some(tag.name.clone())),
            );
            y += 35.0;
        }
    }

    y += 5.0;
    ui.out.draw.line(
        Point::new(scroll_vp.x + 4.0, y),
        Point::new(scroll_vp.right() - 4.0, y),
        1.0,
        p.hairline,
    );
    y += 8.0;

    let archive_rows = [
        (
            "sl-done",
            icons::CHECK_ALL,
            strings.smart_completed,
            counts.completed,
            TaskSubTab::Completed,
        ),
        (
            "sl-wont",
            icons::CANCEL_CIRCLE,
            strings.smart_wont_do,
            counts.wont_do,
            TaskSubTab::WontDo,
        ),
        (
            "sl-trash",
            icons::DELETE,
            strings.smart_trash,
            counts.trash,
            TaskSubTab::Trash,
        ),
    ];
    for (k, gl, lbl, cnt, tab) in archive_rows {
        render_list_row(
            ui,
            widget_id(k),
            Rect::new(scroll_vp.x, y, w, 36.0),
            gl,
            None,
            lbl,
            cnt,
            false,
            is_open && state.task_tab == tab,
            Action::SelectTaskTab(tab),
        );
        y += 37.0;
    }
    y
}
