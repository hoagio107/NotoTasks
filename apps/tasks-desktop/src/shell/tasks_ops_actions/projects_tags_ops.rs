use crate::shell::NotoShell;
use crate::shell::tasks_state::{DatePopoverSubView, DetailPopoverKind};
use chrono::Local;
use gpui::{Context, Window};
use notoplus_domain::recurrence::{
    delete_task_with_cascade, local_ms_to_naive_date, naive_date_to_local_midnight_ms,
};
use notoplus_domain::tasks_ops::{
    TaskPatch, add_subtask_in_snapshot, create_project_in_snapshot, create_tag_in_snapshot,
    rename_subtask_in_snapshot, rename_tag_in_snapshot, reorder_tasks_by_ids,
    set_project_dates_in_snapshot, update_project_in_snapshot, update_tag_color_in_snapshot,
    update_task_in_snapshot,
};

impl NotoShell {
    pub(crate) fn begin_subtask_rename(&mut self, subtask_id: &str, cx: &mut Context<Self>) {
        if let Some(sub) = self.snapshot.tasks.iter().find(|t| t.id == subtask_id) {
            self.tasks_ui.editing_subtask_id = Some(subtask_id.to_string());
            self.tasks_ui.pending_subtask_rename_sync = Some(sub.title.clone());
            cx.notify();
        }
    }

    pub(crate) fn commit_subtask_rename(&mut self, cx: &mut Context<Self>) {
        let Some(sid) = self.tasks_ui.editing_subtask_id.take() else {
            return;
        };
        let next_title = self
            .tasks_ui
            .editing_subtask_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !next_title.is_empty() {
            let now_ms = Local::now().timestamp_millis();
            if rename_subtask_in_snapshot(&mut self.snapshot, &sid, &next_title, now_ms).is_ok() {
                self.persist_snapshot_change(cx);
                return;
            }
        }
        cx.notify();
    }

