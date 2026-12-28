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

#[test]
fn vault_isolation_separates_profiles_claims_legacy_once_and_merges_safely() {
    use crate::persistence::{load_tasks_snapshot, save_tasks_snapshot};
    use crate::vault_isolation::{
        VaultProfileKey, claim_legacy_vault_if_unowned, inspect_vault_data,
        merge_local_vault_into_target, vault_dir_for_profile,
    };
    use notoplus_domain::models::{ProjectRecord, TaskRecord, TasksFileSnapshot};

    let Ok(temp) = tempfile::tempdir() else {
        return;
    };
    let data_dir = temp.path();

    let v_local = vault_dir_for_profile(data_dir, &VaultProfileKey::Local);
    let v_gg_a = vault_dir_for_profile(data_dir, &VaultProfileKey::Google("sub-alice".to_string()));
    let v_gg_b = vault_dir_for_profile(data_dir, &VaultProfileKey::Google("sub-bob".to_string()));
    let v_pc_1 = vault_dir_for_profile(data_dir, &VaultProfileKey::PCloud(1001));
    let v_pc_2 = vault_dir_for_profile(data_dir, &VaultProfileKey::PCloud(2002));
    assert_ne!(v_local, v_gg_a);
    assert_ne!(v_gg_a, v_gg_b);
    assert_ne!(v_pc_1, v_pc_2);
    assert_ne!(v_gg_a, v_pc_1);

    let legacy = data_dir.join("vault");
    let mut alice_snap = TasksFileSnapshot::default();
    alice_snap.tasks.push(TaskRecord {
        id: "alice-1".to_string(),
        title: "Alice secret task".to_string(),
        ..TaskRecord::default()
    });
    assert!(save_tasks_snapshot(&legacy.join("task/tasks.json"), &alice_snap).is_ok());

    assert_eq!(
        claim_legacy_vault_if_unowned(&legacy, &v_gg_a, "google_alice").ok(),
        Some(true)
    );
    assert_eq!(
        claim_legacy_vault_if_unowned(&legacy, &v_gg_b, "google_bob").ok(),
        Some(false)
    );
    assert_eq!(
        inspect_vault_data(&v_gg_a).map(|s| s.task_count).ok(),
        Some(1)
    );
    assert_eq!(
        inspect_vault_data(&v_gg_b).map(|s| s.task_count).ok(),
        Some(0)
    );

    let mut local_snap = TasksFileSnapshot::default();
    local_snap.tasks.push(TaskRecord {
        id: "local-1".to_string(),
        title: "Local offline task".to_string(),
        ..TaskRecord::default()
    });
    local_snap.projects.push(ProjectRecord {
        id: "p-local".to_string(),
        name: "Local Proj".to_string(),
        ..ProjectRecord::default()
    });
    assert!(save_tasks_snapshot(&v_local.join("task/tasks.json"), &local_snap).is_ok());
    let summary = inspect_vault_data(&v_local).unwrap_or_default();
    assert!(summary.has_meaningful_data());
    assert_eq!((summary.task_count, summary.project_count), (1, 1));

    let merged = merge_local_vault_into_target(&v_local, &v_gg_b, 5000).unwrap_or_default();
    assert_eq!(merged.tasks.len(), 1);
    assert_eq!(merged.projects.len(), 1);
    assert_eq!(
        load_tasks_snapshot(&v_local.join("task/tasks.json"))
            .map(|s| s.tasks.len())
            .ok(),
        Some(1)
    );
}

#[test]
fn rotating_backups_retain_n_newest_and_wipe_protects_local_vault() {
    use crate::persistence::save_tasks_snapshot;
    use crate::vault_isolation::{
        VaultProfileKey, create_rotating_tasks_backup, vault_dir_for_profile,
        wipe_cloud_profile_vault_cache,
    };
    use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};

    let Ok(temp) = tempfile::tempdir() else {
        return;
    };
    let data_dir = temp.path();
    let v_local = vault_dir_for_profile(data_dir, &VaultProfileKey::Local);
    let v_gg_a = vault_dir_for_profile(data_dir, &VaultProfileKey::Google("sub-alice".to_string()));
    assert!(
        save_tasks_snapshot(
            &v_local.join("task/tasks.json"),
            &TasksFileSnapshot::default()
        )
        .is_ok()
    );

    for i in 0..5 {
        let mut s = TasksFileSnapshot::default();
        s.tasks.push(TaskRecord {
            id: format!("bk-{i}"),
            title: format!("Backup rev {i}"),
            ..TaskRecord::default()
        });
        assert!(save_tasks_snapshot(&v_gg_a.join("task/tasks.json"), &s).is_ok());
        assert!(
            create_rotating_tasks_backup(&v_gg_a, 3)
                .ok()
                .flatten()
                .is_some()
        );
    }
    let backups: Vec<_> = std::fs::read_dir(v_gg_a.join(".localnote/backups"))
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    assert_eq!(backups.len(), 3);

    assert_eq!(
        wipe_cloud_profile_vault_cache(data_dir, &VaultProfileKey::Local).ok(),
        Some(false)
    );
    assert!(v_local.join("task/tasks.json").is_file());
    assert_eq!(
        wipe_cloud_profile_vault_cache(data_dir, &VaultProfileKey::Google("sub-alice".to_string()))
            .ok(),
        Some(true)
    );
    assert!(!v_gg_a.exists());
    // Re-wiping missing cloud directory returns Ok(false) cleanly.
    assert_eq!(
        wipe_cloud_profile_vault_cache(data_dir, &VaultProfileKey::Google("sub-alice".to_string()))
            .ok(),
        Some(false)
    );
}

