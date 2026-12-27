//! Cascading 3-Level `⋮` `TaskToolbar` Popover (`toolbar.rs` 1:1):
//! Level 1: Multi-Select, View Options >, Sort By >, Filter By >, Clear Filters
//! Level 2: View Options toggles, 7 Sort Options, Filter By categories
//! Level 3: Priority / Tags / Project multi-select pickers

use crate::actions::Action;
use crate::modal_state::{ToolbarFilterLevel3, ToolbarLevel2};
use crate::state::{AppState, NavSection, TaskSubTab};
use crate::views::count_f32;
use crate::views::tasks_list::{FERN_HEADER_HEIGHT, priority_ring_color, resolve_tag_color};
use crate::views::titlebar::TITLEBAR_HEIGHT;
use notoplus_d2d::color::Color;
use notoplus_d2d::draw::{FontWeight, TextStyle};
use notoplus_d2d::geom::{Point, Rect};
use notoplus_d2d::icons;
use notoplus_d2d::ui::{CursorKind, Ui, widget_id};
use notoplus_d2d::widgets::draw_popover_surface;
use notoplus_domain::filters::active_projects;
use notoplus_domain::models::{LocaleMode, Priority, TaskSortOption};
use notoplus_domain::tasks_analytics::{TagSortOrder, collect_tag_summaries};

pub(crate) fn render_cascading_toolbar_popover(ui: &mut Ui<'_, Action>, state: &AppState) {
    if !state.show_toolbar_popover {
        return;
    }
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let has_filters = state.has_active_task_filters();
    ui.set_layer(2);

    ui.click_spot(
        widget_id("tb-pop-scrim"),
        ui.viewport,
        Action::ToggleToolbarPopover,
        CursorKind::Arrow,
        None,
    );

    let detail_w = if state.detail_panel_allowed() && state.detail_draft.is_some() {
        384.0
    } else {
        0.0
    };
    let root_h = if has_filters { 184.0 } else { 146.0 };
    let root = Rect::new(
        ui.viewport.right() - detail_w - 224.0 - 16.0,
        TITLEBAR_HEIGHT + FERN_HEADER_HEIGHT,
        224.0,
        root_h,
    )
    .clamp_to(ui.viewport, 10.0);
    draw_popover_surface(ui, root);

    let mut list = root.inset(8.0, 8.0);
    menu_item(
        ui,
        widget_id("tb-l1-sel"),
        list.cut_top(30.0),
        Some(icons::CHECK_ALL),
        if is_vi {
            "Chọn nhiều việc"
        } else {
            "Multi-Select"
        },
        state.is_selecting_mode,
        false,
        Action::ToggleSelectMode,
    );
    let _ = list.cut_top(4.0);
    ui.out.draw.line(
        Point::new(list.x + 6.0, list.y),
        Point::new(list.right() - 6.0, list.y),
        1.0,
        p.hairline,
    );
    let _ = list.cut_top(4.0);

    let l2 = state.toolbar_level2;
    let toggle_l2 = |target: ToolbarLevel2| {
        Action::SetToolbarLevel2(if l2 == Some(target) {
            None
        } else {
            Some(target)
        })
    };
    menu_item(
        ui,
        widget_id("tb-l1-view"),
        list.cut_top(30.0),
        Some(icons::SLIDERS),
        if is_vi {
            "Hiển thị"
        } else {
            "View Options"
        },
        l2 == Some(ToolbarLevel2::ViewOptions),
        true,
        toggle_l2(ToolbarLevel2::ViewOptions),
    );
    let _ = list.cut_top(2.0);
    menu_item(
        ui,
        widget_id("tb-l1-sort"),
        list.cut_top(30.0),
        Some(icons::SORT),
        if is_vi { "Sắp xếp" } else { "Sort By" },
        l2 == Some(ToolbarLevel2::SortBy),
        true,
        toggle_l2(ToolbarLevel2::SortBy),
    );
    let _ = list.cut_top(2.0);
    menu_item(
        ui,
        widget_id("tb-l1-filter"),
        list.cut_top(30.0),
        Some(icons::FILTER),
        if is_vi { "Bộ lọc" } else { "Filter By" },
        l2 == Some(ToolbarLevel2::FilterBy) || has_filters,
        true,
        toggle_l2(ToolbarLevel2::FilterBy),
    );
    if has_filters {
        let _ = list.cut_top(4.0);
        menu_item(
            ui,
            widget_id("tb-l1-clear-f"),
            list.cut_top(30.0),
            Some(icons::CLOSE),
            if is_vi {
                "Xoá bộ lọc"
            } else {
                "Clear Filters"
            },
            false,
            false,
            Action::ClearAllTaskFilters,
        );
    }

    if let Some(sub) = l2 {
        render_toolbar_level2(ui, state, root, sub);
    }
    ui.set_layer(0);
}

