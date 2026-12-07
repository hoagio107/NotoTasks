use crate::shell::sidebar::{NavSection, TaskSubTab};
use crate::shell::tasks_state::{
    CalendarViewMode, CommandPaletteState, CompletedVisibility, DeleteConfirmState,
    DetailFormDraft, LunarDisplayMode, QuickAddSchedule,
};
use crate::shell::{NotoShell, compute_project_names};
use chrono::{Datelike, Days, Local, NaiveDate, NaiveTime};
use gpui::{Context, Window};
use notoplus_domain::filters::active_projects;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{
    ActiveWorkspaceManifest, LocaleMode, Priority, ReminderMode, ReminderRecord, RepeatConfig,
    RepeatUnit, TasksFileSnapshot, ThemeMode,
};
use notoplus_domain::recurrence::delete_task_with_cascade;
use notoplus_domain::recurrence::{
    has_explicit_time, local_hh_mm, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    toggle_task_completion,
};
use notoplus_domain::tasks_ops::{
    NewTaskInput, TaskPatch, add_subtask_in_snapshot, create_project_in_snapshot,
    create_tag_in_snapshot, create_task_in_snapshot, delete_project_in_snapshot,
    delete_tag_in_snapshot, duplicate_task_in_snapshot, rename_tag_in_snapshot,
    reschedule_task_to_date, toggle_archive_project_in_snapshot, update_task_in_snapshot,
};
use notoplus_platform::{TaskToastPayload, send_local_task_toast};
use notoplus_storage::{
    WorkspaceWatcher, atomic_write_bytes, default_local_data_root, load_tasks_snapshot,
    resolve_workspace_from_root, save_tasks_snapshot,
};
use std::sync::Arc;

