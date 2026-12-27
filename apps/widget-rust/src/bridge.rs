use crate::app_state::{AppState, DetailDraft, ReminderPreset};
use crate::bridge_quick_add::{sync_quick_add_ui, wire_quick_add_callbacks};
use crate::quick_add::QuickAddDraft;
use crate::slint_ui::{
    HabitRowItem, MainWindow, ProjectOptionItem, SubtaskItem, TaskRowItem, UiStrings, WeekDayItem,
};
use crate::tray::{TrayAction, WidgetTray};
use chrono::{Datelike, Days, Local, NaiveDate};
use notoplus_domain::filters::{
    ProjectedTaskRow, active_projects, build_week_strip, filter_tasks_for_view,
};
use notoplus_domain::habits_ops::list_habits_for_date;
use notoplus_domain::i18n::{WidgetStrings, strings_for};
use notoplus_domain::models::{
    HabitGoalType, LocaleMode, Priority, ProjectRecord, RepeatUnit, TaskRecord, TasksFileSnapshot,
    ThemeMode, WidgetConfig, WidgetViewMode,
};
use notoplus_domain::recurrence::to_local_date_key;
use notoplus_platform::{self as platform, WindowBounds};
use notoplus_storage::{
    ResolvedWorkspace, WatchSignal, WorkspaceWatcher, load_tasks_snapshot, load_widget_config,
    resolve_workspace_from_root, save_tasks_snapshot, save_widget_config,
};
use parking_lot::{Condvar, Mutex};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};

enum PersistJob {
    SaveTasks {
        path: PathBuf,
        snapshot: Box<TasksFileSnapshot>,
    },
    SaveConfig {
        path: PathBuf,
        config: Box<WidgetConfig>,
    },
}

struct WatchReloadQueue {
    state: Mutex<WatchReloadState>,
    signal: Condvar,
}

struct WatchReloadState {
    pending: Option<WatchSignal>,
    closed: bool,
}

pub(crate) struct BridgeRuntime {
    pub(crate) state: RefCell<AppState>,
    persist_tx: Sender<PersistJob>,
    watcher: RefCell<Option<Arc<WorkspaceWatcher>>>,
    watch_queue: RefCell<Option<Arc<WatchReloadQueue>>>,
    hwnd: RefCell<Option<isize>>,
    tray: RefCell<Option<WidgetTray>>,
    pub(crate) quick_add: RefCell<QuickAddDraft>,
    detail_project_id: RefCell<Option<String>>,
}

fn spawn_persistence_worker() -> Sender<PersistJob> {
    let (tx, rx) = mpsc::channel::<PersistJob>();
    if let Err(err) = platform::spawn_thread("notoplus-persist", move || {
        while let Ok(job) = rx.recv() {
            match job {
                PersistJob::SaveTasks { path, snapshot } => {
                    if let Err(err) = save_tasks_snapshot(&path, &snapshot) {
                        log::error!("Failed saving tasks snapshot: {err}");
                    }
                }
                PersistJob::SaveConfig { path, config } => {
                    if let Err(err) = save_widget_config(&path, &config) {
                        log::error!("Failed saving widget config: {err}");
                    }
                }
            }
        }
    }) {
        log::error!("Failed spawning persistence worker thread: {err}");
    }
    tx
}

fn to_ui_strings(s: &WidgetStrings) -> UiStrings {
    UiStrings {
        add_btn: s.add_btn.into(),
        app_title: s.app_title.into(),
        back_btn: s.back_btn.into(),
        calendar_lunar: s.calendar_lunar.into(),
        calendar_solar: s.calendar_solar.into(),
        cancel: s.cancel.into(),
        completed_section: s.completed_section.into(),
        confirm_delete_series: s.confirm_delete_series.into(),
        confirm_delete_single: s.confirm_delete_single.into(),
        confirm_delete_title: s.confirm_delete_title.into(),
        detail_date_label: s.detail_date_label.into(),
        detail_delete: s.detail_delete.into(),
        detail_desc_label: s.detail_desc_label.into(),
        detail_desc_placeholder: s.detail_desc_placeholder.into(),
        detail_priority_label: s.detail_priority_label.into(),
        detail_project_label: s.detail_project_label.into(),
        detail_reminder_label: s.detail_reminder_label.into(),
        detail_repeat_label: s.detail_repeat_label.into(),
        detail_save: s.detail_save.into(),
        detail_subtask_placeholder: s.detail_subtask_placeholder.into(),
        detail_subtasks_label: s.detail_subtasks_label.into(),
        detail_time_label: s.detail_time_label.into(),
        detail_title_label: s.detail_title_label.into(),
        hide_completed_label: s.hide_completed_label.into(),
        pin_desktop_label: s.pin_desktop_label.into(),
        inbox: s.inbox.into(),
        locale_label: s.locale_label.into(),
        mode_inbox: s.mode_inbox.into(),
        mode_overdue: s.mode_overdue.into(),
        mode_habits: s.mode_habits.into(),
        mode_timeline: s.mode_timeline.into(),
        no_tasks_subtitle: s.no_tasks_subtitle.into(),
        no_tasks_title: s.no_tasks_title.into(),
        opacity_label: s.opacity_label.into(),
        open_app: s.open_app.into(),
        overdue: s.overdue.into(),
        priority_high: s.priority_high.into(),
        priority_low: s.priority_low.into(),
        priority_medium: s.priority_medium.into(),
        priority_none: s.priority_none.into(),
        priority_urgent: s.priority_urgent.into(),
        projects_heading: s.projects_heading.into(),
        quick_add_placeholder: s.quick_add_placeholder.into(),
        reminder_15m: s.reminder_15m.into(),
        reminder_1h: s.reminder_1h.into(),
        reminder_30m: s.reminder_30m.into(),
        reminder_5m: s.reminder_5m.into(),
        reminder_9am: s.reminder_morning_9am.into(),
        reminder_at_time: s.reminder_at_time.into(),
        reminder_none: s.reminder_none.into(),
        repeat_day: s.repeat_day.into(),
        repeat_month: s.repeat_month.into(),
        repeat_none: s.repeat_none.into(),
        repeat_week: s.repeat_week.into(),
        repeat_year: s.repeat_year.into(),
        settings_title: s.settings_title.into(),
        startup_label: s.startup_label.into(),
        theme_dark: s.theme_dark.into(),
        theme_label: s.theme_label.into(),
        theme_light: s.theme_light.into(),
        theme_system: s.theme_system.into(),
        today: s.today.into(),
        tomorrow: s.tomorrow.into(),
    }
}