fn render_toolbar_level2(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    root: Rect,
    sub: ToolbarLevel2,
) {
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let is_overdue_tab =
        state.active_section == NavSection::Tasks && state.task_tab == TaskSubTab::Overdue;
    let is_timeline_tab = state.active_section == NavSection::Tasks
        && matches!(
            state.task_tab,
            TaskSubTab::Today | TaskSubTab::Tomorrow | TaskSubTab::Next7Days | TaskSubTab::All
        );
    match sub {
        ToolbarLevel2::ViewOptions => {
            render_toolbar_view_options(ui, state, root, is_vi, is_overdue_tab, is_timeline_tab);
        }
        ToolbarLevel2::SortBy => {
            render_toolbar_sort_options(ui, state, root, is_vi, is_timeline_tab);
        }
        ToolbarLevel2::FilterBy => render_toolbar_filter_options(ui, state, root, is_vi),
    }
}

fn render_toolbar_view_options(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    root: Rect,
    is_vi: bool,
    is_overdue_tab: bool,
    is_timeline_tab: bool,
) {
    let vp = &state.prefs.task_view_prefs;
    let mut rows: Vec<(&str, &str, bool, Action)> = Vec::new();
    if !is_overdue_tab {
        rows.push((
            "vo-done",
            if is_vi {
                "Hiện việc đã xong"
            } else {
                "Show Completed"
            },
            vp.show_completed,
            Action::ToggleShowCompleted,
        ));
    }
    rows.extend([
        (
            "vo-sub",
            if is_vi {
                "Hiện việc con"
            } else {
                "Show Subtasks"
            },
            vp.show_subtasks,
            Action::ToggleShowSubtasks,
        ),
        (
            "vo-tags",
            if is_vi { "Hiện thẻ" } else { "Show Tags" },
            vp.show_tags,
            Action::ToggleShowTags,
        ),
        (
            "vo-desc",
            if is_vi {
                "Hiện mô tả"
            } else {
                "Show Descriptions"
            },
            vp.show_descriptions,
            Action::ToggleShowDescriptions,
        ),
        (
            "vo-proj",
            if is_vi {
                "Hiện dự án"
            } else {
                "Show Projects"
            },
            vp.show_projects,
            Action::ToggleShowProjects,
        ),
        (
            "vo-lunar",
            if is_vi {
                "Hiện ngày Âm lịch"
            } else {
                "Show Lunar Dates"
            },
            vp.show_lunar_calendar,
            Action::ToggleLunarMode,
        ),
    ]);
    if is_timeline_tab {
        rows.push((
            "vo-tb",
            if is_vi {
                "Nhóm theo khung giờ"
            } else {
                "Group by Time Block"
            },
            vp.group_by_time_block,
            Action::ToggleGroupByTimeBlock,
        ));
    }
    let h = count_f32(rows.len()) * 32.0 + 16.0;
    let pop = Rect::new(root.x - 216.0 - 6.0, root.y, 216.0, h).clamp_to(ui.viewport, 10.0);
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    for (k, lbl, on, act) in rows {
        menu_item(
            ui,
            widget_id(k),
            list.cut_top(30.0),
            None,
            lbl,
            on,
            false,
            act,
        );
        let _ = list.cut_top(2.0);
    }
}

