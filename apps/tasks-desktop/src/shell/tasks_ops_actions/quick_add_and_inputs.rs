use super::{combine_date_time_ms, parse_naive_date_opt};
use crate::shell::NotoShell;
use crate::shell::sidebar::{NavSection, TaskSubTab};
use crate::shell::tasks_actions::{collect_known_project_refs, resolve_nlp_project_id};
use crate::shell::tasks_state::{
    DatePopoverSubView, DurationUnit, QuickAddSubtaskDraft, TasksUiState,
};
use chrono::{Days, Local, NaiveTime};
use gpui::{Context, Focusable as _, Subscription, Window};
use gpui_component::input::InputEvent;
use notoplus_domain::models::{Priority, ReminderMode, ReminderRecord, TaskSortOption};
use notoplus_domain::nlp_parser::parse_natural_task_command;
use notoplus_domain::recurrence::{compute_reminder_timestamp, local_ms_to_naive_date};
use notoplus_domain::tasks_ops::{NewTaskInput, add_subtask_in_snapshot, create_task_in_snapshot};
use std::collections::HashMap;

impl NotoShell {
    pub(crate) fn open_quick_add_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_blank = self
            .tasks_ui
            .quick_add_input
            .read(cx)
            .value()
            .trim()
            .is_empty()
            && self.tasks_ui.quick_add_rich.tags.is_empty()
            && self.tasks_ui.quick_add_rich.subtask_items.is_empty()
            && self.tasks_ui.quick_add_rich.date_val.is_none();
        let active_section = self.active_section;
        let task_tab = self.task_tab;
        let selected_date = self.tasks_ui.selected_date;
        let selected_project_id = self.tasks_ui.selected_project_id.clone();
        let selected_tag_filter = self.tasks_ui.selected_tag_filter.clone();
        let qr = &mut self.tasks_ui.quick_add_rich;
        if is_blank {
            qr.date_val = match active_section {
                NavSection::Calendar => Some(selected_date),
                NavSection::Projects => None,
                NavSection::Tasks => match task_tab {
                    TaskSubTab::Inbox | TaskSubTab::All | TaskSubTab::TagFilter => None,
                    TaskSubTab::Tomorrow => Some(Local::now().date_naive() + Days::new(1)),
                    TaskSubTab::Today | TaskSubTab::Next7Days => Some(selected_date),
                    _ => Some(Local::now().date_naive()),
                },
                _ => Some(Local::now().date_naive()),
            };
            if active_section == NavSection::Projects && qr.project_id.is_none() {
                qr.project_id = selected_project_id;
            }
            if active_section == NavSection::Tasks
                && task_tab == TaskSubTab::TagFilter
                && qr.tags.is_empty()
                && let Some(tag) = selected_tag_filter
            {
                qr.tags.push(tag);
            }
        }
        qr.cal_anchor_month = qr.date_val.unwrap_or(selected_date);
        qr.date_sub_view = DatePopoverSubView::Date;
        qr.active_sub_popover = None;
        qr.modal_open = true;
        let qa = self.tasks_ui.quick_add_input.clone();
        qa.update(cx, |state, c| state.focus(window, c));
        cx.notify();
    }

    pub(crate) fn apply_quick_add_custom_duration(&mut self, cx: &mut Context<Self>) {
        let raw = self
            .tasks_ui
            .quick_add_rich
            .duration_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if let Ok(v) = raw.parse::<i64>()
            && v > 0
        {
            let mult = self
                .tasks_ui
                .quick_add_rich
                .duration_unit
                .multiplier_minutes();
            self.tasks_ui.quick_add_rich.duration_mins =
                Some(v.saturating_mul(mult).clamp(1, 525_600));
            self.tasks_ui.quick_add_rich.active_sub_popover = None;
            cx.notify();
        }
    }

    pub(crate) fn reset_rich_quick_add_state(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let qr = &mut self.tasks_ui.quick_add_rich;
        qr.modal_open = false;
        qr.active_sub_popover = None;
        qr.show_subtasks_area = false;
        qr.date_sub_view = DatePopoverSubView::Date;
        qr.cal_anchor_month = self.tasks_ui.selected_date;
        qr.date_val = None;
        qr.due_date_val = None;
        qr.multi_day = false;
        qr.time_hhmm = None;
        qr.time_selecting_minutes = false;
        qr.duration_mins = None;
        qr.duration_unit = DurationUnit::Min;
        qr.reminder_offset = None;
        qr.reminder_offsets.clear();
        qr.reminder_constant = false;
        qr.reminder_is_alarm = false;
        qr.repeat_unit = None;
        qr.repeat_config = None;
        qr.project_id = None;
        qr.project_search_query.clear();
        qr.tags.clear();
        qr.subtasks.clear();
        qr.subtask_items.clear();
        qr.nested_subtask_parent = None;
        self.tasks_ui.quick_add_priority = Priority::None;
        self.tasks_ui
            .quick_add_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.tasks_ui
            .quick_add_rich
            .desc_textarea
            .update(cx, |s, c| s.set_value("", window, c));
        self.tasks_ui
            .quick_add_rich
            .duration_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.tasks_ui
            .quick_add_rich
            .project_search_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.tasks_ui
            .quick_add_rich
            .tag_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.tasks_ui
            .quick_add_rich
            .subtask_input
            .update(cx, |s, c| s.set_value("", window, c));
    }

    pub(crate) fn push_quick_add_subtask_draft(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = self
            .tasks_ui
            .quick_add_rich
            .subtask_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if title.is_empty() {
            return;
        }
        let parent_id = self.tasks_ui.quick_add_rich.nested_subtask_parent.clone();
        self.tasks_ui
            .quick_add_rich
            .subtask_items
            .push(QuickAddSubtaskDraft {
                id: uuid::Uuid::new_v4().to_string(),
                title,
                completed: false,
                parent_id,
            });
        self.tasks_ui
            .quick_add_rich
            .subtask_input
            .update(cx, |s, c| s.set_value("", window, c));
        cx.notify();
    }

    fn flush_pending_rich_quick_add_draft_items(&mut self, cx: &Context<Self>) {
        let pending_sub = self
            .tasks_ui
            .quick_add_rich
            .subtask_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !pending_sub.is_empty() {
            let parent_id = self.tasks_ui.quick_add_rich.nested_subtask_parent.clone();
            self.tasks_ui
                .quick_add_rich
                .subtask_items
                .push(QuickAddSubtaskDraft {
                    id: uuid::Uuid::new_v4().to_string(),
                    title: pending_sub,
                    completed: false,
                    parent_id,
                });
        }
    }

    fn build_rich_quick_add_reminders(
        &self,
        sched_ms: Option<i64>,
        has_time: bool,
        nlp_reminders: Option<&[ReminderRecord]>,
    ) -> Option<Vec<ReminderRecord>> {
        let qr = &self.tasks_ui.quick_add_rich;
        if !qr.reminder_offsets.is_empty()
            && let Some(base) = sched_ms
        {
            let list = qr
                .reminder_offsets
                .iter()
                .map(|&off| ReminderRecord {
                    id: uuid::Uuid::new_v4().to_string(),
                    r#type: "once".to_string(),
                    time: compute_reminder_timestamp(base, off, has_time),
                    reminder_mode: Some(ReminderMode::Relative),
                    offset_minutes: Some(off),
                    constant: qr.reminder_constant.then_some(true),
                    is_alarm: qr.reminder_is_alarm.then_some(true),
                    snooze_minutes: qr.reminder_constant.then_some(5),
                    ..ReminderRecord::default()
                })
                .collect();
            return Some(list);
        }
        nlp_reminders
            .filter(|list| !list.is_empty())
            .map(<[ReminderRecord]>::to_vec)
    }

    fn build_rich_quick_add_input(
        &mut self,
        title: String,
        desc: String,
        now_ms: i64,
    ) -> NewTaskInput {
        let nlp = self.prefs.nlp_quick_add_enabled.then(|| {
            let known = collect_known_project_refs(&self.snapshot);
            parse_natural_task_command(&title, now_ms, &known)
        });
        let final_title = nlp
            .as_ref()
            .filter(|p| !p.title.trim().is_empty())
            .map_or(title, |p| p.title.clone());
        let parsed_time = self
            .tasks_ui
            .quick_add_rich
            .time_hhmm
            .and_then(|(h, m)| NaiveTime::from_hms_opt(h, m, 0));
        let (sched_ms, due_ms, has_time) =
            if let Some(start_d) = self.tasks_ui.quick_add_rich.date_val {
                let s_ms = combine_date_time_ms(start_d, parsed_time);
                let end_d = self
                    .tasks_ui
                    .quick_add_rich
                    .due_date_val
                    .filter(|&e| self.tasks_ui.quick_add_rich.multi_day && e >= start_d)
                    .unwrap_or(start_d);
                let e_ms = combine_date_time_ms(end_d, parsed_time);
                (Some(s_ms), Some(e_ms), parsed_time.is_some())
            } else if let Some(ref p) = nlp
                && p.scheduled_date.is_some()
            {
                (
                    p.scheduled_date,
                    p.due_date.or(p.scheduled_date),
                    p.has_time,
                )
            } else if !self.tasks_ui.quick_add_rich.reminder_offsets.is_empty() {
                let today_d = Local::now().date_naive();
                let s_ms = combine_date_time_ms(today_d, parsed_time);
                (Some(s_ms), Some(s_ms), parsed_time.is_some())
            } else {
                (None, None, false)
            };
        let proj = self.tasks_ui.quick_add_rich.project_id.clone().or_else(|| {
            nlp.as_ref()
                .and_then(|p| resolve_nlp_project_id(&mut self.snapshot, p, now_ms))
        });
        let reminders = self.build_rich_quick_add_reminders(
            sched_ms,
            has_time,
            nlp.as_ref().map(|p| p.reminders.as_slice()),
        );
        let repeat_config = self
            .tasks_ui
            .quick_add_rich
            .repeat_config
            .clone()
            .map(|mut cfg| {
                if cfg.start_date.is_none() {
                    cfg.start_date = sched_ms;
                }
                cfg
            })
            .or_else(|| nlp.as_ref().and_then(|p| p.repeat_config.clone()));
        let priority = if self.tasks_ui.quick_add_priority == Priority::None {
            nlp.as_ref().map_or(Priority::None, |p| p.priority)
        } else {
            self.tasks_ui.quick_add_priority
        };
        let mut tags = self.tasks_ui.quick_add_rich.tags.clone();
        if let Some(ref p) = nlp {
            for t in &p.tags {
                if !tags.iter().any(|ex| ex.eq_ignore_ascii_case(t)) {
                    tags.push(t.clone());
                }
            }
        }
        NewTaskInput {
            title: final_title,
            description: (!desc.is_empty()).then_some(desc),
            scheduled_date: sched_ms,
            due_date: due_ms,
            has_time,
            duration: self.tasks_ui.quick_add_rich.duration_mins,
            priority,
            project_id: proj,
            section_id: None,
            tags,
            repeat_config,
            reminders,
        }
    }

    pub(crate) fn submit_rich_quick_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        let desc = self
            .tasks_ui
            .quick_add_rich
            .desc_textarea
            .read(cx)
            .value()
            .trim()
            .to_string();
        self.flush_pending_rich_quick_add_draft_items(cx);
        let now_ms = Local::now().timestamp_millis();
        let input = self.build_rich_quick_add_input(title, desc, now_ms);
        if let Ok(new_id) = create_task_in_snapshot(&mut self.snapshot, input, now_ms) {
            let drafts: Vec<QuickAddSubtaskDraft> =
                std::mem::take(&mut self.tasks_ui.quick_add_rich.subtask_items);
            let mut id_map: HashMap<String, String> = HashMap::new();
            for item in drafts.iter().filter(|d| d.parent_id.is_none()) {
                if let Ok(real_id) =
                    add_subtask_in_snapshot(&mut self.snapshot, &new_id, &item.title, now_ms)
                {
                    if item.completed
                        && let Some(rec) = self.snapshot.tasks.iter_mut().find(|t| t.id == real_id)
                    {
                        rec.completed = true;
                        rec.completed_at = Some(now_ms);
                    }
                    id_map.insert(item.id.clone(), real_id);
                }
            }
            for item in drafts.iter().filter(|d| d.parent_id.is_some()) {
                if let Some(real_parent) = item.parent_id.as_deref().and_then(|p| id_map.get(p))
                    && let Ok(real_id) = add_subtask_in_snapshot(
                        &mut self.snapshot,
                        real_parent,
                        &item.title,
                        now_ms,
                    )
                    && item.completed
                    && let Some(rec) = self.snapshot.tasks.iter_mut().find(|t| t.id == real_id)
                {
                    rec.completed = true;
                    rec.completed_at = Some(now_ms);
                }
            }
            self.reset_rich_quick_add_state(window, cx);
            self.persist_snapshot_change(cx);
        }
    }

    pub(crate) fn cycle_sort_option(&mut self, opt: TaskSortOption, cx: &mut Context<Self>) {
        self.prefs.task_view_prefs.sort_by = opt;
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn toggle_filter_priority(&mut self, prio: Priority, cx: &mut Context<Self>) {
        let list = &mut self.prefs.task_view_prefs.filter_priorities;
        if let Some(pos) = list.iter().position(|&p| p == prio) {
            list.remove(pos);
        } else {
            list.push(prio);
        }
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn toggle_filter_project(&mut self, pid: String, cx: &mut Context<Self>) {
        let list = &mut self.prefs.task_view_prefs.filter_project_ids;
        if let Some(pos) = list.iter().position(|p| p == &pid) {
            list.remove(pos);
        } else {
            list.push(pid);
        }
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn toggle_filter_tag(&mut self, tag: String, cx: &mut Context<Self>) {
        let lower = tag.trim().trim_start_matches('#').to_lowercase();
        let list = &mut self.prefs.task_view_prefs.filter_tags;
        if let Some(pos) = list
            .iter()
            .position(|t| t.trim().trim_start_matches('#').to_lowercase() == lower)
        {
            list.remove(pos);
        } else {
            list.push(tag);
        }
        self.persist_task_view_prefs(cx);
    }

    pub(crate) fn is_task_input_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        let ui = &self.tasks_ui;
        let dp = &ui.detail_popovers;
        let qr = &ui.quick_add_rich;
        let hu = &ui.habits_ui;
        let any_input = [
            &ui.task_search_input,
            &ui.quick_add_input,
            &ui.new_project_input,
            &ui.board_filter_input,
            &ui.new_tag_input,
            &ui.tag_search_input,
            &ui.tag_rename_input,
            &ui.detail_title_input,
            &ui.detail_date_input,
            &ui.detail_time_input,
            &ui.detail_subtask_input,
            &ui.editing_subtask_input,
            &ui.nested_subtask_input,
            &ui.detail_tag_input,
            &ui.date_jump_input,
            &ui.board_ui.project_search_input,
            &ui.board_ui.editing_project_name_input,
            &ui.bulk_move_search_input,
            &dp.duration_input,
            &dp.due_date_input,
            &dp.reminder_offset_input,
            &dp.reminder_clock_input,
            &dp.repeat_interval_input,
            &dp.repeat_end_count_input,
            &dp.repeat_end_date_input,
            &dp.repeat_start_date_input,
            &dp.project_search_input,
            &dp.quick_project_input,
            &qr.desc_input,
            &qr.time_input,
            &qr.duration_input,
            &qr.project_search_input,
            &qr.tag_input,
            &qr.subtask_input,
            &hu.name_input,
            &hu.desc_input,
            &hu.target_input,
            &hu.unit_input,
            &hu.reminder_time_input,
            &hu.day_note_input,
        ]
        .iter()
        .any(|input| input.read(cx).focus_handle(cx).is_focused(window));
        any_input
            || ui
                .detail_desc_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || qr
                .desc_textarea
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }

    pub(crate) fn subscribe_milestone_b_task_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        tasks_ui: &TasksUiState,
    ) -> Vec<Subscription> {
        let mut subs = Vec::new();
        for inp in [
            &tasks_ui.detail_title_input,
            &tasks_ui.detail_date_input,
            &tasks_ui.detail_time_input,
        ] {
            subs.push(
                cx.subscribe_in(inp, window, |this, _, event, _, inner_cx| match event {
                    InputEvent::Change => this.schedule_detail_auto_save(inner_cx),
                    InputEvent::Blur => this.flush_detail_auto_save(inner_cx),
                    _ => {}
                }),
            );
        }
        subs.push(cx.subscribe_in(
            &tasks_ui.detail_desc_input,
            window,
            |this, _, event, _, inner_cx| match event {
                InputEvent::Change => this.schedule_detail_auto_save(inner_cx),
                InputEvent::Blur => this.flush_detail_auto_save(inner_cx),
                _ => {}
            },
        ));
        subs.extend(Self::subscribe_task_search_and_picker_inputs(
            window, cx, tasks_ui,
        ));
        subs.extend(Self::subscribe_task_inline_enter_inputs(
            window, cx, tasks_ui,
        ));
        subs.extend(Self::subscribe_task_popover_enter_inputs(
            window, cx, tasks_ui,
        ));
        subs
    }

    fn subscribe_task_popover_enter_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        tasks_ui: &TasksUiState,
    ) -> Vec<Subscription> {
        let dp = &tasks_ui.detail_popovers;
        vec![
            cx.subscribe_in(&dp.duration_input, window, |this, _, event, _, inner_cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.apply_custom_duration_from_input(1, inner_cx);
                }
            }),
            cx.subscribe_in(
                &dp.due_date_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        let raw = state.read(inner_cx).text().to_string();
                        if let Some(end_d) = parse_naive_date_opt(&raw) {
                            let start_d = this
                                .tasks_ui
                                .selected_task_id
                                .as_deref()
                                .and_then(|id| this.snapshot.tasks.iter().find(|t| t.id == id))
                                .and_then(|t| t.scheduled_date.or(t.due_date))
                                .map_or(end_d, local_ms_to_naive_date);
                            this.apply_selected_task_schedule_range(
                                Some(start_d),
                                Some(end_d),
                                None,
                                inner_cx,
                            );
                        }
                    }
                },
            ),
            cx.subscribe_in(
                &dp.reminder_offset_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.add_custom_reminder_from_inputs(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &dp.reminder_clock_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.add_custom_reminder_from_inputs(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &dp.repeat_interval_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.apply_repeat_inputs_from_popover(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &dp.repeat_end_count_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.apply_repeat_inputs_from_popover(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &dp.repeat_end_date_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.apply_repeat_inputs_from_popover(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &dp.repeat_start_date_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.apply_repeat_inputs_from_popover(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.date_jump_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        let raw = state.read(inner_cx).text().to_string();
                        if let Some(d) = parse_naive_date_opt(&raw) {
                            this.tasks_ui.selected_date = d;
                            this.tasks_ui.show_date_jump_popover = false;
                            this.refresh_view_cache();
                            inner_cx.notify();
                        }
                    }
                },
            ),
        ]
    }

    fn subscribe_task_search_and_picker_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        tasks_ui: &TasksUiState,
    ) -> Vec<Subscription> {
        vec![
            cx.subscribe_in(
                &tasks_ui.task_search_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        this.tasks_ui.task_search_query = state.read(inner_cx).text().to_string();
                        this.refresh_view_cache();
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.detail_popovers.project_search_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        this.tasks_ui.detail_popovers.project_search_query =
                            state.read(inner_cx).text().to_string();
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.board_ui.project_search_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        this.tasks_ui.board_ui.project_search_query =
                            state.read(inner_cx).text().to_string();
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.bulk_move_search_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        this.tasks_ui.bulk_move_search_query =
                            state.read(inner_cx).text().to_string();
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.quick_add_rich.project_search_input,
                window,
                |this, state, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        this.tasks_ui.quick_add_rich.project_search_query =
                            state.read(inner_cx).text().to_string();
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.detail_tag_input,
                window,
                |_, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.board_ui.editing_project_name_input,
                window,
                |_, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        inner_cx.notify();
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.tag_rename_input,
                window,
                |_, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::Change) {
                        inner_cx.notify();
                    }
                },
            ),
        ]
    }

    fn subscribe_task_inline_enter_inputs(
        window: &mut Window,
        cx: &mut Context<Self>,
        tasks_ui: &TasksUiState,
    ) -> Vec<Subscription> {
        vec![
            cx.subscribe_in(
                &tasks_ui.editing_subtask_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        this.commit_subtask_rename(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.tag_rename_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::Blur)
                        && !this.tasks_ui.edit_tag_modal_open
                        && this.tasks_ui.renaming_tag.is_some()
                    {
                        this.commit_inline_tag_rename(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.nested_subtask_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.submit_nested_subtask(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.board_ui.editing_project_name_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.commit_edit_project(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.detail_popovers.quick_project_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.create_quick_project_and_assign(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.quick_add_rich.subtask_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.push_quick_add_subtask_draft(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.quick_add_rich.duration_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.apply_quick_add_custom_duration(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.habits_ui.name_input,
                window,
                |this, _, event, w, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.submit_habit_editor(w, inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.habits_ui.day_note_input,
                window,
                |this, _, event, _, inner_cx| {
                    if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        this.save_selected_habit_day_note(inner_cx);
                    }
                },
            ),
            cx.subscribe_in(
                &tasks_ui.quick_add_rich.tag_input,
                window,
                |this, state, event, w, inner_cx| match event {
                    InputEvent::Change => inner_cx.notify(),
                    InputEvent::PressEnter { .. } => {
                        let raw = state.read(inner_cx).text().to_string();
                        let tag = raw.trim().trim_start_matches('#').to_string();
                        if !tag.is_empty()
                            && !this
                                .tasks_ui
                                .quick_add_rich
                                .tags
                                .iter()
                                .any(|t| t.eq_ignore_ascii_case(&tag))
                        {
                            this.tasks_ui.quick_add_rich.tags.push(tag);
                            state.update(inner_cx, |s, c| s.set_value("", w, c));
                            inner_cx.notify();
                        }
                    }
                    _ => {}
                },
            ),
        ]
    }
}