fn format_month_year(date: NaiveDate, locale: LocaleMode) -> String {
    match locale {
        LocaleMode::Vi => format!("Tháng {}, {}", date.month(), date.year()),
        LocaleMode::En => date.format("%B %Y").to_string(),
    }
}

fn project_label_for_id(projects: &[ProjectRecord], id: Option<&str>) -> String {
    let Some(pid) = id else {
        return String::new();
    };
    projects
        .iter()
        .find(|p| p.id == pid)
        .map_or_else(String::new, |p| p.name.clone())
}

pub(crate) fn queue_save_tasks(rt: &BridgeRuntime) {
    let state = rt.state.borrow();
    if state.corrupt_load_guard {
        log::error!("Widget refusing to overwrite corrupt tasks.json");
        return;
    }
    if let Some(watcher) = rt.watcher.borrow().as_ref() {
        watcher.mark_self_write();
    }
    if let Err(err) = rt.persist_tx.send(PersistJob::SaveTasks {
        path: state.workspace.tasks_path.clone(),
        snapshot: Box::new(state.snapshot.clone()),
    }) {
        log::error!("Failed queuing widget tasks persistence job: {err}");
    }
}

fn queue_save_config(rt: &BridgeRuntime) {
    let state = rt.state.borrow();
    if let Err(err) = rt.persist_tx.send(PersistJob::SaveConfig {
        path: state.workspace.config_path.clone(),
        config: Box::new(state.config.clone()),
    }) {
        log::error!("Failed queuing widget config persistence job: {err}");
    }
}

pub(crate) fn parse_hex_slint_color(hex: Option<&str>) -> slint::Color {
    let raw = hex.unwrap_or("").trim().trim_start_matches('#');
    if raw.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&raw[0..2], 16),
            u8::from_str_radix(&raw[2..4], 16),
            u8::from_str_radix(&raw[4..6], 16),
        )
    {
        return slint::Color::from_rgb_u8(r, g, b);
    }
    slint::Color::from_rgb_u8(0x47, 0x72, 0xFA)
}

fn project_open_count(snapshot: &TasksFileSnapshot, project_id: &str) -> i32 {
    let count = snapshot
        .tasks
        .iter()
        .filter(|t| {
            t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(project_id)
        })
        .count();
    i32::try_from(count).unwrap_or(i32::MAX)
}

