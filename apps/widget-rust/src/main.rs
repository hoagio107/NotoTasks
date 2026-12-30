#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app_state;
mod delegate;
mod error;
mod handlers;
mod quick_add;
mod tray;
mod views;

#[cfg(test)]
mod unit_tests;

use crate::actions::{ActiveOverlay, WidgetAction};
use crate::app_state::AppState;
use crate::delegate::WidgetApp;
use crate::views::render_widget_frame;
use chrono::Local;
use notoplus_d2d::backend::device::render_with_dwrite_to_png;
use notoplus_d2d::backend::window::{WindowConfig, run_window};
use notoplus_d2d::geom::Rect;
use notoplus_d2d::ui::Ui;
use notoplus_domain::dedup::sanitize_and_deduplicate_tasks;
use notoplus_domain::models::{
    GlassMode, LocaleMode, Priority, ProjectRecord, TaskRecord, TasksFileSnapshot, ThemeMode,
    WidgetConfig,
};
use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;
use notoplus_platform::{
    SingleInstanceState, WIDGET_WINDOW_TITLE, acquire_single_instance, is_startup_enabled,
};
use notoplus_storage::{
    ResolvedWorkspace, load_tasks_snapshot, load_widget_config, resolve_default_workspace,
};
use std::path::PathBuf;

fn maybe_run_render_smoke() -> Option<anyhow::Result<()>> {
    let args: Vec<String> = std::env::args().collect();
    let idx = args.iter().position(|a| a == "--render-smoke")?;
    let view_name = args.get(idx + 1).map_or("today", String::as_str);
    let out_path = PathBuf::from(args.get(idx + 2).map_or("widget_smoke.png", String::as_str));
    let is_light = args.iter().any(|a| a == "--light");

    let today = Local::now().date_naive();
    let today_ms = naive_date_to_local_midnight_ms(today);
    let demo_ws = ResolvedWorkspace {
        base_local_data_dir: PathBuf::new(),
        tasks_path: PathBuf::new(),
        manifest_path: PathBuf::new(),
        config_path: PathBuf::new(),
        manifest_locale: Some(LocaleMode::Vi),
        manifest_theme: None,
    };
    let mut snap = TasksFileSnapshot::default();
    snap.projects.push(ProjectRecord {
        id: "p-work".to_string(),
        name: "Công việc".to_string(),
        color: Some("#4772FA".to_string()),
        ..ProjectRecord::default()
    });
    snap.tasks.push(TaskRecord {
        id: "t-1".to_string(),
        title: "Kiểm tra giao diện Widget Direct2D".to_string(),
        scheduled_date: Some(today_ms),
        due_date: Some(today_ms),
        priority: Some(Priority::High),
        project_id: Some("p-work".to_string()),
        ..TaskRecord::default()
    });
    snap.tasks.push(TaskRecord {
        id: "t-2".to_string(),
        title: "Chỉnh độ đậm kính độc lập với app chính".to_string(),
        scheduled_date: Some(today_ms),
        due_date: Some(today_ms),
        priority: Some(Priority::Medium),
        ..TaskRecord::default()
    });

    let mut cfg = WidgetConfig {
        theme: if is_light {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        },
        glass_mode: GlassMode::Wallpaper,
        locale: LocaleMode::Vi,
        ..WidgetConfig::default()
    };
    if let Some(g_idx) = args.iter().position(|a| a == "--glass")
        && let Some(g_val) = args.get(g_idx + 1)
    {
        cfg.glass_mode = match g_val.as_str() {
            "solid" => GlassMode::Solid,
            "live" => GlassMode::Live,
            _ => GlassMode::Wallpaper,
        };
    }

    let state = AppState::new(demo_ws, snap, cfg);
    let mut app = WidgetApp::new(state, false, true);
    match view_name {
        "settings" => app.overlay = ActiveOverlay::Settings,
        "quickadd" => {
            app.quick_add.open_for_context(
                app.state.config.view_mode,
                app.state.selected_date,
                app.state.config.selected_project_id.as_deref(),
            );
            app.quick_add.show_subtasks_area = true;
            app.quick_add.new_subtask_title = "Subtask mẫu".to_string();
            app.quick_add.add_subtask_draft();
            crate::handlers::sync_quick_add_to_bufs(&mut app);
        }
        "mode" => app.overlay = ActiveOverlay::ModeMenu,
        "detail" => crate::handlers::open_task_detail(&mut app, "t-1"),
        _ => {}
    }

    let palette = app.palette();
    let vp = Rect::new(0.0, 0.0, 396.0, 620.0);
    Some(
        render_with_dwrite_to_png(palette, vp.w, vp.h, 1.0, &out_path, |measurer| {
            let mut ui_state = std::mem::take(&mut app.ui_state);
            let mut ui = Ui::<WidgetAction>::new(palette, vp, &mut ui_state, measurer);
            render_widget_frame(&mut ui, &app);
            ui.finish().draw
        })
        .map_err(Into::into),
    )
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    if let Some(smoke_res) = maybe_run_render_smoke() {
        return smoke_res;
    }

    let is_quick_add = std::env::args().any(|arg| arg == "--quick-add");
    if acquire_single_instance(is_quick_add) == SingleInstanceState::ExistingActivated {
        return Ok(());
    }

    let workspace = resolve_default_workspace()?;
    let mut config = load_widget_config(&workspace.config_path).unwrap_or_default();
    if let Some(locale) = workspace.manifest_locale
        && !workspace.config_path.exists()
    {
        config.locale = locale;
    }
    config.run_on_startup = is_startup_enabled();

    let (snapshot, corrupt_guard) = match load_tasks_snapshot(&workspace.tasks_path) {
        Ok(mut s) => {
            sanitize_and_deduplicate_tasks(&mut s);
            (s, false)
        }
        Err(err) => {
            log::error!("Widget failed loading tasks.json (activating fail-closed guard): {err}");
            (TasksFileSnapshot::default(), true)
        }
    };

    let mut state = AppState::new(workspace, snapshot, config.clone());
    state.corrupt_load_guard = corrupt_guard;

    let win_cfg = WindowConfig {
        title: WIDGET_WINDOW_TITLE.to_string(),
        class_name: "NotoTasksDirect2DWidgetClass".to_string(),
        width: config.window_width.max(300),
        height: config.window_height.max(360),
        x: config.window_x,
        y: config.window_y,
        maximized: false,
        start_minimized: false,
        min_width: Some(300),
        min_height: Some(360),
        tool_window: true,
    };

    let app = WidgetApp::new(state, is_quick_add, false);
    run_window(&win_cfg, app)?;
    Ok(())
}