fn render_toolbar_sort_options(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    root: Rect,
    is_vi: bool,
    is_timeline_tab: bool,
) {
    let vp = &state.prefs.task_view_prefs;
    let mut sorts: Vec<(&str, TaskSortOption)> = vec![(
        if is_vi { "Mặc định" } else { "Default" },
        TaskSortOption::Default,
    )];
    if is_timeline_tab {
        sorts.push((
            if is_vi {
                "Giờ tăng dần"
            } else {
                "Time Asc"
            },
            TaskSortOption::TimeAsc,
        ));
        sorts.push((
            if is_vi {
                "Giờ giảm dần"
            } else {
                "Time Desc"
            },
            TaskSortOption::TimeDesc,
        ));
    }
    sorts.extend([
        (
            if is_vi { "Tên A–Z" } else { "Name A–Z" },
            TaskSortOption::NameAsc,
        ),
        (
            if is_vi { "Tên Z–A" } else { "Name Z–A" },
            TaskSortOption::NameDesc,
        ),
        (
            if is_vi {
                "Ưu tiên cao → thấp"
            } else {
                "Priority High → Low"
            },
            TaskSortOption::PriorityDesc,
        ),
        (
            if is_vi {
                "Ưu tiên thấp → cao"
            } else {
                "Priority Low → High"
            },
            TaskSortOption::PriorityAsc,
        ),
    ]);
    let h = count_f32(sorts.len()) * 32.0 + 16.0;
    let pop = Rect::new(root.x - 208.0 - 6.0, root.y + 34.0, 208.0, h).clamp_to(ui.viewport, 10.0);
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    for (idx, (lbl, opt)) in sorts.into_iter().enumerate() {
        menu_item(
            ui,
            widget_id(("tb-s2", idx)),
            list.cut_top(30.0),
            None,
            lbl,
            vp.sort_by == opt,
            false,
            Action::SetTaskSort(opt),
        );
        let _ = list.cut_top(2.0);
    }
}

fn render_toolbar_filter_options(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    root: Rect,
    is_vi: bool,
) {
    let vp = &state.prefs.task_view_prefs;
    let l3 = state.toolbar_filter_level3;
    let pop =
        Rect::new(root.x - 204.0 - 6.0, root.y + 68.0, 204.0, 146.0).clamp_to(ui.viewport, 10.0);
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    menu_item(
        ui,
        widget_id("tb-f-ov"),
        list.cut_top(30.0),
        Some(icons::WARNING),
        if is_vi {
            "Chỉ việc quá hạn"
        } else {
            "Overdue Only"
        },
        vp.filter_overdue,
        false,
        Action::ToggleFilterOverdue,
    );
    let _ = list.cut_top(2.0);
    menu_item(
        ui,
        widget_id("tb-f-prio"),
        list.cut_top(30.0),
        Some(icons::FLAG),
        if is_vi {
            "Theo ưu tiên"
        } else {
            "By Priority"
        },
        !vp.filter_priorities.is_empty() || l3 == Some(ToolbarFilterLevel3::Priority),
        true,
        Action::SetToolbarFilterLevel3(Some(ToolbarFilterLevel3::Priority)),
    );
    let _ = list.cut_top(2.0);
    menu_item(
        ui,
        widget_id("tb-f-tags"),
        list.cut_top(30.0),
        Some(icons::TAG),
        if is_vi { "Theo thẻ" } else { "By Tags" },
        !vp.filter_tags.is_empty() || l3 == Some(ToolbarFilterLevel3::Tags),
        true,
        Action::SetToolbarFilterLevel3(Some(ToolbarFilterLevel3::Tags)),
    );
    let _ = list.cut_top(2.0);
    menu_item(
        ui,
        widget_id("tb-f-proj"),
        list.cut_top(30.0),
        Some(icons::FOLDER),
        if is_vi { "Theo dự án" } else { "By Project" },
        !vp.filter_project_ids.is_empty() || l3 == Some(ToolbarFilterLevel3::Project),
        true,
        Action::SetToolbarFilterLevel3(Some(ToolbarFilterLevel3::Project)),
    );
    if let Some(f3) = l3 {
        render_toolbar_filter_level3(ui, state, pop, f3);
    }
}

