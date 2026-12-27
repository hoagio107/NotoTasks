use crate::manifest::resolve_workspace_from_root;
use crate::persistence::{
    load_tasks_snapshot, load_widget_config, save_tasks_snapshot, save_widget_config,
};
use notoplus_domain::models::{TasksFileSnapshot, WidgetConfig};

#[test]
fn lossless_tasks_json_roundtrip_preserves_unknown_fields() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let tasks_path = temp.path().join("task").join("tasks.json");

    let raw_json = r#"{
      "schemaVersion": 2,
      "customWorkspaceMeta": { "syncToken": "abc-123" },
      "tasks": [
        {
          "id": "task-1",
          "title": "Sample task",
          "completed": false,
          "createdAt": 1700000000000,
          "updatedAt": 1700000001000,
          "futureMobileBadge": "keep-me"
        }
      ],
      "projects": [
        {
          "id": "p1",
          "name": "Work",
          "colorClass": "bg-blue-500",
          "futureProjectFlag": true
        }
      ],
      "tags": [],
      "updatedAt": 1700000001000
    }"#;

    if let Some(parent) = tasks_path.parent() {
        assert!(std::fs::create_dir_all(parent).is_ok());
    }
    assert!(std::fs::write(&tasks_path, raw_json).is_ok());

    let loaded = load_tasks_snapshot(&tasks_path);
    assert!(loaded.is_ok());
    let mut snapshot: TasksFileSnapshot = loaded.unwrap_or_default();
    assert_eq!(snapshot.tasks.len(), 1);
    snapshot.tasks[0].completed = true;

    assert!(save_tasks_snapshot(&tasks_path, &snapshot).is_ok());
    let saved_str = std::fs::read_to_string(&tasks_path).unwrap_or_default();
    assert!(saved_str.contains("customWorkspaceMeta"));
    assert!(saved_str.contains("futureMobileBadge"));
    assert!(saved_str.contains("futureProjectFlag"));
    assert!(saved_str.contains("\"completed\": true"));
}

#[test]
fn manifest_resolution_falls_back_cleanly_and_reads_override() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };

    let fallback = resolve_workspace_from_root(temp.path());
    assert_eq!(
        fallback.tasks_path,
        temp.path().join("MyNotes").join("task").join("tasks.json")
    );

    let custom_tasks = temp.path().join("VaultA").join("task").join("tasks.json");
    let manifest_json = format!(
        "{{\"accountId\":\"acc-1\",\"accountName\":\"Work\",\"workspaceDir\":\"VaultA\",\"tasksPath\":{},\"theme\":\"light\",\"locale\":\"en\",\"updatedAt\":123}}",
        serde_json::to_string(&custom_tasks.display().to_string()).unwrap_or_default()
    );
    assert!(std::fs::write(&fallback.manifest_path, manifest_json).is_ok());

    let resolved = resolve_workspace_from_root(temp.path());
    assert_eq!(resolved.tasks_path, custom_tasks);
}

#[test]
fn widget_config_roundtrip_in_tempdir() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let cfg_path = temp.path().join("rust_widgets.json");
    let cfg = WidgetConfig {
        opacity: 72,
        always_on_top: false,
        ..WidgetConfig::default()
    };

    assert!(save_widget_config(&cfg_path, &cfg).is_ok());
    let loaded = load_widget_config(&cfg_path).unwrap_or_default();
    assert_eq!(loaded.opacity, 72);
    assert!(!loaded.always_on_top);
}