fn sync_header_and_settings(
    ui: &MainWindow,
    rt: &BridgeRuntime,
    state: &AppState,
    strings: &WidgetStrings,
    projects: &[ProjectRecord],
) {
    let system_dark = platform::system_prefers_dark();
    let effective_dark = state.effective_is_dark(system_dark);
    if let Some(hwnd) = *rt.hwnd.borrow() {
        platform::set_window_theme(hwnd, effective_dark);
    }

    ui.set_is_dark(effective_dark);
    ui.set_surface_alpha(f32::from(state.config.opacity.clamp(40, 100)) / 100.0);
    ui.set_strings(to_ui_strings(strings));
    ui.set_is_pinned(state.config.always_on_top);
    ui.set_theme_idx(state.config.theme.to_index());
    ui.set_opacity_pct(i32::from(state.config.opacity.clamp(40, 100)));
    ui.set_hide_completed(state.config.hide_completed);
    ui.set_run_on_startup(state.config.run_on_startup);
    ui.set_locale_idx(state.config.locale.to_index());
    ui.set_completed_expanded(state.is_completed_expanded);

    let mode_idx = match state.config.view_mode {
        WidgetViewMode::Timeline => 0,
        WidgetViewMode::Inbox => 1,
        WidgetViewMode::Overdue => 2,
        WidgetViewMode::Project => 3,
        WidgetViewMode::Habits => 4,
    };
    let mode_label = match state.config.view_mode {
        WidgetViewMode::Timeline => strings.mode_timeline.to_string(),
        WidgetViewMode::Inbox => strings.mode_inbox.to_string(),
        WidgetViewMode::Overdue => strings.mode_overdue.to_string(),
        WidgetViewMode::Habits => strings.mode_habits.to_string(),
        WidgetViewMode::Project => {
            let pname = project_label_for_id(projects, state.config.selected_project_id.as_deref());
            if pname.is_empty() {
                strings.projects_heading.to_string()
            } else {
                pname
            }
        }
    };
    ui.set_active_mode_idx(mode_idx);
    ui.set_current_mode_label(mode_label.into());
    ui.set_active_project_id(
        state
            .config
            .selected_project_id
            .clone()
            .unwrap_or_default()
            .into(),
    );

    let active_proj_color = state
        .config
        .selected_project_id
        .as_deref()
        .and_then(|pid| projects.iter().find(|p| p.id == pid))
        .map_or_else(
            || parse_hex_slint_color(None),
            |p| parse_hex_slint_color(p.color.as_deref()),
        );
    ui.set_active_project_color(active_proj_color);

    let proj_items: Vec<ProjectOptionItem> = projects
        .iter()
        .map(|p| ProjectOptionItem {
            id: p.id.clone().into(),
            name: p.name.clone().into(),
            color: p.color.clone().unwrap_or_default().into(),
            dot_color: parse_hex_slint_color(p.color.as_deref()),
            task_count: project_open_count(&state.snapshot, &p.id),
        })
        .collect();
    ui.set_projects(ModelRc::new(VecModel::from(proj_items)));
}

fn sync_calendar_and_tasks(
    ui: &MainWindow,
    state: &AppState,
    strings: &WidgetStrings,
    today: NaiveDate,
    now_ms: i64,
) {
    ui.set_month_year_label(format_month_year(state.selected_date, state.config.locale).into());
    let week_cells: Vec<WeekDayItem> =
        build_week_strip(&state.snapshot, state.selected_date, today, strings)
            .into_iter()
            .map(|c| WeekDayItem {
                date_key: to_local_date_key(c.date).into(),
                weekday_label: c.weekday_label.into(),
                solar_day: c.solar_day,
                lunar_label: c.lunar_label.into(),
                is_today: c.is_today,
                is_selected: c.is_selected,
                has_tasks: c.has_tasks,
                task_count: c.task_count,
            })
            .collect();
    ui.set_week_days(ModelRc::new(VecModel::from(week_cells)));

    let view = filter_tasks_for_view(
        &state.snapshot,
        state.config.view_mode,
        state.selected_date,
        state.config.selected_project_id.as_deref(),
        state.config.hide_completed,
        today,
        now_ms,
        strings,
    );
    ui.set_timeline_count(view.timeline_today_count);
    ui.set_inbox_count(view.inbox_count);
    ui.set_overdue_count(view.overdue_count);

    let map_row = |r: ProjectedTaskRow| {
        let is_virtual = r.is_virtual();
        let is_overdue = r.is_overdue();
        TaskRowItem {
            id: r.id.into(),
            title: r.title.into(),
            completed: r.completed,
            is_virtual,
            source_task_id: r.source_task_id.into(),
            priority_idx: r.priority.to_index(),
            time_label: r.time_label.into(),
            date_label: r.date_label.into(),
            project_name: r.project_name.into(),
            project_color: r.project_color.into(),
            subtask_summary: r.subtask_summary.into(),
            has_repeat: r.has_repeat,
            has_reminder: r.has_reminder,
            is_overdue,
        }
    };
    ui.set_active_tasks(ModelRc::new(VecModel::from(
        view.active.into_iter().map(map_row).collect::<Vec<_>>(),
    )));
    ui.set_completed_tasks(ModelRc::new(VecModel::from(
        view.completed.into_iter().map(map_row).collect::<Vec<_>>(),
    )));

    let today_habits = list_habits_for_date(&state.snapshot, today, false);
    let today_hab_pending = today_habits
        .iter()
        .filter(|h| h.scheduled_today && !h.is_done)
        .count();
    ui.set_habits_count(i32::try_from(today_hab_pending).unwrap_or(99));

    let day_habits = list_habits_for_date(&state.snapshot, state.selected_date, false);
    let sched_total = day_habits.iter().filter(|h| h.scheduled_today).count();
    let sched_done = day_habits
        .iter()
        .filter(|h| h.scheduled_today && h.is_done)
        .count();
    ui.set_habits_total_count(i32::try_from(sched_total).unwrap_or(0));
    ui.set_habits_done_count(i32::try_from(sched_done).unwrap_or(0));

    let habit_items: Vec<HabitRowItem> = day_habits
        .into_iter()
        .map(|h| {
            let is_count = h.habit.goal_type == HabitGoalType::Count;
            let progress_label = if is_count {
                if h.habit.unit.trim().is_empty() {
                    format!("{}/{}", h.value, h.target.max(1))
                } else {
                    format!("{}/{} {}", h.value, h.target.max(1), h.habit.unit.trim())
                }
            } else {
                String::new()
            };
            let time_label = h
                .habit
                .reminder
                .as_ref()
                .filter(|r| r.enabled)
                .map_or_default(|r| r.time_hhmm.clone());
            HabitRowItem {
                id: h.habit.id.into(),
                name: h.habit.name.into(),
                accent_color: parse_hex_slint_color(Some(&h.habit.color)),
                is_count,
                current_value: i32::try_from(h.value).unwrap_or(0),
                target_value: i32::try_from(h.target.max(1)).unwrap_or(1),
                progress_label: progress_label.into(),
                is_completed: h.is_done,
                is_skipped: h.is_skipped,
                streak: i32::try_from(h.stats.current_streak).unwrap_or(0),
                time_label: time_label.into(),
            }
        })
        .collect();
    ui.set_habits(ModelRc::new(VecModel::from(habit_items)));
}

