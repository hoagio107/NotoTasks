//! Root 4-column GPUI Fern Shell rendered on Direct2D Smooth frosted glass:
//! `[62px Icon Rail] [Collapsible Secondary Sidebar] [Main Canvas flex-1] [384px Right Detail Panel]`
//! + Floating 48px FAB, Floating 640px Rich Quick Add Popover, Search Modal, Settings & Popovers.

use crate::actions::Action;
use crate::state::{AppState, NavSection, TaskSubTab};
use crate::views::account_popover::{render_account_popover, render_cloud_onboarding_modal};
use crate::views::calendar::render_calendar_view;
use crate::views::detail_drawer::{DETAIL_PANEL_WIDTH, render_detail_panel};
use crate::views::habits::render_habits_view;
use crate::views::kanban::render_global_kanban_view;
use crate::views::lists_sidebar::render_fern_lists_sidebar;
use crate::views::organize::{
    ArchiveMode, render_archive_or_trash_view, render_recurring_view, render_statistics_view,
    render_tags_manager_view,
};
use crate::views::overlays::{
    render_active_alarm_modal, render_confirm_and_input_modals, render_context_menu,
    render_notifications_popover, render_search_modal, render_toolbar_popover,
};
use crate::views::pomodoro::render_pomodoro_view;
use crate::views::projects::{render_project_board_view, render_projects_sidebar};
use crate::views::quick_add_modal::{render_floating_quick_add_fab, render_rich_quick_add_modal};
use crate::views::rail::{FERN_RAIL_WIDTH, render_fern_icon_rail};
use crate::views::settings::render_settings_overlay;
use crate::views::tasks_list::{render_floating_bulk_bar, render_tasks_main_view};
use crate::views::titlebar::{TITLEBAR_HEIGHT, render_titlebar};
use notoplus_d2d::draw::{FontWeight, TextAlign, TextStyle};
use notoplus_d2d::geom::Rect;
use notoplus_d2d::ui::Ui;
use notoplus_domain::models::GlassMode;