#[test]
fn vault_isolation_owner_tags_summary_boundaries_and_lww_merge_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::persistence::save_tasks_snapshot;
    use crate::vault_isolation::{
        VaultDataSummary, VaultProfileKey, merge_local_vault_into_target, vault_dir_for_profile,
    };
    use notoplus_domain::models::{TaskRecord, TasksFileSnapshot, TombstonesRecord};

    assert_eq!(VaultProfileKey::Local.owner_tag(), "local");
    assert_eq!(VaultProfileKey::PCloud(42).owner_tag(), "pcloud:42");
    let gg_tag = VaultProfileKey::Google("sub-123".to_string()).owner_tag();
    assert!(gg_tag.starts_with("google:") && gg_tag.len() == "google:".len() + 16);

    assert!(!VaultDataSummary::default().has_meaningful_data());
    for summary in [
        VaultDataSummary {
            task_count: 1,
            ..VaultDataSummary::default()
        },
        VaultDataSummary {
            project_count: 1,
            ..VaultDataSummary::default()
        },
        VaultDataSummary {
            habit_count: 1,
            ..VaultDataSummary::default()
        },
        VaultDataSummary {
            focus_count: 1,
            ..VaultDataSummary::default()
        },
    ] {
        assert!(summary.has_meaningful_data());
    }

    let temp = tempfile::tempdir()?;
    let data_dir = temp.path();
    let v_local = vault_dir_for_profile(data_dir, &VaultProfileKey::Local);
    let v_cloud = vault_dir_for_profile(data_dir, &VaultProfileKey::PCloud(77));

    let mut dst_snap = TasksFileSnapshot::default();
    dst_snap.tasks.push(TaskRecord {
        id: "shared-1".to_string(),
        title: "Older cloud title".to_string(),
        updated_at: 1_000,
        ..TaskRecord::default()
    });
    dst_snap.tasks.push(TaskRecord {
        id: "deleted-in-local".to_string(),
        title: "Should be removed by tombstone".to_string(),
        updated_at: 1_000,
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&v_cloud.join("task/tasks.json"), &dst_snap)?;

    let mut src_snap = TasksFileSnapshot::default();
    src_snap.tasks.push(TaskRecord {
        id: "shared-1".to_string(),
        title: "Newer local title".to_string(),
        updated_at: 2_000,
        ..TaskRecord::default()
    });
    let mut tombs = TombstonesRecord::default();
    tombs.tasks.insert("deleted-in-local".to_string(), 3_000);
    src_snap.tombstones = Some(tombs);
    src_snap
        .extra
        .insert("customKey".to_string(), serde_json::json!("preserved"));
    save_tasks_snapshot(&v_local.join("task/tasks.json"), &src_snap)?;

    let merged = merge_local_vault_into_target(&v_local, &v_cloud, 4_000)?;
    assert_eq!(merged.tasks.len(), 1);
    assert_eq!(merged.tasks[0].title, "Newer local title");
    assert_eq!(
        merged.extra.get("customKey"),
        Some(&serde_json::json!("preserved"))
    );
    assert_eq!(
        merged
            .tombstones
            .as_ref()
            .and_then(|t| t.tasks.get("deleted-in-local")),
        Some(&3_000)
    );
    assert!(
        std::fs::read_dir(v_cloud.join(".localnote/backups"))?
            .flatten()
            .count()
            >= 1
    );
    Ok(())
}