pub(crate) fn sync_ui(ui: &MainWindow, rt: &BridgeRuntime) {
    let state = rt.state.borrow();
    let now_local = Local::now();
    let today = now_local.date_naive();
    let now_ms = now_local.timestamp_millis();
    let strings = strings_for(state.config.locale);
    let projects = active_projects(&state.snapshot);

    sync_header_and_settings(ui, rt, &state, strings, &projects);
    sync_calendar_and_tasks(ui, &state, strings, today, now_ms);
    sync_quick_add_ui(ui, rt, &state, &projects);

    let detail_open = state.active_detail_id.is_some();
    ui.set_is_detail_open(detail_open);
    ui.set_show_delete_confirm(state.show_delete_confirm);

    if let Some(detail_id) = &state.active_detail_id
        && let Some(task) = state.snapshot.tasks.iter().find(|t| &t.id == detail_id)
    {
        sync_detail_panel(ui, rt, &state, task, &projects);
    }

    if let Some(tray) = rt.tray.borrow().as_ref() {
        tray.sync_labels(state.config.locale, state.config.run_on_startup);
    }
}

fn sync_detail_panel(
    ui: &MainWindow,
    rt: &BridgeRuntime,
    state: &AppState,
    task: &TaskRecord,
    projects: &[ProjectRecord],
) {
    let subs: Vec<SubtaskItem> = state
        .snapshot
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref() == Some(task.id.as_str()) && !t.is_cancelled())
        .map(|sub| SubtaskItem {
            id: sub.id.clone().into(),
            title: sub.title.clone().into(),
            completed: sub.completed,
        })
        .collect();
    ui.set_detail_subtasks(ModelRc::new(VecModel::from(subs)));
    let detail_pid = rt.detail_project_id.borrow().clone();
    ui.set_detail_project_label(project_label_for_id(projects, detail_pid.as_deref()).into());
    ui.set_detail_has_repeat_series(task.repeat_config.is_some() || task.series_id.is_some());
}

fn populate_detail_fields(
    ui: &MainWindow,
    rt: &BridgeRuntime,
    task: &TaskRecord,
    projects: &[ProjectRecord],
) {
    let (d_str, t_str) = AppState::task_date_time_strings(task);
    rt.detail_project_id
        .borrow_mut()
        .clone_from(&task.project_id);

    ui.set_detail_title(task.title.clone().into());
    ui.set_detail_desc(task.description.clone().unwrap_or_default().into());
    ui.set_detail_date(d_str.into());
    ui.set_detail_time(t_str.into());
    ui.set_detail_priority_idx(task.priority.unwrap_or(Priority::None).to_index());
    ui.set_detail_project_label(project_label_for_id(projects, task.project_id.as_deref()).into());
    ui.set_detail_reminder_idx(ReminderPreset::from_task(task).to_index());
    ui.set_detail_repeat_unit_idx(
        task.repeat_config
            .as_ref()
            .map_or(0, |c| c.repeat_unit.to_index()),
    );
    ui.set_detail_repeat_interval(
        task.repeat_config
            .as_ref()
            .map_or(1, |c| i32::try_from(c.repeat_interval.max(1)).unwrap_or(1)),
    );
    ui.set_detail_is_lunar(
        task.repeat_config
            .as_ref()
            .and_then(|c| c.calendar_type.as_deref())
            == Some("lunar"),
    );
    ui.set_detail_new_subtask(SharedString::default());
}