fn render_toolbar_filter_level3(
    ui: &mut Ui<'_, Action>,
    state: &AppState,
    l2_pop: Rect,
    kind: ToolbarFilterLevel3,
) {
    let p = ui.palette;
    let is_vi = state.prefs.locale == LocaleMode::Vi;
    let vp = &state.prefs.task_view_prefs;

    let rows: Vec<(String, Color, bool, Action)> = match kind {
        ToolbarFilterLevel3::Priority => [
            (if is_vi { "Khẩn cấp" } else { "Urgent" }, Priority::Urgent),
            (if is_vi { "Cao" } else { "High" }, Priority::High),
            (
                if is_vi { "Trung bình" } else { "Medium" },
                Priority::Medium,
            ),
            (if is_vi { "Thấp" } else { "Low" }, Priority::Low),
            (if is_vi { "Không" } else { "None" }, Priority::None),
        ]
        .into_iter()
        .map(|(lbl, pr)| {
            (
                lbl.to_string(),
                priority_ring_color(&p, pr),
                vp.filter_priorities.contains(&pr),
                Action::ToggleFilterPriority(pr),
            )
        })
        .collect(),
        ToolbarFilterLevel3::Tags => {
            collect_tag_summaries(&state.snapshot, "", TagSortOrder::NameAsc)
                .into_iter()
                .take(10)
                .map(|t| {
                    let on = vp
                        .filter_tags
                        .iter()
                        .any(|x| x.eq_ignore_ascii_case(&t.name));
                    (
                        format!("#{}", t.name),
                        p.badge_tint(resolve_tag_color(state, &t.name)),
                        on,
                        Action::ToggleFilterTag(t.name),
                    )
                })
                .collect()
        }
        ToolbarFilterLevel3::Project => active_projects(&state.snapshot)
            .into_iter()
            .take(10)
            .map(|pr| {
                let col = pr
                    .color
                    .as_deref()
                    .and_then(Color::from_hex)
                    .map_or(p.accent, |c| p.badge_tint(c));
                let on = vp.filter_project_ids.contains(&pr.id);
                (pr.name, col, on, Action::ToggleFilterProject(pr.id))
            })
            .collect(),
    };

    let h = (count_f32(rows.len().max(1)) * 32.0 + 16.0).min(320.0);
    let pop = Rect::new(l2_pop.x - 196.0 - 6.0, l2_pop.y, 196.0, h).clamp_to(ui.viewport, 10.0);
    draw_popover_surface(ui, pop);
    let mut list = pop.inset(8.0, 8.0);
    if rows.is_empty() {
        ui.out.draw.text(
            list.cut_top(30.0),
            if is_vi {
                "Chưa có mục nào"
            } else {
                "No items"
            },
            TextStyle::new(12.0, FontWeight::Regular, p.muted),
        );
        return;
    }
    for (idx, (lbl, swatch, on, act)) in rows.into_iter().enumerate() {
        let r = list.cut_top(30.0);
        let id = widget_id(("tb-f3-row", idx));
        if ui.is_hovered(id) {
            ui.out.draw.fill_rect(r, 6.0, p.glow);
        }
        let mut inner = r.inset(8.0, 0.0);
        let dot = inner.cut_left(14.0);
        ui.out
            .draw
            .circle(Point::new(dot.cx(), dot.cy()), 4.0, Some(swatch), None);
        let _ = inner.cut_left(6.0);
        if on {
            let chk = inner.cut_right(16.0);
            ui.out.draw.icon(chk, icons::CHECK, 11.0, p.accent);
        }
        ui.out.draw.text(
            inner,
            lbl,
            TextStyle::new(
                12.5,
                if on {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Regular
                },
                if on { p.text } else { p.dim },
            ),
        );
        ui.click_spot(id, r, act, CursorKind::Hand, None);
        let _ = list.cut_top(2.0);
    }
}

fn menu_item(
    ui: &mut Ui<'_, Action>,
    id: u64,
    rect: Rect,
    leading: Option<&str>,
    label: &str,
    checked: bool,
    has_submenu: bool,
    action: Action,
) {
    let p = ui.palette;
    if ui.is_hovered(id) {
        ui.out.draw.fill_rect(rect, 6.0, p.glow);
    }
    let mut inner = rect.inset(8.0, 0.0);
    if let Some(gl) = leading {
        ui.out.draw.icon(
            inner.cut_left(18.0),
            gl,
            12.5,
            if checked { p.accent } else { p.dim },
        );
        let _ = inner.cut_left(6.0);
    }
    if has_submenu {
        ui.out
            .draw
            .icon(inner.cut_right(14.0), icons::CHEVRON_LEFT, 10.0, p.muted);
    } else if checked {
        ui.out
            .draw
            .icon(inner.cut_right(16.0), icons::CHECK, 11.5, p.accent);
    }
    ui.out.draw.text(
        inner,
        label,
        TextStyle::new(
            12.5,
            if checked {
                FontWeight::SemiBold
            } else {
                FontWeight::Regular
            },
            if checked { p.text } else { p.dim },
        ),
    );
    ui.click_spot(id, rect, action, CursorKind::Hand, None);
}
