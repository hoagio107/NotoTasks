use crate::app_state::AppState;
use crate::bridge::{BridgeRuntime, parse_hex_slint_color, queue_save_tasks, sync_ui};
use crate::quick_add::{
    QaDurationUnit, QaSubPopover, QuickAddDraft, month_short_label, shift_naive_month,
};
use crate::slint_ui::{
    MainWindow, ProjectOptionItem, QuickAddCalCell, QuickAddChipItem, QuickAddReminderOption,
    QuickAddStrings, QuickAddTagOption, QuickAddTokenHint, SubtaskItem,
};
use chrono::{Datelike, Local, NaiveDate};
use notoplus_domain::filters::active_projects;
use notoplus_domain::i18n::{desktop_strings_for, strings_for};
use notoplus_domain::models::{LocaleMode, Priority, ProjectRecord};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::rc::Rc;

const fn pick(is_vi: bool, vi: &'static str, en: &'static str) -> &'static str {
    if is_vi { vi } else { en }
}

pub(crate) fn to_quick_add_strings(locale: LocaleMode) -> QuickAddStrings {
    let ds = desktop_strings_for(locale);
    let ws = strings_for(locale);
    let vi = locale == LocaleMode::Vi;
    QuickAddStrings {
        title_placeholder: ws.quick_add_placeholder.into(),
        desc_placeholder: ws.detail_desc_placeholder.into(),
        subtask_placeholder: ws.detail_subtask_placeholder.into(),
        no_project: pick(vi, "Không có dự án", "No Project").into(),
        clear_all: pick(vi, "Xoá trắng", "Clear").into(),
        clear: pick(vi, "Xoá", "Clear").into(),
        done: pick(vi, "Xong", "Done").into(),
        apply: pick(vi, "Áp dụng", "Apply").into(),
        add_short: pick(vi, "Thêm", "Add").into(),
        shortcut_today: ws.today.into(),
        shortcut_tomorrow: ws.tomorrow.into(),
        shortcut_next_week: pick(vi, "Tuần tới", "Next week").into(),
        shortcut_next_month: pick(vi, "Tháng tới", "Next month").into(),
        multi_day: ds.detail_date_multiday.into(),
        constant_reminder: pick(vi, "Nhắc liên tục", "Constant Reminder").into(),
        clear_reminders: pick(vi, "Xoá nhắc hẹn", "Clear reminders").into(),
        tag_search_placeholder: pick(vi, "Tìm hoặc tạo thẻ...", "Search or create tag...").into(),
        tag_create_prefix: pick(vi, "Tạo", "Create").into(),
        project_search_placeholder: pick(
            vi,
            "Tìm hoặc tạo dự án...",
            "Search or create project...",
        )
        .into(),
        project_create_prefix: pick(vi, "Tạo dự án", "Create project").into(),
        clear_time: pick(vi, "Xoá giờ", "Clear Time").into(),
        repeat_weekdays: pick(vi, "Ngày trong tuần (T2–T6)", "Every weekday (Mon–Fri)").into(),
        repeat_every: pick(vi, "Lặp lại mỗi", "Repeat every").into(),
        wd_mon: ws.weekday_mon.into(),
        wd_tue: ws.weekday_tue.into(),
        wd_wed: ws.weekday_wed.into(),
        wd_thu: ws.weekday_thu.into(),
        wd_fri: ws.weekday_fri.into(),
        wd_sat: ws.weekday_sat.into(),
        wd_sun: ws.weekday_sun.into(),
        time_title: pick(vi, "Chọn giờ", "Select Time").into(),
        duration_title: ds.detail_duration_label.into(),
        priority_title: ws.detail_priority_label.into(),
        reminder_title: ds.detail_reminders_label.into(),
        tags_title: ds.task_nav_tags.into(),
        repeat_title: ws.detail_repeat_label.into(),
        project_title: ws.detail_project_label.into(),
    }
}