#[test]
fn rapid_backup_burst_onboarding_marker_and_claimed_legacy_fallback_guard_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::manifest::{recover_stale_workspace_tasks_path, resolve_workspace_from_root};
    use crate::persistence::{load_tasks_snapshot, save_tasks_snapshot};
    use crate::vault_isolation::{
        PendingOnboardingMarker, VaultProfileKey, claim_legacy_vault_if_unowned,
        clear_pending_onboarding_marker, create_rotating_tasks_backup, is_legacy_vault_claimed,
        load_pending_onboarding_marker, resolve_nototasks_fallback_vault_dir,
        save_pending_onboarding_marker, vault_dir_for_profile,
    };
    use notoplus_domain::models::{TaskRecord, TasksFileSnapshot};

    let temp = tempfile::tempdir()?;
    let data_dir = temp.path();
    let v_local = vault_dir_for_profile(data_dir, &VaultProfileKey::Local);
    let v_cloud = vault_dir_for_profile(data_dir, &VaultProfileKey::PCloud(77));
    save_tasks_snapshot(
        &v_local.join("task/tasks.json"),
        &TasksFileSnapshot::default(),
    )?;

    let backups_dir = v_cloud.join(".localnote/backups");
    std::fs::create_dir_all(&backups_dir)?;
    let unrelated_txt = backups_dir.join("README.txt");
    let unrelated_json = backups_dir.join("other.json");
    std::fs::write(&unrelated_txt, b"keep-me")?;
    std::fs::write(&unrelated_json, b"{}")?;
    for i in 0..8_u32 {
        let mut s = TasksFileSnapshot::default();
        s.tasks.push(TaskRecord {
            id: format!("burst-{i}"),
            title: format!("Burst {i}"),
            ..TaskRecord::default()
        });
        save_tasks_snapshot(&v_cloud.join("task/tasks.json"), &s)?;
        let created = create_rotating_tasks_backup(&v_cloud, 3)?
            .ok_or("Expected backup path during burst")?;
        assert!(created.is_file());
    }
    assert!(unrelated_txt.is_file());
    assert!(unrelated_json.is_file());
    let mut kept_backups: Vec<std::path::PathBuf> = std::fs::read_dir(&backups_dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("tasks_"))
                && p.extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        })
        .collect();
    kept_backups.sort();
    assert_eq!(kept_backups.len(), 3);
    assert!(std::fs::read_to_string(&kept_backups[2])?.contains("Burst 7"));

    let marker = PendingOnboardingMarker {
        account_label: "alice@example.com".to_string(),
        provider_wire: "google_drive".to_string(),
        target_key: VaultProfileKey::Google("sub-alice".to_string()),
        local_vault_dir: v_local.clone(),
        target_vault_dir: v_cloud,
    };
    save_pending_onboarding_marker(data_dir, &marker)?;
    assert_eq!(load_pending_onboarding_marker(data_dir), Some(marker));
    clear_pending_onboarding_marker(data_dir)?;
    assert_eq!(load_pending_onboarding_marker(data_dir), None);

    let legacy = data_dir.join("vault");
    save_tasks_snapshot(
        &legacy.join("task/tasks.json"),
        &TasksFileSnapshot::default(),
    )?;
    let claimed_target = vault_dir_for_profile(data_dir, &VaultProfileKey::Google("sub-a".into()));
    assert!(claim_legacy_vault_if_unowned(
        &legacy,
        &claimed_target,
        "google:a"
    )?);
    assert!(is_legacy_vault_claimed(&legacy));
    let manifest_root = temp.path().join("manifest_root");
    let resolved = resolve_workspace_from_root(&manifest_root);
    let recovered = recover_stale_workspace_tasks_path(resolved, &legacy.join("task/tasks.json"));
    assert_ne!(recovered.tasks_path, legacy.join("task/tasks.json"));
    assert_eq!(resolve_nototasks_fallback_vault_dir(data_dir), v_local);
    let _ = load_tasks_snapshot(&v_local.join("task/tasks.json"))?;
    Ok(())
}

#[test]
fn vault_isolation_fallback_and_marker_error_classification_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::persistence::save_tasks_snapshot;
    use crate::vault_isolation::{
        VaultProfileKey, classify_claim_marker_open_error, clear_pending_onboarding_marker,
        merge_local_vault_into_target, resolve_nototasks_fallback_vault_dir, vault_dir_for_profile,
    };
    use notoplus_domain::models::TasksFileSnapshot;

    let temp = tempfile::tempdir()?;
    let root = temp.path();

    clear_pending_onboarding_marker(root)?;
    let bad_marker_dir = root.join("marker_err_case");
    std::fs::create_dir_all(bad_marker_dir.join("pending_cloud_onboarding.json"))?;
    assert!(clear_pending_onboarding_marker(&bad_marker_dir).is_err());

    let fake_marker = root.join("vault_migrated_owner.txt");
    assert!(!classify_claim_marker_open_error(
        &fake_marker,
        std::io::Error::new(std::io::ErrorKind::AlreadyExists, "exists"),
    )?);
    assert!(
        classify_claim_marker_open_error(
            &fake_marker,
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
        )
        .is_err()
    );

    let local_profile = vault_dir_for_profile(root, &VaultProfileKey::Local);
    assert_eq!(resolve_nototasks_fallback_vault_dir(root), local_profile);

    let legacy = root.join("vault");
    save_tasks_snapshot(
        &legacy.join("task/tasks.json"),
        &TasksFileSnapshot::default(),
    )?;
    assert_eq!(resolve_nototasks_fallback_vault_dir(root), legacy);

    std::fs::create_dir_all(legacy.join(".localnote"))?;
    std::fs::write(legacy.join(".localnote/vault_migrated_owner.txt"), "local")?;
    assert_eq!(resolve_nototasks_fallback_vault_dir(root), local_profile);

    let custom_empty = root.join("custom_empty_vault");
    std::fs::create_dir_all(&custom_empty)?;
    std::fs::write(
        root.join("active_vault_dir.txt"),
        custom_empty.to_string_lossy().as_bytes(),
    )?;
    assert_eq!(resolve_nototasks_fallback_vault_dir(root), custom_empty);

    let v_same = root.join("same_vault");
    save_tasks_snapshot(
        &v_same.join("task/tasks.json"),
        &TasksFileSnapshot::default(),
    )?;
    let _ = merge_local_vault_into_target(&v_same, &v_same, 1_000)?;
    assert!(!v_same.join(".localnote/backups").exists());
    Ok(())
}