#[test]
fn loads_google_tasks_synced_snapshot_with_numeric_timestamps_and_fractional_order() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let tasks_path = temp.path().join("task").join("tasks.json");

    let raw_json = r#"{
      "schemaVersion": 2,
      "tasks": [
        {
          "id": "gt:listA:remote1",
          "title": "Đón con vào lúc 3h15",
          "completed": false,
          "createdAt": 1795845460766,
          "updatedAt": 1796475673304,
          "scheduledDate": 1796976900000,
          "dueDate": 1796976900000,
          "hasTime": true,
          "order": 1.5,
          "priority": "none",
          "projectId": "proj-1",
          "googleTaskId": "cWNHWGtPZWtBS0lDc3RTMg",
          "googleTaskListId": "MTczNzExMzQzNjIzMzgzMzgyMTA6MDow",
          "googleRemoteUpdatedAt": 1795845578295,
          "googleEtag": "\"abFLD4pZcvM\"",
          "reminders": [
            {
              "id": "rem-1",
              "type": "once",
              "time": 1796976900000,
              "reminderMode": "relative",
              "offsetMinutes": 0,
              "isAlarm": true
            }
          ]
        },
        {
          "id": "task-string-gt",
          "title": "Legacy string remote ts",
          "completed": false,
          "createdAt": 1795845460766,
          "updatedAt": 1796475673304,
          "priority": "future_unknown_priority",
          "googleRemoteUpdatedAt": "2026-12-06T00:00:00.000Z"
        }
      ],
      "projects": [
        {
          "id": "proj-1",
          "name": "To-do",
          "colorClass": null,
          "order": 0.5,
          "googleTaskListId": "MTczNzExMzQzNjIzMzgzMzgyMTA6MDow"
        }
      ],
      "tags": null,
      "tombstones": {
        "tasks": { "old-1": 1795057001621 },
        "projects": null,
        "tags": {}
      },
      "updatedAt": 1796538588368
    }"#;

    if let Some(parent) = tasks_path.parent() {
        assert!(std::fs::create_dir_all(parent).is_ok());
    }
    assert!(std::fs::write(&tasks_path, raw_json).is_ok());

    let loaded = load_tasks_snapshot(&tasks_path);
    assert!(
        loaded.is_ok(),
        "real-shaped tasks.json must parse: {loaded:?}"
    );
    let snapshot = loaded.unwrap_or_default();
    assert_eq!(snapshot.tasks.len(), 2);
    assert_eq!(snapshot.projects.len(), 1);
    let gt_task = snapshot.tasks.iter().find(|t| t.id == "gt:listA:remote1");
    assert!(gt_task.is_some());
    if let Some(task) = gt_task {
        assert_eq!(
            task.google_remote_updated_at,
            Some(serde_json::json!(1_795_845_578_295_i64))
        );
        assert_eq!(task.order, Some(1.5));
    }
    assert!(save_tasks_snapshot(&tasks_path, &snapshot).is_ok());
    let roundtrip = std::fs::read_to_string(&tasks_path).unwrap_or_default();
    assert!(roundtrip.contains("1795845578295"));
}