fn sync_qa_schedule_and_time(
    ui: &MainWindow,
    draft: &QuickAddDraft,
    state: &AppState,
    locale: LocaleMode,
) {
    ui.set_qa_date_label(draft.format_date_label(locale).into());
    ui.set_qa_time_label(draft.format_time_label().into());
    let (hh, mm, is_pm) = draft.time_display_parts();
    ui.set_qa_time_hour_display(hh.into());
    ui.set_qa_time_min_display(mm.into());
    ui.set_qa_time_is_pm(is_pm);
    ui.set_qa_time_selecting_minutes(draft.time_selecting_minutes);

    ui.set_qa_cal_month_short(month_short_label(draft.cal_anchor_month.month(), locale).into());
    ui.set_qa_cal_year(draft.cal_anchor_month.year());
    ui.set_qa_cal_month_num(i32::try_from(draft.cal_anchor_month.month()).unwrap_or(1));
    ui.set_qa_cal_sub_view(draft.cal_sub_view);
    ui.set_qa_year_grid_start(draft.year_grid_start());
    let month_names: Vec<SharedString> = (1..=12_u32)
        .map(|m| month_short_label(m, locale).into())
        .collect();
    ui.set_qa_cal_month_names(ModelRc::new(VecModel::from(month_names)));
    ui.set_qa_cal_show_lunar(draft.show_lunar);
    ui.set_qa_multi_day(draft.multi_day);
    let cal_cells: Vec<QuickAddCalCell> = draft
        .build_calendar_cells(&state.snapshot, locale)
        .into_iter()
        .map(|c| QuickAddCalCell {
            date_key: c.date_key.into(),
            solar_day: c.solar_day,
            lunar_label: c.lunar_label.into(),
            is_current_month: c.is_current_month,
            is_today: c.is_today,
            is_selected: c.is_selected,
            is_in_range: c.is_in_range,
        })
        .collect();
    ui.set_qa_cal_cells(ModelRc::new(VecModel::from(cal_cells)));
}

fn sync_qa_tags_repeat_and_projects(
    ui: &MainWindow,
    draft: &QuickAddDraft,
    state: &AppState,
    projects: &[ProjectRecord],
    locale: LocaleMode,
) {
    ui.set_qa_tag_count(i32::try_from(draft.tags.len()).unwrap_or(0));
    if ui.get_qa_tag_search().as_str() != draft.tag_search {
        ui.set_qa_tag_search(draft.tag_search.clone().into());
    }
    ui.set_qa_can_create_tag(draft.can_create_tag_name(&state.snapshot).into());
    let tag_opts: Vec<QuickAddTagOption> = draft
        .build_tag_options(&state.snapshot)
        .into_iter()
        .map(|t| QuickAddTagOption {
            name: t.name.into(),
            dot_color: parse_hex_slint_color(Some(&t.color_hex)),
            selected: t.selected,
        })
        .collect();
    ui.set_qa_tag_options(ModelRc::new(VecModel::from(tag_opts)));

    ui.set_qa_has_repeat(draft.repeat_unit.is_some());
    let rep_labels: Vec<SharedString> = draft
        .repeat_preset_labels(locale)
        .into_iter()
        .map(SharedString::from)
        .collect();
    ui.set_qa_repeat_preset_labels(ModelRc::new(VecModel::from(rep_labels)));
    ui.set_qa_repeat_preset_idx(draft.repeat_preset_idx());
    ui.set_qa_repeat_interval(i32::try_from(draft.repeat_interval.max(1)).unwrap_or(1));
    ui.set_qa_repeat_is_lunar(draft.repeat_is_lunar);

    let selected_proj = draft
        .project_id
        .as_deref()
        .and_then(|pid| projects.iter().find(|p| p.id == pid));
    ui.set_qa_project_id(selected_proj.map_or_default(|p| p.id.clone()).into());
    ui.set_quick_add_project_label(selected_proj.map_or_default(|p| p.name.clone()).into());
    ui.set_qa_project_color(parse_hex_slint_color(
        selected_proj.and_then(|p| p.color.as_deref()),
    ));
    if ui.get_qa_project_search().as_str() != draft.project_search {
        ui.set_qa_project_search(draft.project_search.clone().into());
    }
    ui.set_qa_can_create_project(draft.can_create_project_name(&state.snapshot).into());
    ui.set_qa_new_project_color(draft.new_project_color.clone().into());
    let filtered_projs: Vec<ProjectOptionItem> = draft
        .filtered_projects(&state.snapshot)
        .into_iter()
        .map(|p| ProjectOptionItem {
            id: p.id.into(),
            name: p.name.into(),
            color: p.color.clone().unwrap_or_default().into(),
            dot_color: parse_hex_slint_color(p.color.as_deref()),
            task_count: 0,
        })
        .collect();
    ui.set_qa_filtered_projects(ModelRc::new(VecModel::from(filtered_projs)));
}