fn install_workspace_watcher(
    manifest_dir: &std::path::Path,
    tasks_path: &std::path::Path,
    ui_weak: &slint::Weak<MainWindow>,
    rt: &Rc<BridgeRuntime>,
) {
    if let Some(prev_q) = rt.watch_queue.borrow_mut().take() {
        prev_q.state.lock().closed = true;
        prev_q.signal.notify_all();
    }
    let queue = Arc::new(WatchReloadQueue {
        state: Mutex::new(WatchReloadState {
            pending: None,
            closed: false,
        }),
        signal: Condvar::new(),
    });
    let worker_q = Arc::clone(&queue);
    let dir_c = manifest_dir.to_path_buf();
    let tasks_c = tasks_path.to_path_buf();
    let ui_c = ui_weak.clone();

    if let Err(err) = platform::spawn_thread("notoplus-watch-sync", move || {
        loop {
            let next_sig = {
                let mut st = worker_q.state.lock();
                while st.pending.is_none() && !st.closed {
                    worker_q.signal.wait(&mut st);
                }
                if st.closed {
                    break;
                }
                st.pending.take()
            };
            let Some(signal) = next_sig else {
                continue;
            };
            let loaded = match signal {
                WatchSignal::TasksChanged => load_tasks_snapshot(&tasks_c).map(|s| (None, s)),
                WatchSignal::ManifestChanged => {
                    let next_ws = resolve_workspace_from_root(&dir_c);
                    load_tasks_snapshot(&next_ws.tasks_path).map(|s| (Some(next_ws), s))
                }
            };
            match loaded {
                Ok((maybe_ws, snap)) => {
                    let ui_inner = ui_c.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        let _keep = &ui_inner;
                        dispatch_ui_reload(maybe_ws, snap);
                    });
                }
                Err(err) => {
                    log::error!(
                        "Failed reloading tasks snapshot from {}: {err}",
                        tasks_c.display()
                    );
                }
            }
        }
    }) {
        log::error!("Failed spawning widget watch reload worker: {err}");
        return;
    }

    let cb_q = Arc::clone(&queue);
    let watcher_res = WorkspaceWatcher::start(manifest_dir, tasks_path, move |signal| {
        let mut st = cb_q.state.lock();
        // Coalesce burst signals while preserving ManifestChanged precedence over TasksChanged.
        st.pending = match (st.pending, signal) {
            (Some(WatchSignal::ManifestChanged), _) | (_, WatchSignal::ManifestChanged) => {
                Some(WatchSignal::ManifestChanged)
            }
            _ => Some(WatchSignal::TasksChanged),
        };
        cb_q.signal.notify_one();
    });

    match watcher_res {
        Ok(w) => {
            *rt.watcher.borrow_mut() = Some(Arc::new(w));
            *rt.watch_queue.borrow_mut() = Some(queue);
        }
        Err(err) => {
            queue.state.lock().closed = true;
            queue.signal.notify_all();
            log::warn!("Failed starting workspace file watcher: {err}");
        }
    }
}

fn setup_reload_handler(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let ui_weak = ui.as_weak();
    let rt_weak = Rc::downgrade(rt);
    UI_RELOAD_HANDLER.with(|cell| {
        *cell.borrow_mut() = Some(Box::new(move |maybe_ws, snap| {
            let Some(rt_strong) = rt_weak.upgrade() else {
                return;
            };
            let Some(ui_strong) = ui_weak.upgrade() else {
                return;
            };
            let mut switched_workspace: Option<ResolvedWorkspace> = None;
            {
                let mut st = rt_strong.state.borrow_mut();
                if let Some(ws) = maybe_ws {
                    let path_changed = ws.tasks_path != st.workspace.tasks_path;
                    st.apply_manifest_preferences(ws.manifest_locale);
                    st.workspace = ws.clone();
                    if path_changed {
                        switched_workspace = Some(ws);
                    }
                }
                st.apply_external_snapshot(snap);
            }
            if let Some(next_ws) = switched_workspace {
                let next_weak = ui_strong.as_weak();
                install_workspace_watcher(
                    &next_ws.base_local_data_dir,
                    &next_ws.tasks_path,
                    &next_weak,
                    &rt_strong,
                );
            }
            sync_ui(&ui_strong, &rt_strong);
        }));
    });
}

fn attach_platform_window(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let Some(hwnd) = platform::find_widget_window_handle() else {
        return;
    };
    *rt.hwnd.borrow_mut() = Some(hwnd);
    let (pin, is_dark, initial_bounds) = {
        let st = rt.state.borrow();
        let raw_bounds = WindowBounds {
            x: st.config.window_x.unwrap_or(100),
            y: st.config.window_y.unwrap_or(100),
            width: st.config.window_width.clamp(300, 900),
            height: st.config.window_height.clamp(420, 1100),
        };
        (
            st.config.always_on_top,
            st.effective_is_dark(platform::system_prefers_dark()),
            (st.config.window_x.is_some() && st.config.window_y.is_some())
                .then(|| platform::clamp_bounds_to_work_area(raw_bounds)),
        )
    };
    let wake_ui = ui.as_weak();
    platform::configure_widget_window(hwnd, pin, is_dark, move |quick_add| {
        let ui_clone = wake_ui.clone();
        let _ = slint::invoke_from_event_loop(move || {
            platform::show_and_focus_window(hwnd);
            if quick_add && let Some(w) = ui_clone.upgrade() {
                w.invoke_focus_quick_add();
            }
        });
    });
    if let Some(bounds) = initial_bounds {
        ui.window()
            .set_position(slint::PhysicalPosition::new(bounds.x, bounds.y));
        if let (Ok(w), Ok(h)) = (u32::try_from(bounds.width), u32::try_from(bounds.height)) {
            ui.window().set_size(slint::PhysicalSize::new(w, h));
        }
    } else {
        ui.window().set_size(slint::LogicalSize::new(396.0, 620.0));
    }
}

