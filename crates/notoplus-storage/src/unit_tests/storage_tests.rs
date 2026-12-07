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
fn markdown_frontmatter_roundtrip_preserves_unknown_yaml_fields_losslessly() {
    let raw = "---\nid: note-abc\ntitle: Ghi chú kiến trúc\ncustomPluginMeta:\n  pinned: true\n  weight: 42\ntags:\n  - rust\n  - architecture\n---\n\nNội dung chính liên kết [[Tài liệu đích]] #sprint1";
    let parsed = crate::parse_markdown_note("fallback", "Arch/note-abc.md", "Arch", raw, 100);
    assert!(parsed.is_ok());
    let Ok(mut doc) = parsed else { return };
    assert_eq!(doc.meta.title, "Ghi chú kiến trúc");
    assert_eq!(doc.outgoing_links.len(), 1);
    assert_eq!(doc.outgoing_links[0].target_title, "Tài liệu đích");
    assert_eq!(doc.inline_tags, vec!["sprint1".to_string()]);
    assert!(doc.frontmatter_extra.contains_key("customPluginMeta"));

    doc.meta.is_favorite = Some(true);
    let serialized = crate::serialize_markdown_note(&doc);
    assert!(serialized.is_ok());
    let out = serialized.unwrap_or_default();
    assert!(out.contains("customPluginMeta:"));
    assert!(out.contains("weight: 42"));
    assert!(out.contains("isFavorite: true"));
    assert!(out.contains("[[Tài liệu đích]]"));
}

#[test]
fn fts5_search_vietnamese_backlinks_tags_and_incremental_reindex() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());

    let target = crate::create_markdown_note(
        &vault,
        Some("Work"),
        "Kế hoạch Đồng Bộ Tiếng Việt",
        "Chi tiết kiến trúc Local-First cho Windows. #sync #core",
    );
    assert!(target.is_ok());
    let Ok(target_doc) = target else { return };

    let linker_body = format!(
        "Tham khảo [[{}]] và [[{}|{}]] #review",
        target_doc.meta.title, target_doc.meta.title, target_doc.meta.id
    );
    let linker = crate::create_markdown_note(&vault, None, "Nhật ký họp tuần", &linker_body);
    assert!(linker.is_ok());
    let Ok(linker_doc) = linker else { return };

    // Also include a legacy BlockNote JSON file to verify cross-format indexing.
    let legacy_path = vault.join("Workspace").join("note-legacy99.json");
    let legacy_json = r#"[{"id":"b1","type":"paragraph","content":[{"type":"text","text":"Legacy Vietnamese kiến trúc","styles":{}}]}]"#;
    assert!(std::fs::write(&legacy_path, legacy_json).is_ok());

    let idx_res = crate::VaultSearchIndex::open_for_vault(&vault);
    assert!(idx_res.is_ok());
    let Ok(mut idx) = idx_res else { return };

    let synced_first = idx.sync_vault(&vault).unwrap_or(0);
    assert_eq!(synced_first, 3);
    // Running immediately again without changes should do 0 work.
    assert_eq!(idx.sync_vault(&vault).unwrap_or(99), 0);

    // Accent-insensitive Vietnamese search matches accented note cleanly.
    let hits = idx.search("ke hoach dong bo", 10).unwrap_or_default();
    assert!(!hits.is_empty());
    assert_eq!(hits[0].note_id, target_doc.meta.id);

    let backlinks = idx
        .incoming_backlinks(&target_doc.meta.id, &target_doc.meta.title)
        .unwrap_or_default();
    assert!(!backlinks.is_empty());
    assert_eq!(backlinks[0].source_note_id, linker_doc.meta.id);

    let tagged = idx.notes_with_tag("sync").unwrap_or_default();
    assert_eq!(tagged, vec![target_doc.meta.id.clone()]);

    // Trashing linker note triggers incremental removal from active search + backlinks.
    assert!(crate::set_markdown_note_trashed(&vault, &linker_doc.meta.rel_path, true).is_ok());
    let resynced = idx.sync_vault(&vault).unwrap_or(0);
    assert_eq!(resynced, 1);
    let backlinks_after = idx
        .incoming_backlinks(&target_doc.meta.id, &target_doc.meta.title)
        .unwrap_or_default();
    assert!(backlinks_after.is_empty());

    let summary = crate::summarize_vault(&vault).unwrap_or_default();
    assert_eq!(summary.total_notes, 2);
    assert_eq!(summary.trashed_notes, 1);
    assert_eq!(summary.total_folders, 1);
}