#[test]
fn vault_isolation_lww_tiebreak_resurrection_and_prune_math_work()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::persistence::save_tasks_snapshot;
    use crate::vault_isolation::{create_rotating_tasks_backup, merge_local_vault_into_target};
    use notoplus_domain::models::{ProjectRecord, TaskRecord, TasksFileSnapshot, TombstonesRecord};

    let temp = tempfile::tempdir()?;
    let root = temp.path();

    let v_src = root.join("src_lww");
    let v_dst = root.join("dst_lww");
    let mut dst_snap = TasksFileSnapshot::default();
    dst_snap.tasks.push(TaskRecord {
        id: "resurrected".to_string(),
        title: "Old dst".to_string(),
        updated_at: 100,
        ..TaskRecord::default()
    });
    dst_snap.tasks.push(TaskRecord {
        id: "tie".to_string(),
        title: "Dst tie".to_string(),
        updated_at: 500,
        ..TaskRecord::default()
    });
    dst_snap.tasks.push(TaskRecord {
        id: "exact-tomb".to_string(),
        title: "Exact tomb".to_string(),
        updated_at: 300,
        ..TaskRecord::default()
    });
    dst_snap.projects.push(ProjectRecord {
        id: "proj-exact-tomb".to_string(),
        name: "Deleted Project".to_string(),
        updated_at: Some(300),
        ..ProjectRecord::default()
    });
    save_tasks_snapshot(&v_dst.join("task/tasks.json"), &dst_snap)?;

    let mut src_snap = TasksFileSnapshot::default();
    src_snap.tasks.push(TaskRecord {
        id: "resurrected".to_string(),
        title: "Resurrected src".to_string(),
        updated_at: 200,
        ..TaskRecord::default()
    });
    src_snap.tasks.push(TaskRecord {
        id: "tie".to_string(),
        title: "Src tie".to_string(),
        updated_at: 500,
        ..TaskRecord::default()
    });
    let mut tombs = TombstonesRecord::default();
    tombs.tasks.insert("resurrected".to_string(), 50);
    tombs.tasks.insert("exact-tomb".to_string(), 300);
    tombs.projects.insert("proj-exact-tomb".to_string(), 300);
    src_snap.tombstones = Some(tombs);
    save_tasks_snapshot(&v_src.join("task/tasks.json"), &src_snap)?;

    let merged = merge_local_vault_into_target(&v_src, &v_dst, 9_000)?;
    assert_eq!(merged.tasks.len(), 2);
    assert_eq!(merged.projects.len(), 0);
    assert_eq!(
        merged
            .tasks
            .iter()
            .find(|t| t.id == "resurrected")
            .map(|t| t.title.as_str()),
        Some("Resurrected src")
    );
    assert_eq!(
        merged
            .tasks
            .iter()
            .find(|t| t.id == "tie")
            .map(|t| t.title.as_str()),
        Some("Dst tie")
    );
    assert!(merged.tasks.iter().all(|t| t.id != "exact-tomb"));

    let v_bk = root.join("bk_math");
    save_tasks_snapshot(&v_bk.join("task/tasks.json"), &TasksFileSnapshot::default())?;
    let bk_dir = v_bk.join(".localnote/backups");
    std::fs::create_dir_all(&bk_dir)?;
    for i in 1..=5_u32 {
        std::fs::write(bk_dir.join(format!("tasks_20200101_00000{i}.json")), b"{}")?;
    }
    assert!(create_rotating_tasks_backup(&v_bk, 2)?.is_some());
    let remaining = std::fs::read_dir(&bk_dir)?.flatten().count();
    assert_eq!(remaining, 2);
    Ok(())
}