pub(crate) fn run_widget(
    initial_workspace: &ResolvedWorkspace,
    start_quick_add: bool,
) -> anyhow::Result<()> {
    let mut config = match load_widget_config(&initial_workspace.config_path) {
        Ok(cfg) => cfg,
        Err(err) => {
            log::warn!(
                "Failed loading widget config from {}: {err}",
                initial_workspace.config_path.display()
            );
            WidgetConfig::default()
        }
    };
    if let Some(locale) = initial_workspace.manifest_locale {
        config.locale = locale;
    }
    config.run_on_startup = platform::is_startup_enabled();

    let (snapshot, corrupt_load_guard) = match load_tasks_snapshot(&initial_workspace.tasks_path) {
        Ok(snap) => (snap, false),
        Err(err) => {
            log::error!(
                "Failed loading tasks snapshot from {}: {err}",
                initial_workspace.tasks_path.display()
            );
            (TasksFileSnapshot::default(), true)
        }
    };
    let mut app_state = AppState::new(initial_workspace.clone(), snapshot, config);
    app_state.corrupt_load_guard = corrupt_load_guard;

    let ui = MainWindow::new().map_err(|err| anyhow::anyhow!("Slint window init failed: {err}"))?;
    let persist_tx = spawn_persistence_worker();

    let rt = Rc::new(BridgeRuntime {
        state: RefCell::new(app_state),
        persist_tx,
        watcher: RefCell::new(None),
        watch_queue: RefCell::new(None),
        hwnd: RefCell::new(None),
        tray: RefCell::new(None),
        quick_add: RefCell::new(QuickAddDraft::default()),
        detail_project_id: RefCell::new(None),
    });

    setup_reload_handler(&ui, &rt);
    install_workspace_watcher(
        &initial_workspace.base_local_data_dir,
        &initial_workspace.tasks_path,
        &ui.as_weak(),
        &rt,
    );

    sync_ui(&ui, &rt);
    ui.show()
        .map_err(|err| anyhow::anyhow!("Failed showing Slint window: {err}"))?;

    setup_tray(&ui, &rt);
    wire_window_callbacks(&ui, &rt);
    wire_navigation_callbacks(&ui, &rt);
    wire_task_callbacks(&ui, &rt);
    wire_quick_add_callbacks(&ui, &rt);
    wire_detail_navigation_and_save(&ui, &rt);
    wire_detail_subtasks(&ui, &rt);
    wire_detail_delete(&ui, &rt);
    wire_settings_callbacks(&ui, &rt);

    // Winit 0.30 creates the Win32 HWND inside the running event loop; attach once the loop starts.
    let init_ui = ui.as_weak();
    let init_rt = Rc::clone(&rt);
    slint::Timer::single_shot(std::time::Duration::from_millis(80), move || {
        if let Some(w) = init_ui.upgrade() {
            attach_platform_window(&w, &init_rt);
            if start_quick_add {
                w.invoke_focus_quick_add();
            }
        }
    });

    slint::run_event_loop_until_quit()
        .map_err(|err| anyhow::anyhow!("Slint event loop failed: {err}"))?;
    Ok(())
}

fn persist_current_window_bounds(rt: &BridgeRuntime) {
    let Some(hwnd) = *rt.hwnd.borrow() else {
        return;
    };
    if let Some(bounds) = platform::get_window_bounds(hwnd) {
        let mut st = rt.state.borrow_mut();
        st.config.window_x = Some(bounds.x);
        st.config.window_y = Some(bounds.y);
        st.config.window_width = bounds.width;
        st.config.window_height = bounds.height;
        drop(st);
        queue_save_config(rt);
    }
}

type ReloadHandler = Box<dyn Fn(Option<ResolvedWorkspace>, TasksFileSnapshot)>;
thread_local! {
    static UI_RELOAD_HANDLER: RefCell<Option<ReloadHandler>> = const { RefCell::new(None) };
}

fn dispatch_ui_reload(maybe_ws: Option<ResolvedWorkspace>, snap: TasksFileSnapshot) {
    UI_RELOAD_HANDLER.with(|cell| {
        if let Some(handler) = cell.borrow().as_ref() {
            handler(maybe_ws, snap);
        }
    });
}