#[test]
fn markdown_parser_handles_windows_crlf_and_empty_frontmatter() {
    let crlf_raw = "---\r\nid: crlf-1\r\ntitle: Windows CRLF Note\r\ncustomFlag: yes-keep\r\n---\r\n\r\nBody line 1\r\nBody line 2";
    let parsed = crate::parse_markdown_note("fb", "crlf-1.md", "default", crlf_raw, 500);
    assert!(parsed.is_ok());
    let Ok(doc) = parsed else { return };
    assert_eq!(doc.meta.id, "crlf-1");
    assert_eq!(doc.meta.title, "Windows CRLF Note");
    assert_eq!(
        doc.frontmatter_extra
            .get("customFlag")
            .and_then(serde_json::Value::as_str),
        Some("yes-keep")
    );
    assert!(doc.body_markdown.starts_with("Body line 1"));

    let empty_fm = "---\r\n---\r\n# Heading Fallback\r\nContent";
    let parsed_empty = crate::parse_markdown_note("empty-id", "empty.md", "default", empty_fm, 700);
    assert!(parsed_empty.is_ok());
    let Ok(empty_doc) = parsed_empty else { return };
    assert_eq!(empty_doc.meta.title, "Heading Fallback");
}

#[test]
fn fts5_reindexes_external_body_edit_with_same_updated_at_and_finds_deep_snippet() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());

    let filler = "Đoạn mở đầu dài để kiểm tra trích đoạn sâu trong ghi chú. ".repeat(12);
    let note_path = vault.join("Workspace").join("deep-note.md");
    let v1 = format!(
        "---\nid: deep-1\ntitle: Tài liệu dài\nupdatedAt: 1000\n---\n\n{filler}\nTừ khóa cũ nằm cuối tài liệu."
    );
    assert!(std::fs::write(&note_path, v1).is_ok());

    let idx_res = crate::VaultSearchIndex::open_for_vault(&vault);
    assert!(idx_res.is_ok());
    let Ok(mut idx) = idx_res else { return };
    assert_eq!(idx.sync_vault(&vault).unwrap_or(0), 1);

    // Edit body externally WITHOUT changing updatedAt in YAML frontmatter.
    let v2 = format!(
        "---\nid: deep-1\ntitle: Tài liệu dài\nupdatedAt: 1000\n---\n\n{filler}\nKết luận chiến lược bảo mật mới nằm cuối bài."
    );
    assert!(std::fs::write(&note_path, v2).is_ok());
    assert_eq!(idx.sync_vault(&vault).unwrap_or(0), 1);

    let hits = idx.search("chien luoc bao mat", 5).unwrap_or_default();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].note_id, "deep-1");
    assert!(
        crate::normalize_search_text(&hits[0].snippet).contains("chien luoc bao mat"),
        "Expected deep snippet to contain matched phrase, got: {}",
        hits[0].snippet
    );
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
fn diary_argon2_pin_lock_and_clear() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());

    assert!(!crate::is_diary_pin_configured(&vault));
    assert!(crate::verify_diary_pin(&vault, "anything").unwrap_or(false));

    assert!(crate::set_diary_pin(&vault, "2468").is_ok());
    assert!(crate::is_diary_pin_configured(&vault));
    let raw_lock = std::fs::read_to_string(vault.join(".localnote").join("diary_lock.json"))
        .unwrap_or_default();
    assert!(!raw_lock.contains("2468"));
    assert!(raw_lock.contains("$argon2id$"));

    assert!(!crate::verify_diary_pin(&vault, "0000").unwrap_or(true));
    assert!(crate::verify_diary_pin(&vault, "2468").unwrap_or(false));
    assert!(!crate::clear_diary_pin(&vault, "9999").unwrap_or(true));
    assert!(crate::clear_diary_pin(&vault, "2468").unwrap_or(false));
    assert!(!crate::is_diary_pin_configured(&vault));
}