pub(crate) fn sync_quick_add_ui(
    ui: &MainWindow,
    rt: &BridgeRuntime,
    state: &AppState,
    projects: &[ProjectRecord],
) {
    let locale = state.config.locale;
    let ws = strings_for(locale);
    let draft = rt.quick_add.borrow();

    ui.set_qa_strings(to_quick_add_strings(locale));
    ui.set_show_quick_add(draft.modal_open);
    ui.set_qa_active_sub(draft.active_sub.to_index());
    if ui.get_quick_add_title().as_str() != draft.title {
        ui.set_quick_add_title(draft.title.clone().into());
    }
    if ui.get_quick_add_desc().as_str() != draft.description {
        ui.set_quick_add_desc(draft.description.clone().into());
    }

    let hints: Vec<QuickAddTokenHint> = draft
        .build_token_hints(&state.snapshot)
        .into_iter()
        .map(|h| QuickAddTokenHint {
            kind: h.kind,
            id: h.id.into(),
            value: h.value.into(),
            display: h.display.into(),
        })
        .collect();
    ui.set_qa_token_hints(ModelRc::new(VecModel::from(hints)));

    let chips: Vec<QuickAddChipItem> = draft
        .build_nlp_chips(&state.snapshot, locale)
        .into_iter()
        .map(|c| QuickAddChipItem {
            label: c.label.into(),
            tone: c.tone,
        })
        .collect();
    ui.set_qa_nlp_chips(ModelRc::new(VecModel::from(chips)));

    sync_qa_schedule_and_time(ui, &draft, state, locale);

    ui.set_qa_duration_label(draft.format_duration_label(locale).into());
    ui.set_qa_duration_mins(i32::try_from(draft.duration_mins.unwrap_or(0)).unwrap_or(0));
    ui.set_qa_duration_unit_idx(draft.duration_unit.to_index());
    if ui.get_qa_duration_custom().as_str() != draft.duration_custom_input {
        ui.set_qa_duration_custom(draft.duration_custom_input.clone().into());
    }

    ui.set_quick_add_priority_idx(draft.priority.to_index());
    let prio_label = match draft.priority {
        Priority::None => "",
        Priority::Low => ws.priority_low,
        Priority::Medium => ws.priority_medium,
        Priority::High => ws.priority_high,
        Priority::Urgent => ws.priority_urgent,
    };
    ui.set_qa_priority_label(prio_label.into());

    ui.set_qa_reminder_count(i32::try_from(draft.reminder_offsets.len()).unwrap_or(0));
    ui.set_qa_reminder_constant(draft.reminder_constant);
    let rem_opts: Vec<QuickAddReminderOption> = draft
        .build_reminder_options(locale)
        .into_iter()
        .map(|o| QuickAddReminderOption {
            label: o.label.into(),
            offset_minutes: i32::try_from(o.offset_minutes).unwrap_or(0),
            selected: o.selected,
        })
        .collect();
    ui.set_qa_reminder_options(ModelRc::new(VecModel::from(rem_opts)));

    ui.set_qa_show_subtasks_area(draft.show_subtasks_area);
    let subs: Vec<SubtaskItem> = draft
        .subtasks
        .iter()
        .map(|s| SubtaskItem {
            id: s.id.clone().into(),
            title: s.title.clone().into(),
            completed: s.completed,
        })
        .collect();
    ui.set_qa_subtasks(ModelRc::new(VecModel::from(subs)));
    if ui.get_qa_new_subtask_title().as_str() != draft.new_subtask_title {
        ui.set_qa_new_subtask_title(draft.new_subtask_title.clone().into());
    }
    ui.set_qa_nlp_enabled(draft.nlp_enabled);

    sync_qa_tags_repeat_and_projects(ui, &draft, state, projects, locale);
}

pub(crate) fn wire_quick_add_callbacks(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    wire_qa_core(ui, rt);
    wire_qa_schedule(ui, rt);
    wire_qa_time_duration_priority(ui, rt);
    wire_qa_reminders_tags_repeat(ui, rt);
    wire_qa_projects(ui, rt);
    wire_qa_subtasks_submit(ui, rt);
}