fn setup_tray(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let (locale, startup) = {
        let st = rt.state.borrow();
        (st.config.locale, st.config.run_on_startup)
    };
    let ui_weak = ui.as_weak();

    let tray = WidgetTray::new(locale, startup, move |action| {
        let ui_c = ui_weak.clone();
        let _ = slint::invoke_from_event_loop(move || match action {
            TrayAction::ToggleShow => {
                if let Some(hwnd) = platform::find_widget_window_handle() {
                    if platform::is_window_visible(hwnd) {
                        platform::hide_window(hwnd);
                    } else {
                        platform::show_and_focus_window(hwnd);
                    }
                }
            }
            TrayAction::QuickAdd => {
                if let Some(hwnd) = platform::find_widget_window_handle() {
                    platform::show_and_focus_window(hwnd);
                }
                if let Some(w) = ui_c.upgrade() {
                    w.invoke_focus_quick_add();
                }
            }
            TrayAction::OpenDesktopApp => {
                if let Err(err) = platform::launch_tasks_app(None) {
                    log::warn!("Tray failed opening desktop app: {err}");
                }
            }
            TrayAction::ToggleStartup => {
                if let Some(w) = ui_c.upgrade() {
                    w.invoke_settings_toggle_startup();
                }
            }
            TrayAction::Quit => {
                let _ = slint::quit_event_loop();
            }
        });
    });
    *rt.tray.borrow_mut() = tray;
}

