use crate::models::{Priority, RepeatUnit, TaskRecord, TasksFileSnapshot};
use crate::nlp_parser::{
    GoogleTaskEnrichOptions, KnownProjectRef, enrich_imported_google_task,
    parse_natural_task_command,
};
use crate::recurrence::{local_ms_to_naive_date, naive_date_to_local_midnight_ms};
use crate::tasks_ops::create_or_link_project_for_google_list_in_snapshot;
use chrono::{Local, NaiveDate, TimeZone, Timelike};

fn fixed_now_ms() -> i64 {
    let naive = NaiveDate::from_ymd_opt(2026, 11, 14)
        .and_then(|d| d.and_hms_opt(14, 30, 0))
        .unwrap_or_default();
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map_or(0, |dt| dt.timestamp_millis())
}

fn local_date_key(ts_ms: i64) -> String {
    local_ms_to_naive_date(ts_ms).format("%Y-%m-%d").to_string()
}

fn local_hm(ts_ms: i64) -> (u32, u32) {
    Local
        .timestamp_millis_opt(ts_ms)
        .single()
        .map_or((0, 0), |dt| (dt.hour(), dt.minute()))
}

fn sample_projects() -> Vec<KnownProjectRef> {
    vec![
        KnownProjectRef {
            id: "proj_company".to_string(),
            name: "Công ty".to_string(),
        },
        KnownProjectRef {
            id: "proj_personal".to_string(),
            name: "Cá nhân".to_string(),
        },
    ]
}

#[test]
fn nlp_parses_dates_and_alarm_intents() {
    let now = fixed_now_ms();

    let r1 = parse_natural_task_command(
        "Hey Noto, nhắc tôi ngày 20 tháng 11 tặng hoa cho cô giáo",
        now,
        &[],
    );
    assert_eq!(r1.title, "Tặng hoa cho cô giáo");
    assert_eq!(
        r1.scheduled_date.map(local_date_key).as_deref(),
        Some("2026-11-20")
    );
    assert!(!r1.has_time);
    assert!(!r1.is_alarm);
    assert_eq!(r1.reminders.len(), 1);
    assert_eq!(r1.reminders[0].offset_minutes, Some(540));

    let r2 = parse_natural_task_command(
        "Nhắc tôi ngày mai đi tặng hoa cô giáo và bật báo thức",
        now,
        &[],
    );
    assert_eq!(r2.title, "Đi tặng hoa cô giáo");
    assert_eq!(
        r2.scheduled_date.map(local_date_key).as_deref(),
        Some("2026-11-15")
    );
    assert!(r2.is_alarm);
    assert_eq!(r2.reminders[0].offset_minutes, Some(540));
    assert_eq!(r2.reminders[0].is_alarm, Some(true));
}

#[test]
fn nlp_parses_times_priority_tags_and_offsets() {
    let now = fixed_now_ms();

    let r3 = parse_natural_task_command(
        "Nhắc tôi ngày mai lúc 7 giờ 30 đi tặng hoa cô giáo và đặt chuông báo thức",
        now,
        &[],
    );
    assert_eq!(r3.title, "Đi tặng hoa cô giáo");
    assert!(r3.has_time);
    assert_eq!(r3.scheduled_date.map(local_hm), Some((7, 30)));
    assert!(r3.is_alarm);
    assert_eq!(r3.reminders[0].offset_minutes, Some(0));

    let r4 = parse_natural_task_command("Báo thức 6 giờ sáng tập thể dục", now, &[]);
    assert_eq!(r4.title, "Tập thể dục");
    assert!(r4.is_alarm);

    let r5 = parse_natural_task_command(
        "Mở NotoTasks và nhắc tôi ngày mai lúc 8 giờ 30 tối họp nhóm #work khẩn cấp nhắc trước 15 phút",
        now,
        &[],
    );
    assert_eq!(r5.title, "Họp nhóm");
    assert_eq!(r5.scheduled_date.map(local_hm), Some((20, 30)));
    assert_eq!(r5.priority, Priority::Urgent);
    assert!(r5.tags.iter().any(|t| t == "work"));
    assert_eq!(r5.reminders[0].offset_minutes, Some(-15));
}

#[test]
fn nlp_parses_relative_duration_repeat_and_lunar_dates() {
    let now = fixed_now_ms();

    let r6 = parse_natural_task_command("nhắc tôi sau 45 phút tắt bếp", now, &[]);
    assert_eq!(r6.title, "Tắt bếp");
    assert!(r6.has_time);
    assert_eq!(r6.scheduled_date, Some(now + 45 * 60_000));
    assert_eq!(r6.reminders[0].offset_minutes, Some(0));

    let r7 = parse_natural_task_command("Mỗi ngày lúc 7 giờ sáng tập thể dục", now, &[]);
    assert_eq!(r7.title, "Tập thể dục");
    assert_eq!(
        r7.repeat_config.as_ref().map(|c| c.repeat_unit),
        Some(RepeatUnit::Day)
    );
    assert_eq!(r7.scheduled_date.map(local_hm), Some((7, 0)));

    let r8 = parse_natural_task_command("rằm tháng 8 âm lịch phá cỗ trông trăng", now, &[]);
    assert_eq!(r8.title, "Phá cỗ trông trăng");
    assert!(r8.scheduled_date.is_some_and(|ms| ms > now));

    let r9 = parse_natural_task_command("mỗi ngày tập thể dục", now, &[]);
    assert_eq!(r9.title, "Tập thể dục");
    assert_eq!(
        r9.scheduled_date.map(local_date_key).as_deref(),
        Some("2026-11-14")
    );
}