fn wire_qa_core(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_open(move || {
        {
            let st = rt_c.state.borrow();
            let mut qa = rt_c.quick_add.borrow_mut();
            if qa.modal_open {
                qa.modal_open = false;
                qa.active_sub = QaSubPopover::None;
            } else {
                qa.open_for_context(
                    st.config.view_mode,
                    st.selected_date,
                    st.config.selected_project_id.as_deref(),
                );
            }
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_dismiss(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.modal_open = false;
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_title_changed(move |text| {
        rt_c.quick_add.borrow_mut().title = text.to_string();
        if let Some(w) = ui_w.upgrade() {
            let st = rt_c.state.borrow();
            let projects = active_projects(&st.snapshot);
            sync_quick_add_ui(&w, &rt_c, &st, &projects);
        }
    });

    let rt_c = Rc::clone(rt);
    ui.on_qa_desc_changed(move |text| {
        rt_c.quick_add.borrow_mut().description = text.to_string();
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_apply_token_hint(move |kind, val, id| {
        rt_c.quick_add
            .borrow_mut()
            .apply_token_hint(kind, val.as_str(), id.as_str());
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_sub(move |kind| {
        rt_c.quick_add
            .borrow_mut()
            .toggle_sub(QaSubPopover::from_index(kind));
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_close_sub(move || {
        rt_c.quick_add.borrow_mut().active_sub = QaSubPopover::None;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_qa_schedule(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_apply_date_shortcut(move |kind| {
        rt_c.quick_add.borrow_mut().apply_date_shortcut(kind);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_shift_cal_month(move |delta| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.cal_anchor_month = shift_naive_month(qa.cal_anchor_month, delta);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_set_cal_sub_view(move |view| {
        rt_c.quick_add.borrow_mut().cal_sub_view = view;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_pick_cal_month(move |m| {
        rt_c.quick_add
            .borrow_mut()
            .select_calendar_month(u32::try_from(m).unwrap_or(1));
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_pick_cal_year(move |y| {
        rt_c.quick_add.borrow_mut().select_calendar_year(y);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_shift_cal_years(move |dy| {
        rt_c.quick_add.borrow_mut().shift_calendar_years(dy);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_cal_lunar(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.show_lunar = !qa.show_lunar;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_cal_day(move |key| {
        if let Ok(d) = NaiveDate::parse_from_str(key.as_str(), "%Y-%m-%d") {
            rt_c.quick_add.borrow_mut().select_calendar_day(d);
            if let Some(w) = ui_w.upgrade() {
                sync_ui(&w, &rt_c);
            }
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_multi_day(move || {
        rt_c.quick_add.borrow_mut().toggle_multi_day();
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_date(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.clear_date();
            if qa.active_sub == QaSubPopover::Schedule || qa.active_sub == QaSubPopover::Time {
                qa.active_sub = QaSubPopover::None;
            }
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_qa_time_duration_priority(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_set_time_selecting_minutes(move |v| {
        rt_c.quick_add.borrow_mut().time_selecting_minutes = v;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_set_time_am_pm(move |is_pm| {
        rt_c.quick_add.borrow_mut().set_time_am_pm(is_pm);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_pick_time_grid_val(move |v| {
        rt_c.quick_add
            .borrow_mut()
            .pick_time_grid_value(u32::try_from(v).unwrap_or(0));
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_time(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.time_hhmm = None;
            if qa.active_sub == QaSubPopover::Time {
                qa.active_sub = QaSubPopover::None;
            }
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_duration_preset(move |mins| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.duration_mins = Some(i64::from(mins));
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_duration_unit(move |u| {
        rt_c.quick_add.borrow_mut().duration_unit = QaDurationUnit::from_index(u);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_duration(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.duration_mins = None;
            qa.duration_custom_input.clear();
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_apply_custom_duration(move |raw| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.duration_custom_input = raw.to_string();
            qa.apply_custom_duration();
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_priority(move |idx| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.priority = Priority::from_index(idx);
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_qa_reminders_tags_repeat(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_reminder_offset(move |off| {
        rt_c.quick_add
            .borrow_mut()
            .toggle_reminder_offset(i64::from(off));
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_reminder_constant(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.reminder_constant = !qa.reminder_constant;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_reminders(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.reminder_offsets.clear();
            qa.reminder_constant = false;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_tag_search_changed(move |q| {
        rt_c.quick_add.borrow_mut().tag_search = q.to_string();
        if let Some(w) = ui_w.upgrade() {
            let st = rt_c.state.borrow();
            let projects = active_projects(&st.snapshot);
            sync_quick_add_ui(&w, &rt_c, &st, &projects);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_create_tag(move || {
        let now_ms = Local::now().timestamp_millis();
        let created = {
            let mut st = rt_c.state.borrow_mut();
            rt_c.quick_add
                .borrow_mut()
                .create_tag_in_state(&mut st, now_ms)
        };
        if created {
            queue_save_tasks(&rt_c);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_tag(move |name| {
        rt_c.quick_add.borrow_mut().toggle_tag(name.as_str());
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_repeat_preset(move |idx| {
        rt_c.quick_add.borrow_mut().apply_repeat_preset(idx);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_adjust_repeat_interval(move |delta| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            let cur = i32::try_from(qa.repeat_interval.max(1)).unwrap_or(1);
            let next = (cur + delta).clamp(1, 99);
            qa.repeat_interval = u32::try_from(next).unwrap_or(1);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_set_repeat_lunar(move |is_lunar| {
        rt_c.quick_add.borrow_mut().repeat_is_lunar = is_lunar;
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_repeat(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.apply_repeat_preset(0);
            qa.repeat_is_lunar = false;
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_qa_projects(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_project_search_changed(move |q| {
        rt_c.quick_add.borrow_mut().project_search = q.to_string();
        if let Some(w) = ui_w.upgrade() {
            let st = rt_c.state.borrow();
            let projects = active_projects(&st.snapshot);
            sync_quick_add_ui(&w, &rt_c, &st, &projects);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_pick_new_project_color(move |hex| {
        rt_c.quick_add.borrow_mut().new_project_color = hex.to_string();
        if let Some(w) = ui_w.upgrade() {
            let st = rt_c.state.borrow();
            let projects = active_projects(&st.snapshot);
            sync_quick_add_ui(&w, &rt_c, &st, &projects);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_create_project(move || {
        let now_ms = Local::now().timestamp_millis();
        let created = {
            let mut st = rt_c.state.borrow_mut();
            rt_c.quick_add
                .borrow_mut()
                .create_project_in_state(&mut st, now_ms)
        };
        if created {
            queue_save_tasks(&rt_c);
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_select_project(move |pid| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.project_id = (!pid.is_empty()).then(|| pid.to_string());
            qa.project_search.clear();
            qa.active_sub = QaSubPopover::None;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });
}

fn wire_qa_subtasks_submit(ui: &MainWindow, rt: &Rc<BridgeRuntime>) {
    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_subtasks_area(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.show_subtasks_area = !qa.show_subtasks_area;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_add_subtask_draft(move |title| {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.new_subtask_title = title.to_string();
            qa.add_subtask_draft();
        }
        if let Some(w) = ui_w.upgrade() {
            w.set_qa_new_subtask_title(SharedString::default());
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_subtask_draft(move |id| {
        rt_c.quick_add
            .borrow_mut()
            .toggle_subtask_draft(id.as_str());
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_remove_subtask_draft(move |id| {
        rt_c.quick_add
            .borrow_mut()
            .remove_subtask_draft(id.as_str());
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_toggle_nlp(move || {
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.nlp_enabled = !qa.nlp_enabled;
        }
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_qa_clear_all(move || {
        rt_c.quick_add.borrow_mut().reset(true);
        if let Some(w) = ui_w.upgrade() {
            sync_ui(&w, &rt_c);
        }
    });

    let rt_c = Rc::clone(rt);
    let ui_w = ui.as_weak();
    ui.on_submit_quick_add(move || {
        let Some(w) = ui_w.upgrade() else {
            return;
        };
        {
            let mut qa = rt_c.quick_add.borrow_mut();
            qa.title = w.get_quick_add_title().to_string();
            qa.description = w.get_quick_add_desc().to_string();
        }
        let now_ms = Local::now().timestamp_millis();
        let did_add = {
            let mut st = rt_c.state.borrow_mut();
            rt_c.quick_add
                .borrow_mut()
                .submit_into_state(&mut st, now_ms)
        };
        if did_add {
            queue_save_tasks(&rt_c);
            sync_ui(&w, &rt_c);
        }
    });
}