#[test]
fn diary_markdown_and_legacy_json_roundtrip() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());

    let entry = notoplus_domain::models::DiaryEntry {
        id: "d-2026-12-06".to_string(),
        title: "Ngày làm việc tập trung".to_string(),
        emotion: "happy".to_string(),
        weather: Some("cloudy".to_string()),
        location: Some(serde_json::json!({ "name": "Hồ Chí Minh" })),
        tags: vec!["dev".to_string()],
        created_at: 2_000,
        updated_at: 2_100,
        body_markdown: "# Tóm tắt\n\nHoàn thành Phase 4 Storage.".to_string(),
        extra: std::collections::BTreeMap::new(),
    };
    assert!(crate::save_diary_entry_atomic(&vault, &entry).is_ok());

    let legacy_json = r#"{"id":"d-legacy","title":"Nhật ký cũ","createdAt":1000,"updatedAt":1000,"bodyMarkdown":"Dữ liệu JSON legacy"}"#;
    assert!(std::fs::write(vault.join("diary").join("d-legacy.json"), legacy_json).is_ok());

    let entries = crate::list_diary_entries(&vault).unwrap_or_default();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].id, "d-2026-12-06");
    assert_eq!(entries[1].id, "d-legacy");
    assert_eq!(entries[0].emotion, "happy");
}

#[test]
fn notes_folders_move_favorite_templates_and_permanent_delete() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());

    assert!(crate::create_workspace_folder(&vault, None, "Projects").is_ok());
    let tpl = crate::save_markdown_template(
        &vault,
        "Weekly Review",
        "## Wins\n- Item\n\n## Next\n- Plan",
    );
    assert!(tpl.is_ok());
    let templates = crate::list_templates(&vault).unwrap_or_default();
    assert_eq!(templates.len(), 1);
    assert_eq!(templates[0].meta.title, "Weekly Review");

    let created =
        crate::create_note_from_template(&vault, None, "Tuần 49", &templates[0].body_markdown);
    assert!(created.is_ok());
    let Ok(note) = created else { return };

    let moved_rel = crate::move_workspace_entry(&vault, &note.meta.rel_path, Some("Projects"))
        .unwrap_or_default();
    assert!(moved_rel.starts_with("Projects/"));

    let fav = crate::toggle_markdown_note_favorite(&vault, &moved_rel);
    assert!(fav.is_ok());
    assert_eq!(fav.ok().and_then(|d| d.meta.is_favorite), Some(true));

    let updated = crate::update_markdown_note_content(
        &vault,
        &moved_rel,
        "Tuần 49 (Đã cập nhật)",
        "# Updated\n\nBody text",
    );
    assert!(updated.is_ok());
    assert_eq!(
        crate::read_note_document(&vault, &moved_rel)
            .ok()
            .map(|d| d.meta.title),
        Some("Tuần 49 (Đã cập nhật)".to_string())
    );

    assert!(crate::delete_markdown_note_permanently(&vault, &moved_rel).is_ok());
    assert!(crate::read_note_document(&vault, &moved_rel).is_err());
}

#[test]
fn move_workspace_entry_handles_noop_and_rejects_overwrite() {
    let temp_res = tempfile::tempdir();
    assert!(temp_res.is_ok());
    let Ok(temp) = temp_res else { return };
    let vault = temp.path().join("Vault");
    assert!(crate::ensure_vault_structure(&vault).is_ok());
    assert!(crate::create_workspace_folder(&vault, None, "Projects").is_ok());

    let root_dup = vault.join("Workspace").join("duplicate.md");
    let proj_dup = vault
        .join("Workspace")
        .join("Projects")
        .join("duplicate.md");
    assert!(std::fs::write(&root_dup, "# Root copy").is_ok());
    assert!(std::fs::write(&proj_dup, "# Existing target").is_ok());

    assert_eq!(
        crate::move_workspace_entry(&vault, "Projects/duplicate.md", Some("Projects"))
            .unwrap_or_default(),
        "Projects/duplicate.md"
    );
    assert!(crate::move_workspace_entry(&vault, "duplicate.md", Some("Projects")).is_err());
    assert!(
        std::fs::read_to_string(&proj_dup)
            .unwrap_or_default()
            .contains("Existing target")
    );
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