#[test]
fn nlp_parses_project_routing_and_at_mentions() {
    let now = fixed_now_ms();
    let known = sample_projects();

    let existing = parse_natural_task_command(
        "Nhắc tôi ngày mai nộp báo cáo vào dự án công ty và bật báo thức",
        now,
        &known,
    );
    assert_eq!(existing.title, "Nộp báo cáo");
    assert_eq!(existing.project_id.as_deref(), Some("proj_company"));
    assert!(!existing.is_new_project);
    assert!(existing.is_alarm);

    let new_proj = parse_natural_task_command(
        "Đặt vé máy bay ngày mai vào dự án Du lịch Đà Lạt",
        now,
        &known,
    );
    assert_eq!(new_proj.title, "Đặt vé máy bay");
    assert_eq!(new_proj.project_name.as_deref(), Some("Du lịch Đà Lạt"));
    assert!(new_proj.is_new_project);

    let mid = parse_natural_task_command(
        "Thêm vào dự án Công ty họp nhóm ngày mai lúc 8 giờ sáng",
        now,
        &known,
    );
    assert_eq!(mid.title, "Họp nhóm");
    assert_eq!(mid.project_id.as_deref(), Some("proj_company"));

    let no_fp = parse_natural_task_command("Viết báo cáo dự án mới ngày mai", now, &known);
    assert_eq!(no_fp.title, "Viết báo cáo dự án mới");
    assert_eq!(no_fp.project_name, None);

    let at_proj = parse_natural_task_command("Họp kế hoạch @Công ty ngày mai", now, &known);
    assert_eq!(at_proj.title, "Họp kế hoạch");
    assert_eq!(at_proj.project_id.as_deref(), Some("proj_company"));
}

#[test]
fn nlp_enriches_google_tasks_and_links_projects() {
    let now = fixed_now_ms();
    let known = sample_projects();
    let due_nov15 =
        NaiveDate::from_ymd_opt(2026, 11, 15).map_or(now, naive_date_to_local_midnight_ms);

    let g1 = enrich_imported_google_task(
        &TaskRecord {
            id: "gt:list:1".to_string(),
            title: "Đi tặng hoa cô giáo lúc 8 giờ sáng và bật báo thức".to_string(),
            scheduled_date: Some(due_nov15),
            has_time: Some(false),
            created_at: now,
            updated_at: now,
            ..TaskRecord::default()
        },
        &GoogleTaskEnrichOptions {
            now_ms: Some(now),
            default_snooze_minutes: Some(10),
            known_projects: known.clone(),
        },
    );
    assert!(g1.was_enriched);
    assert_eq!(g1.task.title, "Đi tặng hoa cô giáo");
    assert_eq!(g1.task.scheduled_date.map(local_hm), Some((8, 0)));
    assert_eq!(
        g1.task.reminders.as_deref().unwrap_or(&[])[0].snooze_minutes,
        Some(10)
    );

    let g2 = enrich_imported_google_task(
        &TaskRecord {
            id: "gt:list:2".to_string(),
            title: "Đi tặng hoa cô giáo và bật báo thức".to_string(),
            scheduled_date: Some(due_nov15),
            has_time: Some(false),
            created_at: now,
            updated_at: now,
            ..TaskRecord::default()
        },
        &GoogleTaskEnrichOptions {
            now_ms: Some(now),
            default_snooze_minutes: None,
            known_projects: known.clone(),
        },
    );
    assert!(g2.was_enriched);
    assert_eq!(
        g2.task.reminders.as_deref().unwrap_or(&[])[0].offset_minutes,
        Some(540)
    );

    let plain = enrich_imported_google_task(
        &TaskRecord {
            id: "gt:list:3".to_string(),
            title: "Mua sữa tươi".to_string(),
            scheduled_date: Some(due_nov15),
            has_time: Some(false),
            created_at: now,
            updated_at: now,
            ..TaskRecord::default()
        },
        &GoogleTaskEnrichOptions {
            now_ms: Some(now),
            default_snooze_minutes: None,
            known_projects: known.clone(),
        },
    );
    assert!(!plain.was_enriched);

    let g4 = enrich_imported_google_task(
        &TaskRecord {
            id: "gt:list:4".to_string(),
            title: "Gửi hợp đồng vào dự án Khách hàng VIP bật báo thức".to_string(),
            scheduled_date: Some(due_nov15),
            has_time: Some(false),
            created_at: now,
            updated_at: now,
            ..TaskRecord::default()
        },
        &GoogleTaskEnrichOptions {
            now_ms: Some(now),
            default_snooze_minutes: None,
            known_projects: known,
        },
    );
    assert_eq!(g4.new_project_name.as_deref(), Some("Khách hàng VIP"));

    let mut snap = TasksFileSnapshot::default();
    let pid1 =
        create_or_link_project_for_google_list_in_snapshot(&mut snap, "glist-1", "Work", now)
            .unwrap_or_default();
    let pid2 =
        create_or_link_project_for_google_list_in_snapshot(&mut snap, "glist-1", "Work", now)
            .unwrap_or_default();
    assert_eq!(pid1, pid2);
    assert_eq!(snap.projects.len(), 1);
}