    pub(crate) fn delete_subtask(&mut self, subtask_id: &str, cx: &mut Context<Self>) {
        let now_ms = Local::now().timestamp_millis();
        if delete_task_with_cascade(&mut self.snapshot, subtask_id, false, now_ms).is_ok() {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn submit_nested_subtask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(parent_id) = self.tasks_ui.nested_subtask_parent_id.clone() else {
            return;
        };
        let title = self
            .tasks_ui
            .nested_subtask_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if title.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if add_subtask_in_snapshot(&mut self.snapshot, &parent_id, &title, now_ms).is_ok() {
            self.tasks_ui.nested_subtask_parent_id = None;
            self.tasks_ui
                .nested_subtask_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn reorder_sibling_tasks(
        &mut self,
        dragged_id: &str,
        target_id: &str,
        parent_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if dragged_id == target_id {
            return;
        }
        let mut siblings: Vec<(String, f64, i64)> = self
            .snapshot
            .tasks
            .iter()
            .filter(|t| t.parent_id.as_deref() == parent_id && !t.is_cancelled())
            .map(|t| (t.id.clone(), t.order.unwrap_or(f64::INFINITY), t.created_at))
            .collect();
        siblings.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.2.cmp(&b.2)));
        let mut sibling_ids: Vec<String> = siblings.into_iter().map(|(id, _, _)| id).collect();
        let Some(from_idx) = sibling_ids.iter().position(|id| id == dragged_id) else {
            return;
        };
        let Some(to_idx) = sibling_ids.iter().position(|id| id == target_id) else {
            return;
        };
        let moved = sibling_ids.remove(from_idx);
        let insert_idx = to_idx.min(sibling_ids.len());
        sibling_ids.insert(insert_idx, moved);
        let now_ms = Local::now().timestamp_millis();
        reorder_tasks_by_ids(&mut self.snapshot, &sibling_ids, now_ms);
        self.persist_snapshot_change(cx);
    }

    pub(crate) fn create_quick_project_and_assign(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self
            .tasks_ui
            .detail_popovers
            .quick_project_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if let Ok(pid) =
            create_project_in_snapshot(&mut self.snapshot, &name, "bg-blue-500", now_ms)
        {
            self.tasks_ui
                .detail_popovers
                .quick_project_input
                .update(cx, |s, c| s.set_value("", window, c));
            self.tasks_ui.detail_popovers.kind = DetailPopoverKind::None;
            if let Some(tid) = self.tasks_ui.selected_task_id.clone() {
                self.assign_task_project(&tid, Some(pid), cx);
            } else {
                self.persist_snapshot_change(cx);
            }
        }
    }

    pub(crate) fn open_create_project_modal(&mut self, cx: &mut Context<Self>) {
        let today = Local::now().date_naive();
        self.tasks_ui.board_ui.project_menu_id = None;
        self.tasks_ui.board_ui.creating_project = true;
        self.tasks_ui.board_ui.editing_project_id = None;
        self.tasks_ui.board_ui.pending_project_edit_sync = Some(String::new());
        self.tasks_ui.board_ui.editing_project_color_hex = "#3B82F6".to_string();
        self.tasks_ui.board_ui.editing_project_icon = Some("folder".to_string());
        self.tasks_ui.board_ui.editing_project_start_date = None;
        self.tasks_ui.board_ui.editing_project_end_date = None;
        self.tasks_ui.board_ui.editing_project_cal_anchor = today;
        self.tasks_ui.board_ui.editing_project_cal_sub = DatePopoverSubView::Date;
        self.tasks_ui.board_ui.project_modal_sub_picker = None;
        cx.notify();
    }

    pub(crate) fn open_edit_project_modal(&mut self, project_id: &str, cx: &mut Context<Self>) {
        let Some(proj) = self.snapshot.projects.iter().find(|p| p.id == project_id) else {
            return;
        };
        let today = Local::now().date_naive();
        let start_d = proj.start_date.map(local_ms_to_naive_date);
        let end_d = proj.end_date.map(local_ms_to_naive_date);
        self.tasks_ui.board_ui.project_menu_id = None;
        self.tasks_ui.board_ui.creating_project = false;
        self.tasks_ui.board_ui.editing_project_id = Some(proj.id.clone());
        self.tasks_ui.board_ui.pending_project_edit_sync = Some(proj.name.clone());
        self.tasks_ui.board_ui.editing_project_color_hex = proj
            .color
            .clone()
            .filter(|c| c.starts_with('#'))
            .unwrap_or_else(|| "#3B82F6".to_string());
        self.tasks_ui
            .board_ui
            .editing_project_icon
            .clone_from(&proj.icon);
        self.tasks_ui.board_ui.editing_project_start_date = start_d;
        self.tasks_ui.board_ui.editing_project_end_date = end_d;
        self.tasks_ui.board_ui.editing_project_cal_anchor = start_d.or(end_d).unwrap_or(today);
        self.tasks_ui.board_ui.editing_project_cal_sub = DatePopoverSubView::Date;
        self.tasks_ui.board_ui.project_modal_sub_picker = None;
        cx.notify();
    }

    pub(crate) fn commit_edit_project(&mut self, cx: &mut Context<Self>) {
        let is_creating = self.tasks_ui.board_ui.creating_project;
        let editing_id = self.tasks_ui.board_ui.editing_project_id.take();
        self.tasks_ui.board_ui.creating_project = false;
        if !is_creating && editing_id.is_none() {
            return;
        }
        let name = self
            .tasks_ui
            .board_ui
            .editing_project_name_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if name.is_empty() {
            cx.notify();
            return;
        }
        let color_hex = self.tasks_ui.board_ui.editing_project_color_hex.clone();
        let icon = self.tasks_ui.board_ui.editing_project_icon.clone();
        let start_ms = self
            .tasks_ui
            .board_ui
            .editing_project_start_date
            .map(naive_date_to_local_midnight_ms);
        let end_ms = self
            .tasks_ui
            .board_ui
            .editing_project_end_date
            .map(naive_date_to_local_midnight_ms);
        let now_ms = Local::now().timestamp_millis();
        if is_creating {
            if let Ok(new_pid) =
                create_project_in_snapshot(&mut self.snapshot, &name, &color_hex, now_ms)
            {
                let _ = update_project_in_snapshot(
                    &mut self.snapshot,
                    &new_pid,
                    &name,
                    &color_hex,
                    icon.as_deref(),
                    now_ms,
                );
                let _ = set_project_dates_in_snapshot(
                    &mut self.snapshot,
                    &new_pid,
                    start_ms,
                    end_ms,
                    now_ms,
                );
                self.tasks_ui.selected_project_id = Some(new_pid);
                self.tasks_ui.board_ui.show_archived = false;
                self.persist_snapshot_change(cx);
                return;
            }
        } else if let Some(pid) = editing_id
            && update_project_in_snapshot(
                &mut self.snapshot,
                &pid,
                &name,
                &color_hex,
                icon.as_deref(),
                now_ms,
            )
            .is_ok()
        {
            let _ =
                set_project_dates_in_snapshot(&mut self.snapshot, &pid, start_ms, end_ms, now_ms);
            self.persist_snapshot_change(cx);
            return;
        }
        cx.notify();
    }

    pub(crate) fn set_task_tags(
        &mut self,
        task_id: &str,
        tags: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let now_ms = Local::now().timestamp_millis();
        if update_task_in_snapshot(
            &mut self.snapshot,
            task_id,
            TaskPatch {
                tags: Some(tags),
                ..TaskPatch::default()
            },
            now_ms,
        )
        .is_ok()
        {
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn open_edit_global_tag_modal(
        &mut self,
        tag_name: Option<&str>,
        current_color: &str,
        cx: &mut Context<Self>,
    ) {
        self.tasks_ui.edit_tag_modal_open = true;
        self.tasks_ui.edit_tag_color_picker_open = false;
        self.tasks_ui.renaming_tag = tag_name.map(str::to_string);
        self.tasks_ui.pending_tag_rename_sync = Some(tag_name.unwrap_or("").to_string());
        self.tasks_ui.edit_tag_color_hex = if current_color.starts_with('#') {
            current_color.to_string()
        } else {
            "#3B82F6".to_string()
        };
        cx.notify();
    }

    pub(crate) fn commit_edit_global_tag_modal(&mut self, cx: &mut Context<Self>) {
        let new_name = self
            .tasks_ui
            .tag_rename_input
            .read(cx)
            .value()
            .trim()
            .trim_start_matches('#')
            .to_string();
        if new_name.is_empty() {
            cx.notify();
            return;
        }
        let color_hex = self.tasks_ui.edit_tag_color_hex.clone();
        let old_name = self.tasks_ui.renaming_tag.take();
        self.tasks_ui.edit_tag_modal_open = false;
        self.tasks_ui.edit_tag_color_picker_open = false;
        let now_ms = Local::now().timestamp_millis();
        if let Some(old) = old_name {
            if old != new_name {
                let _ = rename_tag_in_snapshot(&mut self.snapshot, &old, &new_name, now_ms);
            }
            let _ = update_tag_color_in_snapshot(&mut self.snapshot, &new_name, &color_hex, now_ms);
        } else {
            let _ = create_tag_in_snapshot(&mut self.snapshot, &new_name, &color_hex, now_ms);
        }
        self.persist_snapshot_change(cx);
    }

    pub(crate) fn toggle_bulk_task_selection(&mut self, task_id: &str, cx: &mut Context<Self>) {
        if !self.tasks_ui.selected_task_ids.insert(task_id.to_string()) {
            self.tasks_ui.selected_task_ids.remove(task_id);
        }
        cx.notify();
    }

    pub(crate) fn bulk_move_selected_to_project(
        &mut self,
        project_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let ids: Vec<String> = self.tasks_ui.selected_task_ids.iter().cloned().collect();
        let now_ms = Local::now().timestamp_millis();
        let owned_pid = project_id.map(str::to_string);
        for tid in ids {
            let _ = update_task_in_snapshot(
                &mut self.snapshot,
                &tid,
                TaskPatch {
                    project_id: Some(owned_pid.clone()),
                    ..TaskPatch::default()
                },
                now_ms,
            );
        }
        self.tasks_ui.selected_task_ids.clear();
        self.tasks_ui.is_selecting_mode = false;
        self.tasks_ui.show_bulk_move_popover = false;
        self.persist_snapshot_change(cx);
    }

    pub(crate) fn bulk_delete_selected_tasks(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.tasks_ui.selected_task_ids.iter().cloned().collect();
        let now_ms = Local::now().timestamp_millis();
        for tid in ids {
            let _ = delete_task_with_cascade(&mut self.snapshot, &tid, false, now_ms);
        }
        self.tasks_ui.selected_task_ids.clear();
        self.tasks_ui.is_selecting_mode = false;
        self.tasks_ui.bulk_delete_confirm = false;
        self.tasks_ui.selected_task_id = None;
        self.persist_snapshot_change(cx);
    }
}
