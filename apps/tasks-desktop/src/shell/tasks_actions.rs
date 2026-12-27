use crate::shell::NotoShell;
use crate::shell::sidebar::NavSection;
use crate::shell::tasks_state::{DeleteConfirmState, DetailFormDraft};
use chrono::{Datelike, Days, Local, NaiveDate, NaiveTime};
use gpui::{Context, Window};
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{DesktopPrefs, Priority, TasksFileSnapshot, ThemeMode};
use notoplus_domain::nlp_parser::{KnownProjectRef, ParsedNaturalTask};
use notoplus_domain::recurrence::{
    has_explicit_time, local_hh_mm, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
    toggle_task_completion,
};
use notoplus_domain::tasks_ops::{
    MatrixQuadrant, NewTaskInput, TaskPatch, add_subtask_in_snapshot,
    apply_matrix_drop_in_snapshot, create_project_in_snapshot, create_section_in_snapshot,
    create_tag_in_snapshot, create_task_in_snapshot, delete_project_in_snapshot,
    delete_section_in_snapshot, delete_tag_in_snapshot, duplicate_task_in_snapshot,
    empty_trash_in_snapshot, move_task_to_section_in_snapshot, parse_task_description_display,
    purge_task_permanently_in_snapshot, rename_section_in_snapshot, rename_tag_in_snapshot,
    restore_task_from_trash_in_snapshot, soft_delete_task_in_snapshot,
    toggle_archive_project_in_snapshot, update_task_in_snapshot,
};
use notoplus_platform::play_completion_chime;
use notoplus_storage::{
    WorkspaceManifestInput, WorkspaceWatcher, load_desktop_prefs, load_tasks_snapshot,
    write_active_workspace_manifest,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub(crate) fn build_draft_for_task(
    snapshot: &TasksFileSnapshot,
    task_id: &str,
) -> Option<DetailFormDraft> {
    let t = snapshot.tasks.iter().find(|t| t.id == task_id)?;
    let sched_ms = t.scheduled_date.or(t.due_date);
    let date_ymd =
        sched_ms.map_or_default(|ms| local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string());
    let due_ymd = t
        .due_date
        .or(sched_ms)
        .map_or_default(|ms| local_ms_to_naive_date(ms).format("%Y-%m-%d").to_string());
    let time_hhmm = match sched_ms {
        Some(ms) if t.has_time.unwrap_or(false) || has_explicit_time(ms) => {
            let (h, m) = local_hh_mm(ms);
            format!("{h:02}:{m:02}")
        }
        _ => String::new(),
    };
    let desc = t
        .description
        .as_deref()
        .map_or_default(parse_task_description_display);
    Some(DetailFormDraft {
        title: t.title.clone(),
        desc,
        date_ymd,
        due_ymd,
        time_hhmm,
    })
}

enum ScheduleParseError {
    InvalidDate,
    InvalidTime,
}

pub(crate) fn shift_naive_month(date: NaiveDate, delta_months: i32) -> NaiveDate {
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

fn resolve_preserved_due_ms(
    sched_ms: Option<i64>,
    existing_due: Option<i64>,
    multi_day_mode: bool,
    due_date_str: &str,
    time_str: &str,
) -> Option<i64> {
    let start_ms = sched_ms?;
    let start_day = local_ms_to_naive_date(start_ms);
    if multi_day_mode && let Ok((Some(parsed_due), _)) = resolve_schedule_ms(due_date_str, time_str)
    {
        return Some(if local_ms_to_naive_date(parsed_due) < start_day {
            start_ms
        } else {
            parsed_due
        });
    }
    if let Some(prev_due) = existing_due
        && local_ms_to_naive_date(prev_due) > start_day
    {
        return Some(prev_due);
    }
    Some(start_ms)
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

pub(crate) fn collect_known_project_refs(snapshot: &TasksFileSnapshot) -> Vec<KnownProjectRef> {
    snapshot
        .projects
        .iter()
        .filter(|pr| pr.status.as_deref() != Some("archived"))
        .map(|pr| KnownProjectRef {
            id: pr.id.clone(),
            name: pr.name.clone(),
        })
        .collect()
}

pub(crate) fn resolve_nlp_project_id(
    snapshot: &mut TasksFileSnapshot,
    parsed: &ParsedNaturalTask,
    now_ms: i64,
) -> Option<String> {
    if let Some(pid) = parsed.project_id.clone() {
        return Some(pid);
    }
    if parsed.is_new_project
        && let Some(ref name) = parsed.project_name
    {
        return create_project_in_snapshot(snapshot, name, "#6366F1", now_ms).ok();
    }
    None
}

impl NotoShell {
    pub(crate) fn persist_snapshot_change(&mut self, cx: &mut Context<Self>) {
        if let Some(err) = self.corrupt_tasks_load_error.as_ref() {
            log::error!("Refusing to overwrite corrupt tasks.json: {err}");
            self.set_status_error(format!(
                "Read-only protection (tasks.json load error): {err}"
            ));
            cx.notify();
            return;
        }
        let _ = self.dirty_tracker.mark_dirty();
        self.refresh_view_cache();
        self.tasks_ui.delete_confirm = DeleteConfirmState::None;

        let vault_dir = self.active_vault_path();
        let tasks_path = vault_dir.join("task").join("tasks.json");
        let snapshot = self.snapshot.clone();
        let writer = self.tasks_writer.clone();
        let write_seq = writer.next_sequence();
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
                    let wrote = writer.write_if_latest(
                        write_seq,
                        &tasks_path,
                        &snapshot,
                        watcher_opt.as_deref(),
                    )?;
                    if !wrote {
                        return Ok::<(), notoplus_storage::StorageError>(());
                    }
                    let (acc_id, acc_name) =
                        acc.as_ref().map_or(("local-nototasks", "NotoTasks"), |a| {
                            (a.google_sub.as_str(), a.name.as_str())
                        });
                    let _ = write_active_workspace_manifest(&WorkspaceManifestInput {
                        widget_root: widget_root.as_deref(),
                        account_id: acc_id,
                        account_name: acc_name,
                        vault_dir: &vault_dir,
                        theme,
                        locale,
                        now_ms,
                    });
                    Ok::<(), notoplus_storage::StorageError>(())
                })
                .await;
            if let Err(err) = res {
                let _ = this.update(async_cx, |shell, inner_cx| {
                    shell.set_status_error(err.to_string());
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
        if let Some(prev_stop) = self.tasks_ui.tasks_watcher_stop.take() {
            prev_stop.store(true, Ordering::Release);
        }
        let tasks_path = vault_dir.join("task").join("tasks.json");
        let change_seq = Arc::new(AtomicU64::new(0));
        let change_seq_cb = Arc::clone(&change_seq);
        let Ok(watcher) = WorkspaceWatcher::watch_vault_tasks(&tasks_path, move || {
            change_seq_cb.fetch_add(1, Ordering::Release);
        }) else {
            self.tasks_ui.tasks_watcher = None;
            return;
        };
        let stop_flag = Arc::new(AtomicBool::new(false));
        self.tasks_ui.tasks_watcher = Some(Arc::new(watcher));
        self.tasks_ui.tasks_watcher_stop = Some(Arc::clone(&stop_flag));

        cx.spawn(async move |this, async_cx| {
            let mut seen_seq = 0_u64;
            loop {
                async_cx
                    .background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
                if stop_flag.load(Ordering::Acquire) {
                    break;
                }
                let latest_seq = change_seq.load(Ordering::Acquire);
                if latest_seq == seen_seq {
                    if this.upgrade().is_none() {
                        break;
                    }
                    continue;
                }
                seen_seq = latest_seq;
                let path_clone = tasks_path.clone();
                let loaded = async_cx
                    .background_executor()
                    .spawn(async move { load_tasks_snapshot(&path_clone) })
                    .await;
                let next_snap = match loaded {
                    Ok(snap) => snap,
                    Err(err) => {
                        log::warn!("External tasks.json reload skipped due to load error: {err}");
                        continue;
                    }
                };
                let ok = this.update(async_cx, |shell, inner_cx| {
                    if shell.sync_state == crate::shell::SyncRunState::Syncing
                        || shell.tasks_ui.detail_dirty
                    {
                        return;
                    }
                    shell.snapshot = next_snap;
                    shell.corrupt_tasks_load_error = None;
                    let _ = shell.dirty_tracker.mark_dirty();
                    if let Some(sel_id) = shell.tasks_ui.selected_task_id.clone() {
                        if shell.snapshot.tasks.iter().any(|t| t.id == sel_id) {
                            shell.tasks_ui.pending_detail_sync =
                                build_draft_for_task(&shell.snapshot, &sel_id);
                        } else {
                            shell.tasks_ui.selected_task_id = None;
                            shell.tasks_ui.detail_dirty = false;
                        }
                    }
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

    pub(crate) fn start_prefs_file_watcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev_stop) = self.tasks_ui.prefs_watcher_stop.take() {
            prev_stop.store(true, Ordering::Release);
        }
        let prefs_path = self.prefs_path.clone();
        let change_seq = Arc::new(AtomicU64::new(0));
        let change_seq_cb = Arc::clone(&change_seq);
        let Ok(watcher) = WorkspaceWatcher::watch_file(&prefs_path, move || {
            change_seq_cb.fetch_add(1, Ordering::Release);
        }) else {
            self.tasks_ui.prefs_watcher = None;
            return;
        };
        let stop_flag = Arc::new(AtomicBool::new(false));
        self.tasks_ui.prefs_watcher = Some(Arc::new(watcher));
        self.tasks_ui.prefs_watcher_stop = Some(Arc::clone(&stop_flag));

        let entity = cx.entity().downgrade();
        let stamp_slot = Arc::clone(&self.last_prefs_file_stamp);
        window
            .spawn(cx, async move |async_cx| {
                let mut seen_seq = 0_u64;
                let mut idle_ticks = 0_u64;
                loop {
                    async_cx
                        .background_executor()
                        .timer(std::time::Duration::from_millis(250))
                        .await;
                    if stop_flag.load(Ordering::Acquire) {
                        break;
                    }
                    let latest_seq = change_seq.load(Ordering::Acquire);
                    let mut should_reload = latest_seq != seen_seq;
                    if should_reload {
                        seen_seq = latest_seq;
                        idle_ticks = 0;
                    } else {
                        if entity.upgrade().is_none() {
                            break;
                        }
                        idle_ticks = idle_ticks.wrapping_add(1);
                        if !idle_ticks.is_multiple_of(4) {
                            continue;
                        }
                        let path_probe = prefs_path.clone();
                        let disk_stamp = async_cx
                            .background_executor()
                            .spawn(async move { read_file_stamp(&path_probe) })
                            .await;
                        let known_stamp = *stamp_slot.lock();
                        if disk_stamp.is_some() && disk_stamp != known_stamp {
                            should_reload = true;
                        }
                    }
                    if !should_reload {
                        continue;
                    }
                    let path_clone = prefs_path.clone();
                    let (loaded, next_stamp) = async_cx
                        .background_executor()
                        .spawn(async move {
                            let res = load_desktop_prefs(&path_clone);
                            let stamp = read_file_stamp(&path_clone);
                            (res, stamp)
                        })
                        .await;
                    let next_prefs = match loaded {
                        Ok(prefs) => prefs,
                        Err(err) => {
                            log::warn!(
                                "External desktop prefs reload skipped due to load error: {err}"
                            );
                            continue;
                        }
                    };
                    *stamp_slot.lock() = next_stamp;
                    let ok = entity.update_in(async_cx, |shell, win, inner_cx| {
                        (*shell.known_disk_prefs).clone_from(&next_prefs);
                        shell.apply_external_desktop_prefs(&next_prefs, win, inner_cx);
                    });
                    if ok.is_err() {
                        break;
                    }
                }
            })
            .detach();
    }

    pub(crate) fn apply_external_desktop_prefs(
        &mut self,
        external: &DesktopPrefs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_modal_open {
            self.pending_external_prefs = Some(external.clone());
        } else {
            self.pending_external_prefs = None;
        }
        let diff =
            reconcile_external_desktop_prefs(&mut self.prefs, external, self.settings_modal_open);
        if !diff.any() {
            return;
        }
        if diff.zoom_changed {
            let pct = crate::shell::clamp_zoom_pct(self.prefs.normalized_ui_zoom() * 100.0);
            let pct_f32 = f32::from(u16::try_from(pct).unwrap_or(100));
            self.ui_zoom_preview_pct = None;
            let slider = self.ui_zoom_slider.clone();
            slider.update(cx, |st, c| st.set_value(pct_f32, window, c));
        }
        if diff.locale_changed {
            self.locale = self.prefs.locale;
            let strings = desktop_strings_for(self.locale);
            self.tasks_ui
                .refresh_placeholders(strings, self.locale, window, cx);
            if let Some(tray) = self.desktop_tray.as_ref() {
                tray.sync_labels(self.locale, self.desktop_startup_enabled);
            }
            self.refresh_view_cache();
        }
        if diff.theme_changed {
            self.apply_active_theme(window, cx);
            self.sync_viewport_bounds(window);
        } else if diff.locale_changed {
            self.sync_widget_manifest_now();
        }
        cx.notify();
    }

    pub(crate) fn select_task(&mut self, task_id: Option<String>, cx: &mut Context<Self>) {
        if self.tasks_ui.selected_task_id != task_id {
            self.flush_detail_auto_save(cx);
        }
        self.tasks_ui.delete_confirm = DeleteConfirmState::None;
        self.tasks_ui.detail_popovers.kind = crate::shell::tasks_state::DetailPopoverKind::None;
        self.tasks_ui.detail_popovers.pending_repeat_action = None;
        self.tasks_ui.detail_popovers.repeat_edit_confirmed_for_task = None;
        self.tasks_ui.detail_popovers.reminder_error = None;
        self.tasks_ui.editing_subtask_id = None;
        self.tasks_ui.nested_subtask_parent_id = None;
        self.tasks_ui.detail_dirty = false;
        self.tasks_ui.pending_detail_sync = task_id
            .as_deref()
            .and_then(|id| build_draft_for_task(&self.snapshot, id));
        if let Some(tid) = task_id.as_deref()
            && let Some(t) = self.snapshot.tasks.iter().find(|t| t.id == tid)
        {
            self.tasks_ui.detail_popovers.cal_anchor_month = t
                .scheduled_date
                .or(t.due_date)
                .map_or_else(|| Local::now().date_naive(), local_ms_to_naive_date);
            self.tasks_ui.detail_popovers.multi_day_mode = match (t.scheduled_date, t.due_date) {
                (Some(s), Some(d)) => local_ms_to_naive_date(d) != local_ms_to_naive_date(s),
                _ => false,
            };
        }
        self.tasks_ui.selected_task_id = task_id;
        cx.notify();
    }

    pub(crate) fn flush_pending_detail_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(draft) = self.tasks_ui.pending_detail_sync.take() {
            self.tasks_ui.syncing_detail_inputs = true;
            self.tasks_ui.detail_title_input.update(cx, |s, c| {
                s.set_value(draft.title, window, c);
            });
            self.tasks_ui.detail_desc_input.update(cx, |s, c| {
                s.set_value(draft.desc, window, c);
            });
            self.tasks_ui.detail_date_input.update(cx, |s, c| {
                s.set_value(draft.date_ymd, window, c);
            });
            self.tasks_ui
                .detail_popovers
                .due_date_input
                .update(cx, |s, c| {
                    s.set_value(draft.due_ymd, window, c);
                });
            self.tasks_ui.detail_time_input.update(cx, |s, c| {
                s.set_value(draft.time_hhmm, window, c);
            });
            self.tasks_ui.pending_schedule_sync = None;
            self.tasks_ui.syncing_detail_inputs = false;
        }
        if let Some((date_ymd, due_ymd, time_hhmm)) = self.tasks_ui.pending_schedule_sync.take() {
            self.tasks_ui.syncing_detail_inputs = true;
            self.tasks_ui.detail_date_input.update(cx, |s, c| {
                s.set_value(date_ymd, window, c);
            });
            self.tasks_ui
                .detail_popovers
                .due_date_input
                .update(cx, |s, c| {
                    s.set_value(due_ymd, window, c);
                });
            self.tasks_ui.detail_time_input.update(cx, |s, c| {
                s.set_value(time_hhmm, window, c);
            });
            self.tasks_ui.syncing_detail_inputs = false;
        }
        if let Some(tag_val) = self.tasks_ui.pending_tag_rename_sync.take() {
            self.tasks_ui.tag_rename_input.update(cx, |s, c| {
                s.set_value(tag_val, window, c);
                s.focus(window, c);
            });
        }
        if let Some(sub_val) = self.tasks_ui.pending_subtask_rename_sync.take() {
            self.tasks_ui.editing_subtask_input.update(cx, |s, c| {
                s.set_value(sub_val, window, c);
                s.focus(window, c);
            });
        }
        if let Some(proj_val) = self.tasks_ui.board_ui.pending_project_edit_sync.take() {
            self.tasks_ui
                .board_ui
                .editing_project_name_input
                .update(cx, |s, c| {
                    s.set_value(proj_val, window, c);
                    s.focus(window, c);
                });
        }
    }

    pub(crate) fn toggle_task_done(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let title_label = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .map_or_else(|| "Task".to_string(), |t| t.title.clone());
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if let Ok(completed) = toggle_task_completion(&mut self.snapshot, task_id, now_ms) {
            self.undo_stack.record_before(title_label, &before);
            if completed && self.prefs.notifications.sound_enabled {
                let mode = self.toast_audio_mode();
                cx.background_executor()
                    .spawn(async move { play_completion_chime(mode) })
                    .detach();
            }
            self.persist_snapshot_change(cx);
        }
    }

    fn apply_detail_save_to_snapshot(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(task_id) = self.tasks_ui.selected_task_id.clone() else {
            return false;
        };
        let Some(existing) = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .cloned()
        else {
            return false;
        };
        let strings = desktop_strings_for(self.locale);
        let title = self
            .tasks_ui
            .detail_title_input
            .read(cx)
            .value()
            .to_string();
        if title.trim().is_empty() {
            self.set_status_error(strings.detail_empty_title);
            cx.notify();
            return false;
        }
        let desc = self.tasks_ui.detail_desc_input.read(cx).value().to_string();
        let existing_desc_display = existing
            .description
            .as_deref()
            .map_or_default(parse_task_description_display);
        let desc_patch = if desc == existing_desc_display {
            None
        } else {
            Some(Some(desc))
        };
        let date_str = self.tasks_ui.detail_date_input.read(cx).value().to_string();
        let time_str = self.tasks_ui.detail_time_input.read(cx).value().to_string();
        let (sched_ms, has_time) = match resolve_schedule_ms(&date_str, &time_str) {
            Ok(parsed) => parsed,
            Err(ScheduleParseError::InvalidDate) => {
                self.set_status_error(strings.detail_invalid_date);
                cx.notify();
                return false;
            }
            Err(ScheduleParseError::InvalidTime) => {
                self.set_status_error(strings.detail_invalid_time);
                cx.notify();
                return false;
            }
        };
        let due_ms = resolve_preserved_due_ms(
            sched_ms,
            existing.due_date,
            self.tasks_ui.detail_popovers.multi_day_mode,
            &self
                .tasks_ui
                .detail_popovers
                .due_date_input
                .read(cx)
                .value(),
            &time_str,
        );
        let now_ms = Local::now().timestamp_millis();

        match update_task_in_snapshot(
            &mut self.snapshot,
            &task_id,
            TaskPatch {
                title: Some(title),
                description: desc_patch,
                scheduled_date: Some(sched_ms),
                due_date: Some(due_ms),
                has_time: Some(has_time),
                ..TaskPatch::default()
            },
            now_ms,
        ) {
            Ok(()) => {
                self.clear_status();
                true
            }
            Err(err) => {
                self.set_status_error(err.to_string());
                cx.notify();
                false
            }
        }
    }

    pub(crate) fn save_selected_task_details(&mut self, cx: &mut Context<Self>) {
        if self.apply_detail_save_to_snapshot(cx) {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn flush_detail_auto_save_blocking(&mut self, cx: &mut Context<Self>) {
        if !self.tasks_ui.detail_dirty {
            return;
        }
        self.tasks_ui.detail_dirty = false;
        if !self.apply_detail_save_to_snapshot(cx) {
            return;
        }
        let path = self.active_vault_path().join("task").join("tasks.json");
        if self
            .tasks_writer
            .write_blocking(
                &path,
                &self.snapshot,
                self.tasks_ui.tasks_watcher.as_deref(),
            )
            .is_ok()
        {
            let _ = self.dirty_tracker.mark_dirty();
        }
    }

    pub(crate) fn set_task_priority(
        &mut self,
        task_id: &str,
        priority: Priority,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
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
            self.undo_stack.record_before("Priority", &before);
            self.persist_snapshot_change(cx);
        }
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
        let title_label = self
            .snapshot
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map_or_else(|| "Task".to_string(), |t| t.title.clone());
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if soft_delete_task_in_snapshot(&mut self.snapshot, &id, delete_series, now_ms).is_ok() {
            self.undo_stack.record_before(title_label, &before);
            self.tasks_ui.selected_task_id = None;
            self.tasks_ui.delete_confirm = DeleteConfirmState::None;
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

    pub(crate) fn assign_task_project(
        &mut self,
        task_id: &str,
        project_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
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
            self.undo_stack.record_before("Move project", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn reschedule_task_on_board(
        &mut self,
        task_id: &str,
        target_date: Option<NaiveDate>,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if notoplus_domain::tasks_ops::reschedule_task_to_date(
            &mut self.snapshot,
            task_id,
            target_date,
            now_ms,
        )
        .is_ok()
        {
            self.undo_stack.record_before("Reschedule", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn jump_to_project_board(&mut self, project_id: &str, cx: &mut Context<Self>) {
        self.select_task(None, cx);
        self.active_section = NavSection::Projects;
        self.tasks_ui.selected_project_id = Some(project_id.to_string());
        self.tasks_ui.show_toolbar_popover = false;
        self.tasks_ui.show_date_jump_popover = false;
        self.refresh_view_cache();
        cx.notify();
    }

    pub(crate) fn toggle_lunar_mode(&mut self, cx: &mut Context<Self>) {
        self.prefs.task_view_prefs.show_lunar_calendar =
            !self.prefs.task_view_prefs.show_lunar_calendar;
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn toggle_completed_visibility(&mut self, cx: &mut Context<Self>) {
        self.prefs.task_view_prefs.show_completed = !self.prefs.task_view_prefs.show_completed;
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn undo_last_change(&mut self, cx: &mut Context<Self>) {
        if let Some((label, restored)) = self.undo_stack.undo(&self.snapshot) {
            let strings = desktop_strings_for(self.locale);
            self.snapshot = restored;
            self.set_status_info(format!("{} {label}", strings.undo_toast_prefix));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn redo_last_change(&mut self, cx: &mut Context<Self>) {
        if let Some((label, restored)) = self.undo_stack.redo(&self.snapshot) {
            let strings = desktop_strings_for(self.locale);
            self.snapshot = restored;
            self.set_status_info(format!("{} {label}", strings.redo_toast_prefix));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn restore_trashed_task(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if restore_task_from_trash_in_snapshot(&mut self.snapshot, task_id, now_ms).is_ok() {
            self.undo_stack.record_before("Restore", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn purge_trashed_task(&mut self, task_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if purge_task_permanently_in_snapshot(&mut self.snapshot, task_id, now_ms).is_ok() {
            if self.tasks_ui.selected_task_id.as_deref() == Some(task_id) {
                self.tasks_ui.selected_task_id = None;
            }
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn empty_trash_all(&mut self, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        let count = empty_trash_in_snapshot(&mut self.snapshot, now_ms);
        if count > 0 {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn create_project_section(
        &mut self,
        project_id: &str,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if create_section_in_snapshot(&mut self.snapshot, project_id, name, now_ms).is_ok() {
            self.undo_stack.record_before(name, &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn rename_project_section(
        &mut self,
        section_id: &str,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if rename_section_in_snapshot(&mut self.snapshot, section_id, name, now_ms).is_ok() {
            self.undo_stack.record_before(name, &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn delete_project_section(&mut self, section_id: &str, cx: &mut Context<Self>) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if delete_section_in_snapshot(&mut self.snapshot, section_id, now_ms).is_ok() {
            self.undo_stack.record_before("Section", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn move_task_to_section(
        &mut self,
        task_id: &str,
        section_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
        let now_ms = Local::now().timestamp_millis();
        if move_task_to_section_in_snapshot(&mut self.snapshot, task_id, section_id, now_ms).is_ok()
        {
            self.undo_stack.record_before("Move section", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn move_task_to_matrix_quadrant(
        &mut self,
        task_id: &str,
        quadrant: MatrixQuadrant,
        cx: &mut Context<Self>,
    ) {
        let before = self.snapshot.clone();
        let now = Local::now();
        if apply_matrix_drop_in_snapshot(
            &mut self.snapshot,
            task_id,
            quadrant,
            now.date_naive(),
            now.timestamp_millis(),
        )
        .is_ok()
        {
            self.undo_stack.record_before("Matrix", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn reschedule_all_overdue_to_today(&mut self, cx: &mut Context<Self>) {
        let now = Local::now();
        let today = now.date_naive();
        let now_ms = now.timestamp_millis();
        let overdue_ids: Vec<String> = self
            .snapshot
            .tasks
            .iter()
            .filter(|t| notoplus_domain::filters::is_task_overdue(t, today, now_ms))
            .map(|t| t.id.clone())
            .collect();
        if overdue_ids.is_empty() {
            return;
        }
        let before = self.snapshot.clone();
        let mut changed = false;
        for tid in overdue_ids {
            if notoplus_domain::tasks_ops::reschedule_task_to_date(
                &mut self.snapshot,
                &tid,
                Some(today),
                now_ms,
            )
            .is_ok()
            {
                changed = true;
            }
        }
        if changed {
            self.undo_stack.record_before("Postpone overdue", &before);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn submit_new_section_from_input(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(pid) = self.tasks_ui.adding_section_for_project.take() else {
            return;
        };
        let name = self
            .tasks_ui
            .new_section_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            cx.notify();
        } else {
            self.create_project_section(&pid, &name, cx);
            self.tasks_ui
                .new_section_input
                .update(cx, |s, c| s.set_value("", window, c));
        }
    }

    pub(crate) fn submit_rename_section_from_input(&mut self, cx: &mut Context<Self>) {
        let Some(sid) = self.tasks_ui.renaming_section_id.take() else {
            return;
        };
        let name = self
            .tasks_ui
            .rename_section_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            cx.notify();
        } else {
            self.rename_project_section(&sid, &name, cx);
        }
    }

    pub(crate) fn submit_inline_section_task(
        &mut self,
        project_id: &str,
        section_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self
            .tasks_ui
            .inline_section_task_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if title.is_empty() {
            self.tasks_ui.inline_section_quick_add = None;
            cx.notify();
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        let before = self.snapshot.clone();
        let input = NewTaskInput {
            title: title.clone(),
            project_id: Some(project_id.to_string()),
            section_id,
            ..NewTaskInput::default()
        };
        if create_task_in_snapshot(&mut self.snapshot, input, now_ms).is_ok() {
            self.undo_stack.record_before(title, &before);
            self.tasks_ui
                .inline_section_task_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.tasks_ui.inline_section_quick_add = None;
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn shift_fern_calendar(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.tasks_ui.selected_date = match self.tasks_ui.calendar_display_mode {
            crate::shell::tasks_state::CalendarDisplayMode::Week => {
                let d = Days::new(7);
                if forward {
                    self.tasks_ui.selected_date + d
                } else {
                    self.tasks_ui.selected_date - d
                }
            }
            crate::shell::tasks_state::CalendarDisplayMode::Month => {
                shift_naive_month(self.tasks_ui.selected_date, if forward { 1 } else { -1 })
            }
            crate::shell::tasks_state::CalendarDisplayMode::Gantt => {
                let step = match self.tasks_ui.gantt_scale {
                    crate::shell::tasks_state::GanttScale::Day => 7,
                    crate::shell::tasks_state::GanttScale::Week => 14,
                };
                let d = Days::new(step);
                if forward {
                    self.tasks_ui.selected_date + d
                } else {
                    self.tasks_ui.selected_date - d
                }
            }
        };
        cx.notify();
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Tracks orthogonal external prefs change categories for targeted UI updates"
)]
pub(crate) struct ExternalPrefsDiff {
    pub(crate) focus_changed: bool,
    pub(crate) theme_changed: bool,
    pub(crate) zoom_changed: bool,
    pub(crate) locale_changed: bool,
}

impl ExternalPrefsDiff {
    #[must_use]
    pub(crate) const fn any(self) -> bool {
        self.focus_changed || self.theme_changed || self.zoom_changed || self.locale_changed
    }
}

pub(crate) fn reconcile_external_desktop_prefs(
    current: &mut DesktopPrefs,
    external: &DesktopPrefs,
    defer_appearance_and_locale: bool,
) -> ExternalPrefsDiff {
    let mut diff = ExternalPrefsDiff::default();

    let mut next_sessions = external.focus_sessions.clone();
    next_sessions.sort_by(|a, b| {
        (a.started_at_ms, a.ended_at_ms, &a.id).cmp(&(b.started_at_ms, b.ended_at_ms, &b.id))
    });
    if current.focus_sessions != next_sessions {
        current.focus_sessions = next_sessions;
        diff.focus_changed = true;
    }
    if current.focus_presets != external.focus_presets {
        current.focus_presets.clone_from(&external.focus_presets);
        diff.focus_changed = true;
    }
    if current.focus_daily_goal_minutes != external.focus_daily_goal_minutes {
        current.focus_daily_goal_minutes = external.focus_daily_goal_minutes;
        diff.focus_changed = true;
    }

    if defer_appearance_and_locale {
        return diff;
    }

    if current.theme_mode != external.theme_mode
        || current.theme_preset != external.theme_preset
        || current.dark_shade != external.dark_shade
        || current.accent_color != external.accent_color
        || current.follow_system_theme != external.follow_system_theme
        || current.window_material != external.window_material
    {
        current.theme_mode = external.theme_mode;
        current.theme_preset = external.theme_preset;
        current.dark_shade = external.dark_shade;
        current.accent_color = external.accent_color;
        current.follow_system_theme = external.follow_system_theme;
        current.window_material = external.window_material;
        diff.theme_changed = true;
    }

    let cur_zoom = current.normalized_ui_zoom();
    let next_zoom = external.normalized_ui_zoom();
    if (cur_zoom - next_zoom).abs() > 0.001 {
        current.ui_zoom = next_zoom;
        diff.zoom_changed = true;
        diff.theme_changed = true;
    }

    if current.locale != external.locale || current.date_format != external.date_format {
        current.locale = external.locale;
        current.date_format = external.date_format;
        diff.locale_changed = true;
    }

    diff
}

#[must_use]
pub(crate) fn read_file_stamp(path: &std::path::Path) -> Option<(std::time::SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    Some((modified, meta.len()))
}

#[must_use]
pub(crate) fn has_appearance_or_locale_diff(a: &DesktopPrefs, b: &DesktopPrefs) -> bool {
    a.theme_mode != b.theme_mode
        || a.theme_preset != b.theme_preset
        || a.dark_shade != b.dark_shade
        || a.accent_color != b.accent_color
        || a.follow_system_theme != b.follow_system_theme
        || a.window_material != b.window_material
        || (a.normalized_ui_zoom() - b.normalized_ui_zoom()).abs() > 0.001
        || a.locale != b.locale
        || a.date_format != b.date_format
}

/// Restores `draft_snapshot` when cancelling the Settings modal while preserving live non-settings
/// state (Focus sessions/presets/goal, fired reminders, daily digest date) and immediately
/// replaying any external theme/zoom/locale changes deferred while the modal was open.
pub(crate) fn restore_cancelled_settings_prefs(
    current: &mut DesktopPrefs,
    draft_snapshot: DesktopPrefs,
    pending_external: Option<&DesktopPrefs>,
) -> ExternalPrefsDiff {
    let live_focus_sessions = std::mem::take(&mut current.focus_sessions);
    let live_focus_presets = std::mem::take(&mut current.focus_presets);
    let live_focus_goal = current.focus_daily_goal_minutes;
    let live_fired_due = std::mem::take(&mut current.fired_due_keys);
    let live_digest_date = current.last_daily_digest_date.take();

    *current = draft_snapshot;
    current.focus_sessions = live_focus_sessions;
    current.focus_presets = live_focus_presets;
    current.focus_daily_goal_minutes = live_focus_goal;
    current.fired_due_keys = live_fired_due;
    current.last_daily_digest_date = live_digest_date;

    if let Some(external) = pending_external {
        reconcile_external_desktop_prefs(current, external, false)
    } else {
        ExternalPrefsDiff::default()
    }
}

#[cfg(test)]
mod focus_watcher_tests {
    use super::{reconcile_external_desktop_prefs, restore_cancelled_settings_prefs};
    use notoplus_domain::models::{
        AccentPreset, DarkShade, DateFormatMode, DesktopPrefs, FocusSessionRecord, LocaleMode,
        ThemeMode, WindowMaterial,
    };

    fn make_session(id: &str, start: i64, mins: u32) -> FocusSessionRecord {
        FocusSessionRecord {
            id: id.to_string(),
            task_id: Some("t1".to_string()),
            label: "Focus".to_string(),
            started_at_ms: start,
            ended_at_ms: start + i64::from(mins) * 60_000,
            duration_minutes: mins,
            is_stopwatch: false,
        }
    }

    #[test]
    fn reconcile_external_desktop_prefs_syncs_additions_deletions_theme_zoom_and_locale() {
        let mut current = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            dark_shade: DarkShade::Dark,
            accent_color: AccentPreset::Blue,
            window_material: WindowMaterial::Mica,
            ui_zoom: 1.0,
            locale: LocaleMode::Vi,
            date_format: DateFormatMode::Dmy,
            focus_sessions: vec![
                make_session("s1", 100_000, 15),
                make_session("s-deleted", 150_000, 10),
            ],
            ..DesktopPrefs::default()
        };

        let external = DesktopPrefs {
            theme_mode: ThemeMode::Light,
            dark_shade: DarkShade::Gray,
            accent_color: AccentPreset::Purple,
            window_material: WindowMaterial::Solid,
            ui_zoom: 1.25,
            locale: LocaleMode::En,
            date_format: DateFormatMode::Mdy,
            focus_daily_goal_minutes: 180,
            // s-deleted removed externally, s2 added out of order
            focus_sessions: vec![
                make_session("s2", 200_000, 25),
                make_session("s1", 100_000, 15),
            ],
            ..DesktopPrefs::default()
        };

        let diff = reconcile_external_desktop_prefs(&mut current, &external, false);
        assert!(diff.any());
        assert!(diff.focus_changed);
        assert!(diff.theme_changed);
        assert!(diff.zoom_changed);
        assert!(diff.locale_changed);
        assert_eq!(current.focus_sessions.len(), 2);
        assert_eq!(current.focus_sessions[0].id, "s1");
        assert_eq!(current.focus_sessions[1].id, "s2");
        assert_eq!(current.focus_daily_goal_minutes, 180);
        assert_eq!(current.theme_mode, ThemeMode::Light);
        assert_eq!(current.accent_color, AccentPreset::Purple);
        assert_eq!(current.window_material, WindowMaterial::Solid);
        assert!((current.ui_zoom - 1.25).abs() < 0.001);
        assert_eq!(current.locale, LocaleMode::En);
        assert_eq!(current.date_format, DateFormatMode::Mdy);

        // Second reconciliation with identical external snapshot is a no-op.
        let second = reconcile_external_desktop_prefs(&mut current, &external, false);
        assert!(!second.any());
    }

    #[test]
    fn reconcile_external_desktop_prefs_defers_theme_and_locale_while_settings_modal_open() {
        let mut current = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            locale: LocaleMode::Vi,
            ui_zoom: 1.0,
            focus_sessions: vec![make_session("s1", 100_000, 25)],
            ..DesktopPrefs::default()
        };
        let external = DesktopPrefs {
            theme_mode: ThemeMode::Light,
            locale: LocaleMode::En,
            ui_zoom: 1.5,
            focus_sessions: vec![],
            ..DesktopPrefs::default()
        };

        let diff = reconcile_external_desktop_prefs(&mut current, &external, true);
        assert!(diff.focus_changed);
        assert!(!diff.theme_changed);
        assert!(!diff.zoom_changed);
        assert!(!diff.locale_changed);
        assert_eq!(current.focus_sessions, Vec::new());
        assert_eq!(current.theme_mode, ThemeMode::Dark);
        assert_eq!(current.locale, LocaleMode::Vi);
        assert!((current.ui_zoom - 1.0).abs() < 0.001);
    }

    #[test]
    fn restore_cancelled_settings_prefs_replays_deferred_external_theme_and_keeps_live_focus() {
        let draft_snapshot = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            accent_color: AccentPreset::Blue,
            ui_zoom: 1.0,
            locale: LocaleMode::Vi,
            focus_sessions: vec![make_session("s-old", 100_000, 15)],
            ..DesktopPrefs::default()
        };

        // User previewed Orange accent inside modal while Smooth added s-smooth externally
        let mut current = DesktopPrefs {
            theme_mode: ThemeMode::Dark,
            accent_color: AccentPreset::Orange,
            ui_zoom: 1.1,
            locale: LocaleMode::Vi,
            focus_sessions: vec![
                make_session("s-old", 100_000, 15),
                make_session("s-smooth", 200_000, 25),
            ],
            ..DesktopPrefs::default()
        };

        // External file also changed theme to Light, zoom to 1.25, locale to En while modal was open
        let pending_external = DesktopPrefs {
            theme_mode: ThemeMode::Light,
            accent_color: AccentPreset::Green,
            ui_zoom: 1.25,
            locale: LocaleMode::En,
            focus_sessions: vec![
                make_session("s-old", 100_000, 15),
                make_session("s-smooth", 200_000, 25),
            ],
            ..DesktopPrefs::default()
        };

        let diff =
            restore_cancelled_settings_prefs(&mut current, draft_snapshot, Some(&pending_external));
        assert!(diff.theme_changed);
        assert!(diff.zoom_changed);
        assert!(diff.locale_changed);
        assert_eq!(current.theme_mode, ThemeMode::Light);
        assert_eq!(current.accent_color, AccentPreset::Green);
        assert!((current.ui_zoom - 1.25).abs() < 0.001);
        assert_eq!(current.locale, LocaleMode::En);
        assert_eq!(current.focus_sessions.len(), 2);
        assert_eq!(current.focus_sessions[1].id, "s-smooth");
    }
}