fn wire_window_callbacks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let ui_w = ui.as_weak();
    ui.on_drag_delta(move |dx, dy| {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        let scale = w.window().scale_factor().max(1.0);
        let pos = w.window().position();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Logical pointer delta scaled to integral physical screen pixels"
        )]
        let next_pos = slint::PhysicalPosition::new(
            pos.x + (dx * scale).round() as i32,
            pos.y + (dy * scale).round() as i32,
        );
        w.window().set_position(next_pos);
    });

    let rt_c = Rc::clone(rt);
    ui.on_drag_finished(move || {
        persist_current_window_bounds(&rt_c);
    });

    let ui_w = ui.as_weak();
    ui.on_resize_drag_delta(move |dx, dy| {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        let scale = w.window().scale_factor().max(1.0);
        let cur = w.window().size();
        #[expect(
            clippy::cast_precision_loss,
            reason = "Window dimensions are small screen pixel counts well within f32 precision"
        )]
        let next_w = ((cur.width as f32 / scale) + dx).clamp(320.0, 760.0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "Window dimensions are small screen pixel counts well within f32 precision"
        )]
        let next_h = ((cur.height as f32 / scale) + dy).clamp(440.0, 1000.0);
        w.window().set_size(slint::LogicalSize::new(next_w, next_h));
    });

    let rt_c = Rc::clone(rt);
    ui.on_resize_finished(move || {
        persist_current_window_bounds(&rt_c);
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_toggle_pin(move || {
        let next_pin = {
            let mut st = rt_c.state.borrow_mut();
            st.config.always_on_top = !st.config.always_on_top;
            st.config.always_on_top
        };
        if let Some(hwnd) = *rt_c.hwnd.borrow() {
            platform::set_window_pin(hwnd, next_pin);
        }
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    ui.on_hide_widget(move || {
        persist_current_window_bounds(&rt_c);
        if let Some(hwnd) = *rt_c.hwnd.borrow() {
            platform::hide_window(hwnd);
        }
    });

    let rt_c = Rc::clone(rt);
    ui.on_open_desktop_app(move || {
        let dir = PathBuf::from(&rt_c.state.borrow().workspace.base_local_data_dir);
        if let Err(err) = platform::launch_tasks_app(Some(&dir)) {
            log::warn!("Open desktop app failed: {err}");
        }
    });
}

fn wire_navigation_callbacks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_select_mode(move |mode_idx| {
        {
            let mut st = rt_c.state.borrow_mut();
            st.config.view_mode = match mode_idx {
                1 => WidgetViewMode::Inbox,
                2 => WidgetViewMode::Overdue,
                4 => WidgetViewMode::Habits,
                _ => WidgetViewMode::Timeline,
            };
        }
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_select_project(move |pid| {
        {
            let mut st = rt_c.state.borrow_mut();
            st.config.view_mode = WidgetViewMode::Project;
            st.config.selected_project_id = Some(pid.to_string());
        }
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_prev_week(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.selected_date = st.selected_date - Days::new(7);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_next_week(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.selected_date = st.selected_date + Days::new(7);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_go_today(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.selected_date = Local::now().date_naive();
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_select_day(move |key| {
        if let Ok(parsed) = NaiveDate::parse_from_str(key.as_str(), "%Y-%m-%d") {
            rt_c.state.borrow_mut().selected_date = parsed;
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_toggle_completed_section(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.is_completed_expanded = !st.is_completed_expanded;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_task_callbacks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_toggle_task(move |task_id| {
        let now_ms = Local::now().timestamp_millis();
        let res = rt_c
            .state
            .borrow_mut()
            .toggle_task(task_id.as_str(), now_ms);
        if res.is_ok() {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_toggle_habit(move |habit_id| {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .toggle_habit(habit_id.as_str(), now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_increment_habit(move |habit_id, delta| {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .increment_habit(habit_id.as_str(), delta, now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_skip_habit(move |habit_id| {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .skip_habit(habit_id.as_str(), now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });
}

fn wire_detail_navigation_and_save(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_open_task_detail(move |task_id| {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        let task_opt = {
            let mut st = rt_c.state.borrow_mut();
            let found = st
                .snapshot
                .tasks
                .iter()
                .find(|t| t.id == task_id.as_str())
                .cloned();
            if found.is_some() {
                st.active_detail_id = Some(task_id.to_string());
                st.show_delete_confirm = false;
            }
            found
        };
        if let Some(task) = task_opt {
            let projects = active_projects(&rt_c.state.borrow().snapshot);
            populate_detail_fields(&w, &rt_c, &task, &projects);
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_go_back(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.active_detail_id = None;
            st.show_delete_confirm = false;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_cycle_project(move || {
        let projects = active_projects(&rt_c.state.borrow().snapshot);
        let next_pid = {
            let mut slot = rt_c.detail_project_id.borrow_mut();
            let current_pos = slot
                .as_deref()
                .and_then(|id| projects.iter().position(|p| p.id == id));
            let next = match current_pos {
                None => projects.first().map(|p| p.id.clone()),
                Some(i) if i + 1 < projects.len() => Some(projects[i + 1].id.clone()),
                Some(_) => None,
            };
            slot.clone_from(&next);
            next
        };
        if let Some(w) = ui_w.upgrade() {
            w.set_detail_project_label(project_label_for_id(&projects, next_pid.as_deref()).into());
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_save(move || {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        let Some(task_id) = rt_c.state.borrow().active_detail_id.clone() else {
            return;
        };
        let draft = DetailDraft {
            task_id,
            title: w.get_detail_title().to_string(),
            description: w.get_detail_desc().to_string(),
            date_str: w.get_detail_date().to_string(),
            time_str: w.get_detail_time().to_string(),
            priority: Priority::from_index(w.get_detail_priority_idx()),
            project_id: rt_c.detail_project_id.borrow().clone(),
            reminder_preset: ReminderPreset::from_index(w.get_detail_reminder_idx()),
            repeat_unit: RepeatUnit::from_index(w.get_detail_repeat_unit_idx()),
            repeat_interval: u32::try_from(w.get_detail_repeat_interval().max(1)).unwrap_or(1),
            is_lunar: w.get_detail_is_lunar(),
        };
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .save_task_detail(&draft, now_ms)
            .is_ok()
        {
            rt_c.state.borrow_mut().active_detail_id = None;
            queue_save_tasks(&rt_c);
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_detail_subtasks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_toggle_subtask(move |sid| {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .toggle_subtask(sid.as_str(), now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_delete_subtask(move |sid| {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .delete_subtask(sid.as_str(), now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_add_subtask(move || {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        let Some(parent_id) = rt_c.state.borrow().active_detail_id.clone() else {
            return;
        };
        let title = w.get_detail_new_subtask().to_string();
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .add_subtask(&parent_id, &title, now_ms)
        {
            w.set_detail_new_subtask(SharedString::default());
            queue_save_tasks(&rt_c);
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_detail_delete(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_request_delete(move || {
        rt_c.state.borrow_mut().show_delete_confirm = true;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_cancel_delete(move || {
        rt_c.state.borrow_mut().show_delete_confirm = false;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_confirm_delete_single(move || {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .delete_active_detail(false, now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_detail_confirm_delete_series(move || {
        let now_ms = Local::now().timestamp_millis();
        if rt_c
            .state
            .borrow_mut()
            .delete_active_detail(true, now_ms)
            .is_ok()
        {
            queue_save_tasks(&rt_c);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });
}

fn wire_settings_callbacks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_settings_select_theme(move |idx| {
        rt_c.state.borrow_mut().config.theme = ThemeMode::from_index(idx);
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_settings_change_opacity(move |pct| {
        let clamped = u8::try_from(pct.clamp(40, 100)).unwrap_or(88);
        rt_c.state.borrow_mut().config.opacity = clamped;
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_settings_toggle_hide_completed(move || {
        {
            let mut st = rt_c.state.borrow_mut();
            st.config.hide_completed = !st.config.hide_completed;
        }
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_settings_toggle_startup(move || {
        let target = !rt_c.state.borrow().config.run_on_startup;
        if let Err(err) = platform::set_startup_enabled(target) {
            log::warn!("Failed toggling Windows startup entry: {err}");
            return;
        }
        rt_c.state.borrow_mut().config.run_on_startup = target;
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_settings_select_locale(move |idx| {
        rt_c.state.borrow_mut().config.locale = LocaleMode::from_index(idx);
        queue_save_config(&rt_c);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}