fn sync_widget_manifest_file(
    widget_root: Option<&std::path::Path>,
    account_id: &str,
    account_name: &str,
    vault_dir: &std::path::Path,
    theme: ThemeMode,
    locale: LocaleMode,
    now_ms: i64,
) {
    let root = match widget_root {
        Some(dir) => dir.to_path_buf(),
        None => match default_local_data_root() {
            Ok(dir) => dir,
            Err(_) => return,
        },
    };
    let resolved = resolve_workspace_from_root(&root);
    let tasks_path = vault_dir.join("task").join("tasks.json");
    let manifest = ActiveWorkspaceManifest {
        account_id: account_id.to_string(),
        account_name: account_name.to_string(),
        workspace_dir: vault_dir.to_string_lossy().to_string(),
        tasks_path: tasks_path.to_string_lossy().to_string(),
        theme: theme.as_str().to_string(),
        locale: locale.as_str().to_string(),
        updated_at: u64::try_from(now_ms.max(0)).unwrap_or(0),
        extra: std::collections::BTreeMap::new(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&manifest) {
        let _ = atomic_write_bytes(&resolved.manifest_path, json.as_bytes());
    }
}

fn build_draft_for_task(snapshot: &TasksFileSnapshot, task_id: &str) -> Option<DetailFormDraft> {
    let t = snapshot.tasks.iter().find(|t| t.id == task_id)?;
    let sched_ms = t.scheduled_date.or(t.due_date);
    let date_ymd = sched_ms
        .map(|ms| local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let time_hhmm = match sched_ms {
        Some(ms) if t.has_time.unwrap_or(false) || has_explicit_time(ms) => {
            let (h, m) = local_hh_mm(ms);
            format!("{h:02}:{m:02}")
        }
        _ => String::new(),
    };
    Some(DetailFormDraft {
        title: t.title.clone(),
        desc: t.description.clone().unwrap_or_default(),
        date_ymd,
        time_hhmm,
    })
}

enum ScheduleParseError {
    InvalidDate,
    InvalidTime,
}

fn shift_naive_month(date: NaiveDate, delta_months: i32) -> NaiveDate {
    let total = date.year() * 12 + (i32::try_from(date.month()).unwrap_or(1) - 1) + delta_months;
    let year = total.div_euclid(12);
    let month = u32::try_from(total.rem_euclid(12) + 1).unwrap_or(1);
    let next_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    let last_day = next_first
        .and_then(|d| d.pred_opt())
        .map_or(28, |d| d.day());
    NaiveDate::from_ymd_opt(year, month, date.day().min(last_day)).unwrap_or(date)
}

fn resolve_schedule_ms(
    date_str: &str,
    time_str: &str,
) -> Result<(Option<i64>, bool), ScheduleParseError> {
    let trimmed_date = date_str.trim();
    if trimmed_date.is_empty() {
        return Ok((None, false));
    }
    let Ok(date) = NaiveDate::parse_from_str(trimmed_date, "%Y-%m-%d") else {
        return Err(ScheduleParseError::InvalidDate);
    };
    let trimmed_time = time_str.trim();
    if !trimmed_time.is_empty() {
        let Ok(t) = NaiveTime::parse_from_str(trimmed_time, "%H:%M") else {
            return Err(ScheduleParseError::InvalidTime);
        };
        let ndt = date.and_time(t);
        let ts = ndt.and_local_timezone(Local).earliest().map_or_else(
            || naive_date_to_local_midnight_ms(date),
            |d| d.timestamp_millis(),
        );
        return Ok((Some(ts), true));
    }
    Ok((Some(naive_date_to_local_midnight_ms(date)), false))
}

impl NotoShell {
    pub(crate) fn persist_snapshot_change(&mut self, cx: &mut Context<Self>) {
        let _ = self.dirty_tracker.mark_dirty();
        self.project_names = compute_project_names(&self.snapshot);
        self.refresh_view_cache();
        self.tasks_ui.delete_confirm = DeleteConfirmState::None;

        let vault_dir = self.active_vault_path();
        let tasks_path = vault_dir.join("task").join("tasks.json");
        let snapshot = self.snapshot.clone();
        let watcher_opt = self.tasks_ui.tasks_watcher.clone();
        let widget_root = (self.sandbox_mode == crate::shell::SandboxMode::IsolatedDemo)
            .then(|| self.auth_manager.data_dir().to_path_buf());
        let acc = self.active_account.clone();
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let locale = self.locale;
        let now_ms = Local::now().timestamp_millis();

        cx.spawn(async move |this, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move {
                    if let Some(w) = watcher_opt.as_ref() {
                        w.mark_self_write();
                    }
                    save_tasks_snapshot(&tasks_path, &snapshot)?;
                    if let Some(account) = acc.as_ref() {
                        sync_widget_manifest_file(
                            widget_root.as_deref(),
                            &account.google_sub,
                            &account.name,
                            &vault_dir,
                            theme,
                            locale,
                            now_ms,
                        );
                    }
                    Ok::<(), notoplus_storage::StorageError>(())
                })
                .await;
            if let Err(err) = res {
                let _ = this.update(async_cx, |shell, inner_cx| {
                    shell.status_note = Some(err.to_string());
                    inner_cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn start_tasks_file_watcher(
        &mut self,
        vault_dir: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        let tasks_path = vault_dir.join("task").join("tasks.json");
        let (tx, mut rx) = std::sync::mpsc::channel::<()>();
        let Ok(watcher) = WorkspaceWatcher::watch_vault_tasks(&tasks_path, move || {
            let _ = tx.send(());
        }) else {
            self.tasks_ui.tasks_watcher = None;
            return;
        };
        self.tasks_ui.tasks_watcher = Some(Arc::new(watcher));

        cx.spawn(async move |this, async_cx| {
            loop {
                let (received, next_rx) = async_cx
                    .background_executor()
                    .spawn(async move { (rx.recv().is_ok(), rx) })
                    .await;
                rx = next_rx;
                if !received {
                    break;
                }
                let path_clone = tasks_path.clone();
                let loaded = async_cx
                    .background_executor()
                    .spawn(async move { load_tasks_snapshot(&path_clone) })
                    .await;
                let Ok(next_snap) = loaded else {
                    continue;
                };
                let ok = this.update(async_cx, |shell, inner_cx| {
                    if shell.sync_state == crate::shell::SyncRunState::Syncing {
                        return;
                    }
                    shell.snapshot = next_snap;
                    let _ = shell.dirty_tracker.mark_dirty();
                    shell.project_names = compute_project_names(&shell.snapshot);
                    shell.project_links = crate::shell::compute_project_links(&shell.snapshot);
                    shell.refresh_view_cache();
                    inner_cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn select_task(&mut self, task_id: Option<String>, cx: &mut Context<Self>) {
        self.tasks_ui.delete_confirm = DeleteConfirmState::None;
        self.tasks_ui.show_detail_calendar_popover = false;
        self.tasks_ui.pending_detail_sync = task_id
            .as_deref()
            .and_then(|id| build_draft_for_task(&self.snapshot, id));
        self.tasks_ui.selected_task_id = task_id;
        cx.notify();
    }

    pub(crate) fn flush_pending_detail_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(draft) = self.tasks_ui.pending_detail_sync.take() {
            self.tasks_ui.detail_title_input.update(cx, |s, c| {
                s.set_value(draft.title, window, c);
            });
            self.tasks_ui.detail_desc_input.update(cx, |s, c| {
                s.set_value(draft.desc, window, c);
            });
            self.tasks_ui.detail_date_input.update(cx, |s, c| {
                s.set_value(draft.date_ymd, window, c);
            });
            self.tasks_ui.detail_time_input.update(cx, |s, c| {
                s.set_value(draft.time_hhmm, window, c);
            });
            self.tasks_ui.pending_schedule_sync = None;
        }
        if let Some((date_ymd, time_hhmm)) = self.tasks_ui.pending_schedule_sync.take() {
            self.tasks_ui.detail_date_input.update(cx, |s, c| {
                s.set_value(date_ymd, window, c);
            });
            self.tasks_ui.detail_time_input.update(cx, |s, c| {
                s.set_value(time_hhmm, window, c);
            });
        }
        if let Some(tag_val) = self.tasks_ui.pending_tag_rename_sync.take() {
            self.tasks_ui.tag_rename_input.update(cx, |s, c| {
                s.set_value(tag_val, window, c);
                s.focus(window, c);
            });
        }
    }

    pub(crate) fn submit_quick_add_task(
        &mut self,
        project_override: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self
            .tasks_ui
            .quick_add_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if title.is_empty() {
            return;
        }
        let today = Local::now().date_naive();
        let sched_date = match self.tasks_ui.quick_add_schedule {
            QuickAddSchedule::SelectedDay => Some(self.tasks_ui.selected_date),
            QuickAddSchedule::Today => Some(today),
            QuickAddSchedule::Tomorrow => Some(today + Days::new(1)),
            QuickAddSchedule::Unplanned => None,
        };
        let sched_ms = sched_date.map(naive_date_to_local_midnight_ms);
        let now_ms = Local::now().timestamp_millis();
        let proj = project_override.or_else(|| {
            if self.task_tab == TaskSubTab::Board {
                self.tasks_ui.selected_project_id.clone()
            } else {
                None
            }
        });
        if create_task_in_snapshot(
            &mut self.snapshot,
            NewTaskInput {
                title,
                scheduled_date: sched_ms,
                due_date: sched_ms,
                has_time: false,
                priority: self.tasks_ui.quick_add_priority,
                project_id: proj,
                ..NewTaskInput::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.tasks_ui.quick_add_input.update(cx, |s, c| {
                s.set_value("", window, c);
            });
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_task_done(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if toggle_task_completion(&mut self.snapshot, task_id, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn save_selected_task_details(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let strings = desktop_strings_for(self.locale);
        let title = self
            .tasks_ui
            .detail_title_input
            .read(cx)
            .value()
            .to_string();
        if title.trim().is_empty() {
            self.status_note = Some(strings.detail_empty_title.to_string());
            cx.notify();
            return;
        }
        let desc = self.tasks_ui.detail_desc_input.read(cx).value().to_string();
        let date_str = self.tasks_ui.detail_date_input.read(cx).value().to_string();
        let time_str = self.tasks_ui.detail_time_input.read(cx).value().to_string();
        let (sched_ms, has_time) = match resolve_schedule_ms(&date_str, &time_str) {
            Ok(parsed) => parsed,
            Err(ScheduleParseError::InvalidDate) => {
                self.status_note = Some(strings.detail_invalid_date.to_string());
                cx.notify();
                return;
            }
            Err(ScheduleParseError::InvalidTime) => {
                self.status_note = Some(strings.detail_invalid_time.to_string());
                cx.notify();
                return;
            }
        };
        let now_ms = Local::now().timestamp_millis();

        match update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                title: Some(title),
                description: Some(Some(desc)),
                scheduled_date: Some(sched_ms),
                due_date: Some(sched_ms),
                has_time: Some(has_time),
                ..TaskPatch::default()
            },
            now_ms,
        ) {
            Ok(()) => {
                self.status_note = None;
                self.persist_snapshot_change(cx);
            }
            Err(err) => {
                self.status_note = Some(err.to_string());
                cx.notify();
            }
        }
    }

    pub(crate) fn set_task_priority(
        &mut self,
        task_id: &str,
        priority: Priority,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            task_id,
            TaskPatch {
                priority: Some(priority),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn cycle_selected_task_project(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let projs = active_projects(&self.snapshot);
        let cur = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.project_id.clone());
        let next_proj = match cur.as_deref() {
            None => projs.first().map(|p| p.id.clone()),
            Some(pid) => projs
                .iter()
                .position(|p| p.id == pid)
                .and_then(|i| projs.get(i + 1))
                .map(|p| p.id.clone()),
        };
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                project_id: Some(next_proj),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn cycle_selected_task_repeat(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let existing_task = self.snapshot.tasks.iter().find(|t| t.id == task_id);
        let current = existing_task.and_then(|t| t.repeat_config.clone());
        let existing_sched = existing_task.and_then(|t| t.scheduled_date.or(t.due_date));
        let next_unit = match current.as_ref().map(|c| c.repeat_unit) {
            None => Some(RepeatUnit::Day),
            Some(RepeatUnit::Day) => Some(RepeatUnit::Week),
            Some(RepeatUnit::Week) => Some(RepeatUnit::Month),
            Some(RepeatUnit::Month) => Some(RepeatUnit::Year),
            Some(RepeatUnit::Year) => None,
        };
        let cal_type = current.as_ref().and_then(|c| c.calendar_type.clone());
        let start_date = current.and_then(|c| c.start_date).or(existing_sched);
        let next_cfg = next_unit.map(|repeat_unit| RepeatConfig {
            repeat_unit,
            repeat_interval: 1,
            start_date,
            selected_week_days: None,
            selected_month_days: None,
            skip_weekends: None,
            calendar_type: cal_type,
            end_mode: None,
            end_date: None,
            end_occurrences: None,
            month_repeat_mode: None,
            month_on_the_rows: None,
            year_repeat_mode: None,
            year_each_rows: None,
            year_on_the_rows: None,
            missing_day_strategy: None,
            excluded_dates: None,
            extra: std::collections::BTreeMap::new(),
        });
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                repeat_config: Some(next_cfg),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_selected_task_repeat_calendar(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(mut cfg) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.repeat_config.clone())
        else {
            return;
        };
        cfg.calendar_type = if cfg.calendar_type.as_deref() == Some("lunar") {
            Some("solar".to_string())
        } else {
            Some("lunar".to_string())
        };
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                repeat_config: Some(Some(cfg)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_selected_task_reminder(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(task) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .cloned()
        else {
            return;
        };
        let now_ms = Local::now().timestamp_millis();
        let has_rem = task.reminders.as_ref().is_some_and(|r| !r.is_empty());
        let offset_mins = if task.has_time.unwrap_or(false) {
            -15
        } else {
            540
        };
        let base_ms = task
            .scheduled_date
            .or(task.due_date)
            .unwrap_or_else(|| naive_date_to_local_midnight_ms(Local::now().date_naive()));
        let trigger_ms = base_ms + offset_mins * 60_000;
        let next_rem = if has_rem {
            None
        } else {
            Some(vec![ReminderRecord {
                id: uuid::Uuid::new_v4().to_string(),
                r#type: "once".to_string(),
                time: trigger_ms,
                reminder_mode: Some(ReminderMode::Relative),
                offset_minutes: Some(offset_mins),
                ..ReminderRecord::default()
            }])
        };
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                reminders: Some(next_rem),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn send_selected_task_toast(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.as_deref() else {
            return;
        };
        let Some(task) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .cloned()
        else {
            return;
        };
        let sent_note = desktop_strings_for(self.locale)
            .detail_toast_sent_note
            .to_string();
        cx.spawn(async move |this, async_cx| {
            let payload = TaskToastPayload {
                title: task.title,
                body: task.description.unwrap_or_default(),
                attribution: "NotoPlus".to_string(),
            };
            let res = async_cx
                .background_executor()
                .spawn(async move { send_local_task_toast(&payload) })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.status_note = Some(match res {
                    Ok(()) => sent_note,
                    Err(err) => err.to_string(),
                });
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_subtask_to_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let title = self
            .tasks_ui
            .detail_subtask_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if title.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if add_subtask_in_snapshot(&mut self.snapshot, &task_id, &title, now_ms).is_ok() {
            self.tasks_ui
                .detail_subtask_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn add_tag_to_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let raw = self
            .tasks_ui
            .detail_tag_input
            .read(cx)
            .value()
            .trim()
            .trim_start_matches('#')
            .to_string();
        if raw.is_empty() {
            return;
        }
        let Some(existing) = self.snapshot.tasks.iter().find(|t| t.id == task_id) else {
            return;
        };
        let mut tags = existing.tags.clone().unwrap_or_default();
        let raw_lower = raw.to_lowercase();
        if !tags.iter().any(|t| t.to_lowercase() == raw_lower) {
            tags.push(raw);
        }
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                tags: Some(tags),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.tasks_ui
                .detail_tag_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn remove_tag_from_selected(&mut self, tag_name: &str, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(existing) = self.snapshot.tasks.iter().find(|t| t.id == task_id) else {
            return;
        };
        let next_tags: Vec<String> = existing
            .tags
            .iter()
            .flatten()
            .filter(|t| t.to_lowercase() != tag_name.to_lowercase())
            .cloned()
            .collect();
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                tags: Some(next_tags),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn duplicate_selected_task(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let now_ms = Local::now().timestamp_millis();
        if let Ok(new_id) = duplicate_task_in_snapshot(&mut self.snapshot, &task_id, now_ms) {
            self.select_task(Some(new_id), cx);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn request_delete_selected_task(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let is_recurring = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .is_some_and(|t| t.repeat_config.is_some() || t.series_id.is_some());
        self.tasks_ui.delete_confirm = DeleteConfirmState::Pending {
            task_id,
            is_recurring,
        };
        cx.notify();
    }

    pub(crate) fn confirm_delete_task(&mut self, delete_series: bool, cx: &mut Context<Self>) {
        let DeleteConfirmState::Pending { task_id, .. } = &self.tasks_ui.delete_confirm else {
            return;
        };
        let id = task_id.clone();
        let now_ms = Local::now().timestamp_millis();
        if delete_task_with_cascade(&mut self.snapshot, &id, delete_series, now_ms).is_ok() {
            self.tasks_ui.selected_task_id = None;
            self.tasks_ui.delete_confirm = DeleteConfirmState::None;
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn reschedule_task(
        &mut self,
        task_id: &str,
        target: Option<NaiveDate>,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if reschedule_task_to_date(&mut self.snapshot, task_id, target, now_ms).is_ok() {
            if self.tasks_ui.selected_task_id.as_deref() == Some(task_id)
                && let Some(draft) = build_draft_for_task(&self.snapshot, task_id)
            {
                self.tasks_ui.pending_schedule_sync = Some((draft.date_ymd, draft.time_hhmm));
            }
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn create_project_from_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tasks_ui
            .new_project_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if let Ok(id) =
            create_project_in_snapshot(&mut self.snapshot, &name, "bg-neutral-500", now_ms)
        {
            self.tasks_ui.selected_project_id = Some(id);
            self.tasks_ui
                .new_project_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_project_archive(&mut self, project_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if toggle_archive_project_in_snapshot(&mut self.snapshot, project_id, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn delete_project(&mut self, project_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if delete_project_in_snapshot(&mut self.snapshot, project_id, now_ms).is_ok() {
            if self.tasks_ui.selected_project_id.as_deref() == Some(project_id) {
                self.tasks_ui.selected_project_id = None;
            }
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn create_tag_from_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .tasks_ui
            .new_tag_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if create_tag_in_snapshot(&mut self.snapshot, &name, "#737373", now_ms).is_ok() {
            self.tasks_ui
                .new_tag_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn delete_global_tag(&mut self, name: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        delete_tag_in_snapshot(&mut self.snapshot, name, now_ms);
        self.persist_snapshot_change(cx);
    }

    pub(crate) fn start_inline_tag_rename(&mut self, tag_name: &str, cx: &mut Context<Self>) {
        self.tasks_ui.renaming_tag = Some(tag_name.to_string());
        self.tasks_ui.pending_tag_rename_sync = Some(tag_name.to_string());
        cx.notify();
    }

    pub(crate) fn commit_inline_tag_rename(&mut self, cx: &mut Context<Self>) {
        let Some(old_name) = self.tasks_ui.renaming_tag.take() else {
            return;
        };
        let new_name = self
            .tasks_ui
            .tag_rename_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !new_name.is_empty() && new_name != old_name {
            let now_ms = Local::now().timestamp_millis();
            if rename_tag_in_snapshot(&mut self.snapshot, &old_name, &new_name, now_ms).is_ok() {
                self.persist_snapshot_change(cx);
                return;
            }
        }
        cx.notify();
    }

    pub(crate) fn cycle_selected_task_repeat_interval(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(mut cfg) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.repeat_config.clone())
        else {
            return;
        };
        cfg.repeat_interval = match cfg.repeat_interval {
            1 => 2,
            2 => 3,
            _ => 1,
        };
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                repeat_config: Some(Some(cfg)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_selected_task_skip_weekends(&mut self, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(mut cfg) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.repeat_config.clone())
        else {
            return;
        };
        cfg.skip_weekends = Some(!cfg.skip_weekends.unwrap_or(false));
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                repeat_config: Some(Some(cfg)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn toggle_selected_task_weekday(&mut self, weekday: i32, cx: &mut Context<Self>) {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return;
        };
        let Some(mut cfg) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.repeat_config.clone())
        else {
            return;
        };
        let mut days = cfg.selected_week_days.unwrap_or_default();
        if let Some(pos) = days.iter().position(|&d| d == weekday) {
            days.remove(pos);
        } else {
            days.push(weekday);
            days.sort_unstable();
        }
        cfg.selected_week_days = (!days.is_empty()).then_some(days);
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                repeat_config: Some(Some(cfg)),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn assign_task_project(
        &mut self,
        task_id: &str,
        project_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            task_id,
            TaskPatch {
                project_id: Some(project_id),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn jump_to_project_board(&mut self, project_id: &str, cx: &mut Context<Self>) {
        self.active_section = NavSection::Tasks;
        self.task_tab = TaskSubTab::Board;
        self.tasks_ui.selected_project_id = Some(project_id.to_string());
        self.tasks_ui.selected_task_id = None;
        self.refresh_view_cache();
        cx.notify();
    }

    pub(crate) fn toggle_calendar_mode(&mut self, cx: &mut Context<Self>) {
        self.tasks_ui.calendar_mode = match self.tasks_ui.calendar_mode {
            CalendarViewMode::WeekStrip => CalendarViewMode::MonthGrid,
            CalendarViewMode::MonthGrid => CalendarViewMode::WeekStrip,
        };
        cx.notify();
    }

    pub(crate) fn toggle_lunar_mode(&mut self, cx: &mut Context<Self>) {
        self.tasks_ui.lunar_mode = match self.tasks_ui.lunar_mode {
            LunarDisplayMode::Show => LunarDisplayMode::Hide,
            LunarDisplayMode::Hide => LunarDisplayMode::Show,
        };
        cx.notify();
    }

    pub(crate) fn toggle_completed_visibility(&mut self, cx: &mut Context<Self>) {
        self.tasks_ui.completed_visibility = match self.tasks_ui.completed_visibility {
            CompletedVisibility::Hide => CompletedVisibility::Show,
            CompletedVisibility::Show => CompletedVisibility::Hide,
        };
        self.refresh_view_cache();
        cx.notify();
    }

    pub(crate) fn shift_calendar_period(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.tasks_ui.selected_date = match self.tasks_ui.calendar_mode {
            CalendarViewMode::WeekStrip => {
                let d = Days::new(7);
                if forward {
                    self.tasks_ui.selected_date + d
                } else {
                    self.tasks_ui.selected_date - d
                }
            }
            CalendarViewMode::MonthGrid => {
                shift_naive_month(self.tasks_ui.selected_date, if forward { 1 } else { -1 })
            }
        };
        self.refresh_view_cache();
        cx.notify();
    }

    pub(crate) fn toggle_command_palette(&mut self, cx: &mut Context<Self>) {
        self.tasks_ui.command_palette = match self.tasks_ui.command_palette {
            CommandPaletteState::Closed => CommandPaletteState::Open,
            CommandPaletteState::Open => CommandPaletteState::Closed,
        };
        cx.notify();
    }

    pub(crate) fn jump_to_section(&mut self, section: NavSection, cx: &mut Context<Self>) {
        self.active_section = section;
        self.tasks_ui.command_palette = CommandPaletteState::Closed;
        cx.notify();
    }
}