pub(crate) fn render_app(ui: &mut Ui<'_, Action>, state: &AppState) {
    let p = ui.palette;
    let vp = ui.viewport;

    // Distinct 3-mode glass rendering (Solid = opaque, Wallpaper / unfocused Live fallback = blurred
    // wallpaper + luminous tint, focused Live = DWM Acrylic)
    if state.effective_glass_mode() == GlassMode::Solid {
        ui.out.draw.fill_rect(vp, 0.0, p.solid);
    } else if state.uses_wallpaper_backdrop() {
        let (top_mul, bot_mul) = if p.is_dark {
            (0.78, 0.86)
        } else {
            (0.90, 0.94)
        };
        let top_a = (p.tint_top.a * top_mul).clamp(0.28, 0.86);
        let bot_a = (p.tint_bottom.a * bot_mul).clamp(0.34, 0.90);
        ui.out
            .draw
            .fill_gradient(vp, 0.0, p.tint_top.alpha(top_a), p.tint_bottom.alpha(bot_a));
    } else {
        ui.out
            .draw
            .fill_gradient(vp, 0.0, p.tint_top, p.tint_bottom);
    }

    let mut row = vp;
    let titlebar_r = row.cut_top(TITLEBAR_HEIGHT);
    // Scope `ui.viewport` to the workspace below the titlebar so all Layer 2 modal scrims, centered
    // modals, and clamped popovers stay strictly below the 34px titlebar and never block the 3 lamps.
    let body_vp = row;
    ui.viewport = body_vp;

    if let Some(err) = &state.corrupt_tasks_load_error {
        let banner = row.cut_top(30.0);
        ui.out.draw.fill_rect(banner, 0.0, p.danger.alpha(0.22));
        ui.out.draw.text(
            banner.inset(14.0, 0.0),
            format!("Read-only protection (tasks.json load failed): {err}"),
            TextStyle::new(12.0, FontWeight::SemiBold, p.danger).align(TextAlign::Center),
        );
    }

    // Column 1: 62px Fern Left Icon Rail (8 nav icons + bottom circular avatar & tools)
    let rail_r = row.cut_left(FERN_RAIL_WIDTH);
    render_fern_icon_rail(ui, state, rail_r);

    // Inner Workspace Container (Columns 2..4) sits inside an inset rounded top-left L-border
    // (`x = FERN_RAIL_WIDTH..right, y = TITLEBAR_HEIGHT..bottom`) matching the seamless outer frame.
    let ws_rect = row;
    let inset_corner_r = 10.0;
    let ws_frame = Rect::new(
        ws_rect.x,
        ws_rect.y,
        ws_rect.w + inset_corner_r + 4.0,
        ws_rect.h + inset_corner_r + 4.0,
    );
    // Fill tiny top-left corner behind the 10px curve so the outer `p.rail_bg` shell wraps seamlessly.
    ui.out.draw.fill_rect(
        Rect::new(ws_rect.x, ws_rect.y, inset_corner_r, inset_corner_r),
        0.0,
        p.rail_bg,
    );
    ui.push_clip(ws_frame, inset_corner_r);

    // Column 2: Collapsible Secondary Sidebar (Tasks Lists + Solar/Lunar Mini Cal, or Projects Panel)
    if state.is_secondary_sidebar_visible(vp.w) {
        let sb_w = state.secondary_sidebar_width(vp.w);
        let sb_r = row.cut_left(sb_w);
        match state.active_section {
            NavSection::Tasks => render_fern_lists_sidebar(ui, state, sb_r, vp.w),
            NavSection::Projects => render_projects_sidebar(ui, state, sb_r),
            _ => {}
        }
    }

    // Column 4: Seamless 384px Right Task Detail Panel (always shown when allowed & selected, matching GPUI)
    let detail_r = if state.detail_panel_allowed() && state.detail_draft.is_some() {
        let dw = DETAIL_PANEL_WIDTH.min((row.w * 0.48).max(260.0));
        Some(row.cut_right(dw))
    } else {
        None
    };

    // Column 3: Main Workspace Canvas
    let col3_rect = row;
    match state.active_section {
        NavSection::Tasks => match state.task_tab {
            TaskSubTab::TagFilter if state.selected_tag_filter.is_none() => {
                render_tags_manager_view(ui, state, row, vp.w);
            }
            TaskSubTab::Completed => {
                render_archive_or_trash_view(ui, state, row, vp.w, ArchiveMode::Completed);
            }
            TaskSubTab::WontDo => {
                render_archive_or_trash_view(ui, state, row, vp.w, ArchiveMode::WontDo);
            }
            TaskSubTab::Trash => {
                render_archive_or_trash_view(ui, state, row, vp.w, ArchiveMode::Trash);
            }
            _ => render_tasks_main_view(ui, state, row, vp.w),
        },
        NavSection::Projects => render_project_board_view(ui, state, row, vp.w),
        NavSection::Recurring => render_recurring_view(ui, state, row, vp.w),
        NavSection::Calendar => render_calendar_view(ui, state, row, vp.w),
        NavSection::Habits => render_habits_view(ui, state, row, vp.w),
        NavSection::Focus => render_pomodoro_view(ui, state, row, vp.w),
        NavSection::Kanban => render_global_kanban_view(ui, state, row, vp.w),
        NavSection::Statistics => render_statistics_view(ui, state, row, vp.w),
    }

    if let Some(dr) = detail_r {
        render_detail_panel(ui, state, dr, body_vp);
    }

    ui.pop_clip();
    // Single continuous inset hairline border along workspace left & top edges (curves smoothly at top-left).
    ui.out
        .draw
        .stroke_rect(ws_frame, inset_corner_r, 1.0, p.line);

    // Floating bottom-centered Bulk Action Bar (1:1 GPUI `toolbar.rs:1076`)
    if state.is_selecting_mode {
        ui.set_layer(1);
        render_floating_bulk_bar(ui, state, col3_rect);
    }

    // Rich Quick Add Popover renders BEFORE FAB so `×` FAB stays above backdrop & closes directly (1:1 GPUI `shell.rs:2046-2047`)
    if state.quick_add.modal_open {
        ui.set_layer(2);
        render_rich_quick_add_modal(ui, state, body_vp);
        render_floating_quick_add_fab(ui, state, body_vp);
    } else {
        ui.set_layer(1);
        render_floating_quick_add_fab(ui, state, body_vp);
    }
    ui.set_layer(0);

    // Popovers, Search Modal, Context Menu, Settings & Toast (all scoped inside `body_vp`)
    render_toolbar_popover(ui, state);
    render_account_popover(ui, state);
    render_notifications_popover(ui, state);
    render_context_menu(ui, state);
    render_search_modal(ui, state);
    render_confirm_and_input_modals(ui, state);
    render_settings_overlay(ui, state);
    // Onboarding Merge-vs-Separate dialog must always sit above Settings so it can never be hidden.
    render_cloud_onboarding_modal(ui, state);
    render_active_alarm_modal(ui, state);

    // Restore full viewport and render the 34px titlebar on Layer 3 so drag + 3 glowing lamps always work.
    ui.viewport = vp;
    render_titlebar(ui, state, titlebar_r);
}