#[test]
fn tasks_watcher_suppresses_marked_self_write_and_tracks_window() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let tasks_path = temp.path().join("Vault").join("task").join("tasks.json");

    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count_cb = std::sync::Arc::clone(&count);
    let watcher_res = crate::WorkspaceWatcher::watch_vault_tasks(&tasks_path, move || {
        count_cb.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    assert!(watcher_res.is_ok());
    let Ok(watcher) = watcher_res else { return };

    assert!(!watcher.should_ignore_recent_self_write());
    watcher.mark_self_write();
    assert!(watcher.should_ignore_recent_self_write());
    assert!(crate::atomic_write_bytes(&tasks_path, br#"{"schemaVersion":2}"#).is_ok());
    std::thread::sleep(std::time::Duration::from_millis(320));
    assert_eq!(count.load(std::sync::atomic::Ordering::Relaxed), 0);
}

#[test]
fn cross_platform_android_v2_schema_roundtrips_tombstones_lunar_and_extra() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let tasks_path = temp.path().join("task").join("tasks.json");

    let android_payload = r##"{
      "schemaVersion": 2,
      "updatedAt": 1796500000000,
      "tasks": [
        {
          "id": "rec:series-1:2026-12-15",
          "title": "Cúng rằm tháng 11 Âm lịch",
          "completed": false,
          "priority": "high",
          "scheduledDate": 1796947200000,
          "dueDate": 1796947200000,
          "hasTime": false,
          "tags": ["family", "lunar"],
          "googleTaskId": "gtask-99",
          "googleTaskListId": "list-home",
          "googleEtag": "\"etag-1\"",
          "repeatConfig": {
            "repeatUnit": "month",
            "repeatInterval": 1,
            "calendarType": "lunar",
            "endMode": "never"
          },
          "mobileAlarmUuid": "alarm-uuid-123",
          "createdAt": 1796000000000,
          "updatedAt": 1796500000000
        }
      ],
      "projects": [
        {
          "id": "proj-home",
          "name": "Gia đình",
          "googleTaskListId": "list-home",
          "createdAt": 1796000000000,
          "updatedAt": 1796500000000
        }
      ],
      "tags": [
        { "id": "t-1", "name": "family", "color": "#111111" }
      ],
      "tombstones": {
        "tasks": {
          "gt:list-home:old-remote-1": 1796400000000
        },
        "projects": {},
        "tags": {}
      }
    }"##;
    if let Some(parent) = tasks_path.parent() {
        assert!(std::fs::create_dir_all(parent).is_ok());
    }
    assert!(std::fs::write(&tasks_path, android_payload).is_ok());

    let snap = load_tasks_snapshot(&tasks_path).unwrap_or_default();
    assert_eq!(snap.schema_version, 2);
    assert_eq!(snap.tasks.len(), 1);
    assert_eq!(
        snap.tasks[0]
            .repeat_config
            .as_ref()
            .and_then(|c| c.calendar_type.as_deref()),
        Some("lunar")
    );
    assert_eq!(snap.tombstones.as_ref().map(|t| t.tasks.len()), Some(1));
    assert_eq!(
        snap.tombstones
            .as_ref()
            .and_then(|t| t.tasks.get("gt:list-home:old-remote-1"))
            .copied(),
        Some(1_796_400_000_000)
    );

    assert!(save_tasks_snapshot(&tasks_path, &snap).is_ok());
    let roundtrip = std::fs::read_to_string(&tasks_path).unwrap_or_default();
    assert!(roundtrip.contains("\"mobileAlarmUuid\": \"alarm-uuid-123\""));
    assert!(roundtrip.contains("gt:list-home:old-remote-1"));
    assert!(roundtrip.contains("\"calendarType\": \"lunar\""));
}

#[test]
fn desktop_prefs_roundtrip_preserves_tabs_notifications_and_window_bounds() {
    use crate::{load_desktop_prefs, save_desktop_prefs};
    use notoplus_domain::models::{
        DateFormatMode, DesktopPrefs, LocaleMode, NotificationKind, NotificationSoundKind,
        PersistedTabItem, PersistedTabKind, PersistedWindowBounds, PersistedWorkspaceTabs,
        StoredNotification, ThemeMode,
    };

    let Ok(tmp) = tempfile::tempdir() else {
        return;
    };
    let prefs_path = tmp.path().join("desktop_prefs.json");
    let mut prefs = DesktopPrefs {
        theme_mode: ThemeMode::System,
        locale: LocaleMode::En,
        date_format: DateFormatMode::Mdy,
        sidebar_collapsed: true,
        auto_sync_enabled: true,
        window_bounds: Some(PersistedWindowBounds {
            x: 100.0,
            y: 80.0,
            width: 1360.0,
            height: 820.0,
            is_maximized: false,
        }),
        last_daily_digest_date: Some("2026-12-08".to_string()),
        ..DesktopPrefs::default()
    };
    prefs.notifications.dnd_enabled = true;
    prefs.notifications.sound_kind = NotificationSoundKind::Subtle;
    prefs.task_view_prefs.sort_by = notoplus_domain::models::TaskSortOption::PriorityDesc;
    prefs.task_view_prefs.filter_overdue = true;
    prefs.task_view_prefs.show_lunar_calendar = false;
    prefs.notification_history.push(StoredNotification {
        id: "n-1".to_string(),
        task_id: Some("task-1".to_string()),
        title: "Review PR".to_string(),
        detail: "Inbox • 10:00".to_string(),
        created_at_ms: 1_796_400_000_000,
        unread: true,
        kind: NotificationKind::TaskReminder,
    });
    prefs.workspace_tabs.insert(
        "ws-1".to_string(),
        PersistedWorkspaceTabs {
            tabs: vec![PersistedTabItem {
                id: "tab-1".to_string(),
                kind: PersistedTabKind::Section {
                    section: "tasks".to_string(),
                },
                is_pinned: true,
                group_id: None,
                closed_at_ms: None,
            }],
            active_tab_id: "tab-1".to_string(),
            ..PersistedWorkspaceTabs::default()
        },
    );

    assert!(save_desktop_prefs(&prefs_path, &prefs).is_ok());
    let Ok(loaded) = load_desktop_prefs(&prefs_path) else {
        return;
    };
    assert_eq!(loaded.theme_mode, ThemeMode::System);
    assert_eq!(loaded.locale, LocaleMode::En);
    assert_eq!(loaded.date_format, DateFormatMode::Mdy);
    assert!(loaded.sidebar_collapsed);
    assert!(loaded.notifications.dnd_enabled);
    assert_eq!(
        loaded.notifications.sound_kind,
        NotificationSoundKind::Subtle
    );
    assert_eq!(loaded.notification_history.len(), 1);
    assert_eq!(
        loaded.workspace_tabs.get("ws-1").map(|w| w.tabs.len()),
        Some(1)
    );
    assert_eq!(
        loaded.task_view_prefs.sort_by,
        notoplus_domain::models::TaskSortOption::PriorityDesc
    );
    assert!(loaded.task_view_prefs.filter_overdue);
    assert!(!loaded.task_view_prefs.show_lunar_calendar);
}

#[test]
fn save_desktop_prefs_merged_locked_preserves_concurrent_external_focus_sessions_and_local_deletes()
{
    use crate::persistence::{
        load_desktop_prefs, save_desktop_prefs, save_desktop_prefs_merged_locked,
        update_desktop_prefs_locked,
    };
    use notoplus_domain::models::{DesktopPrefs, FocusSessionRecord, LocaleMode, ThemeMode};
    use std::collections::HashSet;

    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let prefs_path = temp.path().join("tasks_desktop_prefs.json");

    let mk = |id: &str, start: i64| FocusSessionRecord {
        id: id.to_string(),
        task_id: Some("t-1".to_string()),
        label: id.to_string(),
        started_at_ms: start,
        ended_at_ms: start + 1_500_000,
        duration_minutes: 25,
        is_stopwatch: false,
    };

    // Initial state on disk known by Desktop
    let initial = DesktopPrefs {
        theme_mode: ThemeMode::Dark,
        locale: LocaleMode::Vi,
        focus_sessions: vec![mk("s-keep", 100_000), mk("s-del", 200_000)],
        ..DesktopPrefs::default()
    };
    assert!(save_desktop_prefs(&prefs_path, &initial).is_ok());
    let known_ids: HashSet<String> = initial
        .focus_sessions
        .iter()
        .map(|s| s.id.clone())
        .collect();

    // Smooth concurrently appends "s-smooth" before Desktop's watcher fires (<250ms window)
    let ext_res = update_desktop_prefs_locked(&prefs_path, |disk| {
        disk.focus_sessions.push(mk("s-smooth", 250_000));
    });
    assert!(ext_res.is_ok());

    // Desktop deletes "s-del", adds "s-desktop", changes theme/locale, and saves with merge lock
    let desktop_local = DesktopPrefs {
        theme_mode: ThemeMode::Light,
        locale: LocaleMode::En,
        focus_sessions: vec![mk("s-keep", 100_000), mk("s-desktop", 300_000)],
        ..DesktopPrefs::default()
    };
    let saved_res = save_desktop_prefs_merged_locked(&prefs_path, &desktop_local, &known_ids);
    assert!(saved_res.is_ok());

    let loaded = load_desktop_prefs(&prefs_path).unwrap_or_default();
    let ids: Vec<&str> = loaded
        .focus_sessions
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(ids, vec!["s-keep", "s-smooth", "s-desktop"]);
    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert_eq!(loaded.locale, LocaleMode::En);
}

#[test]
fn update_desktop_prefs_locked_serializes_concurrent_writers_without_lost_updates() {
    use crate::persistence::{load_desktop_prefs, update_desktop_prefs_locked};
    use notoplus_domain::models::FocusSessionRecord;
    use std::sync::Arc;

    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let prefs_path = Arc::new(temp.path().join("tasks_desktop_prefs.json"));

    let mut handles = Vec::new();
    for worker in 0..4_u32 {
        let path = Arc::clone(&prefs_path);
        handles.push(std::thread::spawn(move || {
            for idx in 0..5_u32 {
                let id = format!("w{worker}-s{idx}");
                let start = i64::from(worker * 100 + idx) * 60_000;
                let res = update_desktop_prefs_locked(&path, |prefs| {
                    prefs.focus_sessions.push(FocusSessionRecord {
                        id,
                        task_id: None,
                        label: "Concurrent".to_string(),
                        started_at_ms: start,
                        ended_at_ms: start + 1_500_000,
                        duration_minutes: 25,
                        is_stopwatch: false,
                    });
                });
                assert!(res.is_ok(), "locked prefs update failed: {res:?}");
            }
        }));
    }
    for h in handles {
        assert!(h.join().is_ok());
    }

    let final_prefs = load_desktop_prefs(&prefs_path).unwrap_or_default();
    assert_eq!(final_prefs.focus_sessions.len(), 20);
}

#[test]
fn save_desktop_prefs_three_way_locked_preserves_disjoint_scalar_and_focus_changes() {
    use crate::persistence::{
        load_desktop_prefs, save_desktop_prefs, save_desktop_prefs_three_way_locked,
        update_desktop_prefs_locked,
    };
    use notoplus_domain::models::{
        AccentPreset, DesktopPrefs, FocusSessionRecord, LocaleMode, ThemeMode,
    };

    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let prefs_path = temp.path().join("tasks_desktop_prefs.json");

    let mk = |id: &str, start: i64| FocusSessionRecord {
        id: id.to_string(),
        task_id: Some("t-1".to_string()),
        label: id.to_string(),
        started_at_ms: start,
        ended_at_ms: start + 1_500_000,
        duration_minutes: 25,
        is_stopwatch: false,
    };

    // Baseline shared by both processes
    let base = DesktopPrefs {
        theme_mode: ThemeMode::Dark,
        accent_color: AccentPreset::Blue,
        locale: LocaleMode::Vi,
        ui_zoom: 1.0,
        focus_sessions: vec![
            mk("s-keep", 100_000),
            mk("s-ext-del", 150_000),
            mk("s-local-del", 200_000),
        ],
        ..DesktopPrefs::default()
    };
    assert!(save_desktop_prefs(&prefs_path, &base).is_ok());

    // Process B concurrently modifies locale + ui_zoom, deletes s-ext-del, adds s-smooth
    let ext = update_desktop_prefs_locked(&prefs_path, |disk| {
        disk.locale = LocaleMode::En;
        disk.ui_zoom = 1.25;
        disk.focus_sessions.retain(|s| s.id != "s-ext-del");
        disk.focus_sessions.push(mk("s-smooth", 250_000));
    });
    assert!(ext.is_ok());

    // Process A (Desktop) only changed theme_mode + accent_color, deleted s-local-del, added s-desktop
    let mut local = base.clone();
    local.theme_mode = ThemeMode::Light;
    local.accent_color = AccentPreset::Green;
    local.focus_sessions.retain(|s| s.id != "s-local-del");
    local.focus_sessions.push(mk("s-desktop", 300_000));

    let saved = save_desktop_prefs_three_way_locked(&prefs_path, &base, &local);
    assert!(saved.is_ok());

    let loaded = load_desktop_prefs(&prefs_path).unwrap_or_default();
    // Both disjoint scalar changes survived!
    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert_eq!(loaded.accent_color, AccentPreset::Green);
    assert_eq!(loaded.locale, LocaleMode::En);
    assert!((loaded.ui_zoom - 1.25).abs() < 0.001);
    // Both additions and both deletions survived!
    let ids: Vec<&str> = loaded
        .focus_sessions
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(ids, vec!["s-keep", "s-smooth", "s-desktop"]);
}

#[test]
fn lww_register_prevents_delayed_stale_writer_from_clobbering_newer_same_field_edit() {
    use crate::persistence::{
        load_desktop_prefs, save_desktop_prefs, save_desktop_prefs_three_way_locked_at,
        stamp_changed_desktop_prefs_fields,
    };
    use notoplus_domain::models::{DesktopPrefs, ThemeMode};

    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let prefs_path = temp.path().join("tasks_desktop_prefs.json");

    let base = DesktopPrefs {
        theme_mode: ThemeMode::Dark,
        ui_zoom: 1.0,
        ..DesktopPrefs::default()
    };
    assert!(save_desktop_prefs(&prefs_path, &base).is_ok());

    // Process A edits theme_mode=System & ui_zoom=1.1 at t=1500, but its async save is delayed.
    let mut proc_a = base.clone();
    proc_a.theme_mode = ThemeMode::System;
    proc_a.ui_zoom = 1.1;
    stamp_changed_desktop_prefs_fields(&base, &mut proc_a, 1_500);

    // Process B edits theme_mode=Light & ui_zoom=1.4 later at t=2000 and acquires lock first.
    let mut proc_b = base.clone();
    proc_b.theme_mode = ThemeMode::Light;
    proc_b.ui_zoom = 1.4;
    stamp_changed_desktop_prefs_fields(&base, &mut proc_b, 2_000);
    assert!(save_desktop_prefs_three_way_locked_at(&prefs_path, &base, &proc_b, 2_000).is_ok());

    // Process A finally acquires lock later (t=2050) with its stale t=1500 edits -> MUST NOT clobber!
    assert!(save_desktop_prefs_three_way_locked_at(&prefs_path, &base, &proc_a, 2_050).is_ok());

    let loaded = load_desktop_prefs(&prefs_path).unwrap_or_default();
    assert_eq!(loaded.theme_mode, ThemeMode::Light);
    assert!((loaded.ui_zoom - 1.4).abs() < 0.001);
}

#[test]
fn lww_register_same_millisecond_same_field_conflict_is_commutative() {
    use crate::persistence::{
        merge_desktop_prefs_three_way_at, stamp_changed_desktop_prefs_fields,
    };
    use notoplus_domain::models::{DesktopPrefs, LocaleMode, ThemeMode};

    let base = DesktopPrefs {
        theme_mode: ThemeMode::Dark,
        locale: LocaleMode::Vi,
        ui_zoom: 1.0,
        ..DesktopPrefs::default()
    };

    let mut proc_a = base.clone();
    proc_a.theme_mode = ThemeMode::Light;
    proc_a.ui_zoom = 1.2;
    stamp_changed_desktop_prefs_fields(&base, &mut proc_a, 5_000);

    let mut proc_b = base.clone();
    proc_b.theme_mode = ThemeMode::System;
    proc_b.ui_zoom = 1.5;
    stamp_changed_desktop_prefs_fields(&base, &mut proc_b, 5_000);

    // Order 1: A arrives first, then B merges onto A
    let mut ab = base.clone();
    merge_desktop_prefs_three_way_at(&mut ab, &base, &proc_a, 5_000);
    merge_desktop_prefs_three_way_at(&mut ab, &base, &proc_b, 5_000);

    // Order 2: B arrives first, then A merges onto B
    let mut ba = base.clone();
    merge_desktop_prefs_three_way_at(&mut ba, &base, &proc_b, 5_000);
    merge_desktop_prefs_three_way_at(&mut ba, &base, &proc_a, 5_000);

    // Both delivery orders MUST converge to the exact same values!
    assert_eq!(ab.theme_mode, ba.theme_mode);
    assert!((ab.ui_zoom - ba.ui_zoom).abs() < f32::EPSILON);
    assert_eq!(ab.field_updated_at, ba.field_updated_at);
}

#[test]
fn hlc_preserves_causality_under_60s_cross_device_clock_skew_and_deserializes_legacy_ms() {
    use crate::persistence::{
        merge_desktop_prefs_three_way_hlc, resolve_local_hlc_node_id,
        stamp_changed_desktop_prefs_fields_hlc,
    };
    use notoplus_domain::models::{DesktopPrefs, HlcStamp, ThemeMode};

    // 1. Legacy plain-integer fieldUpdatedAt JSON deserializes cleanly to HlcStamp.
    let legacy: DesktopPrefs = serde_json::from_str(
        r#"{"themeMode":"dark","fieldUpdatedAt":{"themeMode":1700000000000}}"#,
    )
    .unwrap_or_default();
    assert_eq!(
        legacy.field_updated_at.get("themeMode"),
        Some(&HlcStamp {
            wall_ms: 1_700_000_000_000,
            logical: 0,
            node_id: String::new(),
        })
    );

    // 2. Device B has its system clock +60s ahead (t=60_000) and switches theme to Light.
    let initial = DesktopPrefs {
        theme_mode: ThemeMode::System,
        ..DesktopPrefs::default()
    };
    let mut dev_b = initial.clone();
    dev_b.theme_mode = ThemeMode::Light;
    stamp_changed_desktop_prefs_fields_hlc(&initial, &mut dev_b, 60_000, "dev-B");
    assert_eq!(
        dev_b.field_updated_at.get("themeMode"),
        Some(&HlcStamp {
            wall_ms: 60_000,
            logical: 0,
            node_id: "dev-B".to_string(),
        })
    );

    // 3. Device A (clock 60s behind at t=5_000) syncs dev_b, then causally edits theme to Dark.
    let dev_a_base = dev_b.clone();
    let mut dev_a = dev_a_base.clone();
    dev_a.theme_mode = ThemeMode::Dark;
    stamp_changed_desktop_prefs_fields_hlc(&dev_a_base, &mut dev_a, 5_000, "dev-A");
    assert_eq!(
        dev_a.field_updated_at.get("themeMode"),
        Some(&HlcStamp {
            wall_ms: 60_000,
            logical: 1,
            node_id: "dev-A".to_string(),
        })
    );

    // 4. Merging Device A's causally newer edit onto Device B's state MUST win despite -55s skew!
    let mut converged = dev_b.clone();
    merge_desktop_prefs_three_way_hlc(&mut converged, &initial, &dev_a, 5_000, "dev-A");
    assert_eq!(converged.theme_mode, ThemeMode::Dark);

    // 5. Reverse delivery order converges identically.
    let mut reverse = dev_a.clone();
    merge_desktop_prefs_three_way_hlc(&mut reverse, &initial, &dev_b, 60_000, "dev-B");
    assert_eq!(reverse.theme_mode, ThemeMode::Dark);
    assert_eq!(converged.field_updated_at, reverse.field_updated_at);

    // 6. Local node ID is stable across calls in the same directory.
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let prefs_path = temp.path().join("tasks_desktop_prefs.json");
    let id1 = resolve_local_hlc_node_id(&prefs_path);
    let id2 = resolve_local_hlc_node_id(&prefs_path);
    assert_ne!(id1, "");
    assert_eq!(id1, id2);
}

#[test]
fn recover_stale_workspace_tasks_path_falls_back_only_when_manifest_target_missing() {
    use crate::manifest::recover_stale_workspace_tasks_path;

    let Ok(temp) = tempfile::tempdir() else {
        return;
    };
    let manifest_root = temp.path().join("com.localnote.app");
    let live_tasks = temp
        .path()
        .join("NotoTasks")
        .join("vault")
        .join("task")
        .join("tasks.json");
    assert!(
        live_tasks
            .parent()
            .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
    );
    assert!(std::fs::write(&live_tasks, "{}").is_ok());

    // Case 1: manifest points to deleted temp directory -> recovers to live NotoTasks tasks.json
    let stale_tasks = temp
        .path()
        .join("deleted_tmp")
        .join("task")
        .join("tasks.json");
    assert!(std::fs::create_dir_all(&manifest_root).is_ok());
    let manifest_json = format!(
        "{{\"accountId\":\"local-offline\",\"accountName\":\"Local\",\"workspaceDir\":\"deleted_tmp\",\"tasksPath\":{},\"theme\":\"dark\",\"locale\":\"vi\",\"updatedAt\":1}}",
        serde_json::to_string(&stale_tasks.display().to_string()).unwrap_or_default()
    );
    assert!(std::fs::write(manifest_root.join("active_workspace.json"), manifest_json).is_ok());

    let resolved_stale = recover_stale_workspace_tasks_path(
        resolve_workspace_from_root(&manifest_root),
        &live_tasks,
    );
    assert_eq!(resolved_stale.tasks_path, live_tasks);

    // Case 2: manifest points to an existing valid custom vault -> stays untouched
    let custom_tasks = temp
        .path()
        .join("custom_vault")
        .join("task")
        .join("tasks.json");
    assert!(
        custom_tasks
            .parent()
            .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
    );
    assert!(std::fs::write(&custom_tasks, "{}").is_ok());
    let valid_json = format!(
        "{{\"accountId\":\"local-offline\",\"accountName\":\"Local\",\"workspaceDir\":\"custom_vault\",\"tasksPath\":{},\"theme\":\"dark\",\"locale\":\"vi\",\"updatedAt\":2}}",
        serde_json::to_string(&custom_tasks.display().to_string()).unwrap_or_default()
    );
    assert!(std::fs::write(manifest_root.join("active_workspace.json"), valid_json).is_ok());

    let resolved_valid = recover_stale_workspace_tasks_path(
        resolve_workspace_from_root(&manifest_root),
        &live_tasks,
    );
    assert_eq!(resolved_valid.tasks_path, custom_tasks);
}
