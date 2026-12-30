use crate::google_tasks_client::{
    GoogleListTasksOptions, GoogleTaskListResource, GoogleTaskMutationPayload, GoogleTaskResource,
    GoogleTasksApi,
};
use crate::google_tasks_mapper::{
    extract_iso_naive_date, format_local_date_to_google_due, parse_google_due_to_local_schedule,
};
use crate::google_tasks_sync::{
    GoogleTaskLinkEntry, GoogleTaskListMapping, GoogleTaskTargetType, GoogleTasksSyncConfig,
    GoogleTasksSyncInput, sync_google_tasks_two_way,
};
use crate::reconciler::{TOMBSTONE_TTL_MS, reconcile_tasks_sync_data};
use crate::{SyncError, SyncResult};
use chrono::{Local, NaiveDate, TimeZone};
use notoplus_domain::dedup::build_deterministic_google_task_local_id;
use notoplus_domain::models::{TaskRecord, TasksFileSnapshot, TombstonesRecord};
use parking_lot::Mutex;
use serde_json::json;
use std::collections::{BTreeMap, HashMap};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_task(id: &str, title: &str, updated_at: i64) -> TaskRecord {
    TaskRecord {
        id: id.to_string(),
        title: title.to_string(),
        updated_at,
        created_at: updated_at - 1_000,
        ..TaskRecord::default()
    }
}

#[test]
fn drive_v2_reconcile_merges_lww_expires_90d_tombstones_and_keeps_extra() -> TestResult {
    let now_ms = 1_750_000_000_000_i64;
    let expired_ts = now_ms - TOMBSTONE_TTL_MS - 1_000;
    let fresh_ts = now_ms - 60_000;

    let mut local_extra = BTreeMap::new();
    local_extra.insert("customSyncField".to_string(), json!("keep-me"));
    let mut local_task = make_task("t1", "Local older", 10_000);
    local_task.extra = local_extra;

    let mut remote_task = make_task("t1", "Remote winner", 20_000);
    remote_task.google_task_id = Some("gt-1".to_string());
    remote_task.google_task_list_id = Some("list-a".to_string());

    let local = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 25_000,
        tasks: vec![
            local_task,
            make_task("t-deleted-fresh", "Should die", fresh_ts - 5_000),
        ],
        tombstones: Some(TombstonesRecord {
            tasks: HashMap::from([("t-expired".to_string(), expired_ts)]),
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let remote = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 30_000,
        tasks: vec![remote_task, make_task("t-remote-new", "From phone", 18_000)],
        tombstones: Some(TombstonesRecord {
            tasks: HashMap::from([("t-deleted-fresh".to_string(), fresh_ts)]),
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let res = reconcile_tasks_sync_data(&local, Some(&remote), now_ms);
    assert!(res.should_save_local);
    let t1 = res
        .merged
        .tasks
        .iter()
        .find(|t| t.id == "t1")
        .ok_or("missing t1")?;
    assert_eq!(t1.title, "Remote winner");
    assert_eq!(t1.google_task_id.as_deref(), Some("gt-1"));
    assert!(res.merged.tasks.iter().any(|t| t.id == "t-remote-new"));
    assert!(!res.merged.tasks.iter().any(|t| t.id == "t-deleted-fresh"));

    let tombs = res.merged.tombstones.as_ref().ok_or("missing tombstones")?;
    assert!(!tombs.tasks.contains_key("t-expired"));
    assert_eq!(tombs.tasks.get("t-deleted-fresh"), Some(&fresh_ts));

    let same_again = reconcile_tasks_sync_data(&res.merged, Some(&res.merged), now_ms);
    assert!(!same_again.should_push_remote);
    assert!(!same_again.should_save_local);
    Ok(())
}

#[test]
fn google_due_date_mapper_avoids_timezone_shift_and_preserves_time() -> TestResult {
    let date = extract_iso_naive_date(Some("2026-11-24T00:00:00.000Z"))
        .ok_or("failed to parse iso date")?;
    assert_eq!(
        date,
        NaiveDate::from_ymd_opt(2026, 11, 24).ok_or("bad date")?
    );

    let local_with_time = Local
        .with_ymd_and_hms(2026, 11, 20, 14, 45, 30)
        .single()
        .ok_or("bad local time")?
        .timestamp_millis();

    let (mapped_ts, kept_time) = parse_google_due_to_local_schedule(
        Some("2026-11-24T00:00:00.000Z"),
        Some(local_with_time),
        true,
    );
    assert!(kept_time);
    let dt = Local
        .timestamp_millis_opt(mapped_ts.ok_or("missing mapped ts")?)
        .single()
        .ok_or("bad resolved dt")?;
    assert_eq!(dt.date_naive(), date);
    assert_eq!(dt.format("%H:%M:%S").to_string(), "14:45:30");

    let formatted = format_local_date_to_google_due(mapped_ts, None);
    assert_eq!(formatted.as_deref(), Some("2026-11-24T00:00:00.000Z"));
    Ok(())
}

#[derive(Default)]
struct FakeGoogleTasksState {
    lists: Vec<GoogleTaskListResource>,
    tasks_by_list: HashMap<String, Vec<GoogleTaskResource>>,
    seen_list_opts: Vec<(String, GoogleListTasksOptions)>,
    deleted_calls: Vec<(String, String)>,
    next_id: usize,
}

#[derive(Default)]
struct FakeGoogleTasksApi {
    state: Mutex<FakeGoogleTasksState>,
}

#[async_trait::async_trait]
impl GoogleTasksApi for FakeGoogleTasksApi {
    async fn list_task_lists(&self) -> SyncResult<Vec<GoogleTaskListResource>> {
        Ok(self.state.lock().lists.clone())
    }

    async fn list_tasks(
        &self,
        list_id: &str,
        opts: GoogleListTasksOptions,
    ) -> SyncResult<Vec<GoogleTaskResource>> {
        let mut guard = self.state.lock();
        guard.seen_list_opts.push((list_id.to_string(), opts));
        Ok(guard
            .tasks_by_list
            .get(list_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn insert_task(
        &self,
        list_id: &str,
        payload: &GoogleTaskMutationPayload,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource> {
        let mut guard = self.state.lock();
        guard.next_id += 1;
        let id = format!("created-{}", guard.next_id);
        let item = GoogleTaskResource {
            id,
            title: payload.title.clone().unwrap_or_default(),
            notes: payload.notes.clone(),
            status: payload
                .status
                .clone()
                .unwrap_or_else(|| "needsAction".to_string()),
            due: payload.due.clone().flatten(),
            completed: payload.completed.clone().flatten(),
            parent: parent_google_task_id.map(str::to_string),
            updated: Some("2026-11-24T08:00:00.000Z".to_string()),
            etag: Some("\"etag-new\"".to_string()),
            ..GoogleTaskResource::default()
        };
        guard
            .tasks_by_list
            .entry(list_id.to_string())
            .or_default()
            .push(item.clone());
        drop(guard);
        Ok(item)
    }

    async fn patch_task(
        &self,
        list_id: &str,
        task_id: &str,
        payload: &GoogleTaskMutationPayload,
    ) -> SyncResult<GoogleTaskResource> {
        let updated = {
            let mut guard = self.state.lock();
            let list = guard.tasks_by_list.entry(list_id.to_string()).or_default();
            let target =
                list.iter_mut()
                    .find(|t| t.id == task_id)
                    .ok_or_else(|| SyncError::HttpStatus {
                        status: 404,
                        detail: "not found".to_string(),
                    })?;
            if let Some(title) = &payload.title {
                target.title.clone_from(title);
            }
            if let Some(status) = &payload.status {
                target.status.clone_from(status);
            }
            target.updated = Some("2026-11-24T09:00:00.000Z".to_string());
            let cloned = target.clone();
            drop(guard);
            cloned
        };
        Ok(updated)
    }

    async fn move_task(
        &self,
        list_id: &str,
        task_id: &str,
        parent_google_task_id: Option<&str>,
    ) -> SyncResult<GoogleTaskResource> {
        let moved = {
            let mut guard = self.state.lock();
            let list = guard.tasks_by_list.entry(list_id.to_string()).or_default();
            let target =
                list.iter_mut()
                    .find(|t| t.id == task_id)
                    .ok_or_else(|| SyncError::HttpStatus {
                        status: 404,
                        detail: "not found".to_string(),
                    })?;
            target.parent = parent_google_task_id.map(str::to_string);
            let cloned = target.clone();
            drop(guard);
            cloned
        };
        Ok(moved)
    }

    async fn delete_task(&self, list_id: &str, task_id: &str) -> SyncResult<()> {
        let mut guard = self.state.lock();
        guard
            .deleted_calls
            .push((list_id.to_string(), task_id.to_string()));
        if let Some(items) = guard.tasks_by_list.get_mut(list_id) {
            items.retain(|t| t.id != task_id);
        }
        drop(guard);
        Ok(())
    }
}

fn seed_google_tasks_fixture(
    api: &FakeGoogleTasksApi,
    now_ms: i64,
) -> (Vec<TaskRecord>, GoogleTasksSyncConfig) {
    let mut g = api.state.lock();
    g.lists = vec![
        GoogleTaskListResource {
            id: "list-inbox".to_string(),
            title: "My Tasks".to_string(),
            updated: None,
            etag: None,
        },
        GoogleTaskListResource {
            id: "list-work".to_string(),
            title: "Work".to_string(),
            updated: None,
            etag: None,
        },
    ];
    g.tasks_by_list.insert(
        "list-inbox".to_string(),
        vec![
            GoogleTaskResource {
                id: "gt-shared".to_string(),
                title: "Dedup safe".to_string(),
                status: "needsAction".to_string(),
                updated: Some("2025-11-24T00:00:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            },
            GoogleTaskResource {
                id: "gt-stale-old".to_string(),
                title: "Will be moved".to_string(),
                status: "needsAction".to_string(),
                updated: Some("2025-11-24T00:00:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            },
        ],
    );
    g.tasks_by_list.insert(
        "list-work".to_string(),
        vec![GoogleTaskResource {
            id: "gt-orphan".to_string(),
            title: "Adopt local".to_string(),
            status: "needsAction".to_string(),
            updated: Some("2025-11-24T01:00:00.000Z".to_string()),
            ..GoogleTaskResource::default()
        }],
    );
    drop(g);

    let kept_shared_id = build_deterministic_google_task_local_id("list-inbox", "gt-shared");
    let mut kept_shared = make_task(&kept_shared_id, "Dedup safe", now_ms - 2_000);
    kept_shared.google_task_id = Some("gt-shared".to_string());
    kept_shared.google_task_list_id = Some("list-inbox".to_string());

    let mut moved_task = make_task("local-moved", "Moved to Work", now_ms - 500);
    moved_task.project_id = Some("proj-work".to_string());
    moved_task.google_task_id = Some("gt-stale-old".to_string());
    moved_task.google_task_list_id = Some("list-inbox".to_string());

    let mut orphan_local = make_task("local-adopt", "Adopt local", now_ms - 3_000);
    orphan_local.project_id = Some("proj-work".to_string());

    let cfg = GoogleTasksSyncConfig {
        is_enabled: true,
        last_synced_at: Some(now_ms - 120_000),
        mappings: vec![
            GoogleTaskListMapping {
                google_task_list_id: "list-inbox".to_string(),
                google_task_list_title: "My Tasks".to_string(),
                is_enabled: true,
                target_type: GoogleTaskTargetType::Inbox,
                project_id: None,
                last_synced_at: Some(now_ms - 120_000),
            },
            GoogleTaskListMapping {
                google_task_list_id: "list-work".to_string(),
                google_task_list_title: "Work".to_string(),
                is_enabled: true,
                target_type: GoogleTaskTargetType::Project,
                project_id: Some("proj-work".to_string()),
                last_synced_at: None,
            },
        ],
        links: HashMap::from([
            (
                "dup-old".to_string(),
                GoogleTaskLinkEntry {
                    google_task_id: "gt-shared".to_string(),
                    google_task_list_id: "list-inbox".to_string(),
                    local_updated_ms: now_ms - 10_000,
                    remote_updated_ms: 0,
                },
            ),
            (
                "deleted-local".to_string(),
                GoogleTaskLinkEntry {
                    google_task_id: "gt-gone".to_string(),
                    google_task_list_id: "list-work".to_string(),
                    local_updated_ms: now_ms - 10_000,
                    remote_updated_ms: 0,
                },
            ),
        ]),
    };

    (vec![kept_shared, moved_task, orphan_local], cfg)
}

#[tokio::test]
async fn google_tasks_sync_handles_lookback_dedup_move_and_tombstone() -> TestResult {
    let now_ms = 1_764_000_000_000_i64;
    let api = FakeGoogleTasksApi::default();
    let (tasks, cfg) = seed_google_tasks_fixture(&api, now_ms);

    let res = sync_google_tasks_two_way(GoogleTasksSyncInput {
        tasks,
        projects: Vec::new(),
        tombstones: None,
        config: cfg,
        api_client: &api,
        now_ms,
        completed_lookback_ms: None,
        force_full_sync: false,
    })
    .await?;

    let seen = api.state.lock().seen_list_opts.clone();
    let inbox_opts = seen
        .iter()
        .find(|(id, _)| id == "list-inbox")
        .ok_or("missing inbox call")?;
    assert!(inbox_opts.1.updated_min_ms.is_some());
    assert!(inbox_opts.1.show_completed);
    assert!(inbox_opts.1.show_hidden);
    assert!(inbox_opts.1.show_deleted);

    let deleted = api.state.lock().deleted_calls.clone();
    assert!(!deleted.contains(&("list-inbox".to_string(), "gt-shared".to_string())));
    assert!(deleted.contains(&("list-work".to_string(), "gt-gone".to_string())));
    assert!(deleted.contains(&("list-inbox".to_string(), "gt-stale-old".to_string())));

    assert!(res.tombstones.tasks.contains_key("gt:list-work:gt-gone"));
    let adopted = res
        .tasks
        .iter()
        .find(|t| t.id == "local-adopt")
        .ok_or("missing adopted task")?;
    assert_eq!(adopted.google_task_id.as_deref(), Some("gt-orphan"));
    let moved_after = res
        .tasks
        .iter()
        .find(|t| t.id == "local-moved")
        .ok_or("missing moved task")?;
    assert_eq!(
        moved_after.google_task_list_id.as_deref(),
        Some("list-work")
    );
    Ok(())
}

#[test]
fn reconciler_lww_extra_and_empty_google_id_inherits_loser_link() -> TestResult {
    let now_ms = 1_765_000_000_000_i64;
    let mut local_winner = make_task("t-empty-link", "Newer local", 50_000);
    local_winner.google_task_id = Some(String::new());

    let mut remote_loser = make_task("t-empty-link", "Older remote", 30_000);
    remote_loser.google_task_id = Some("gt-real-9".to_string());
    remote_loser.google_task_list_id = Some("list-9".to_string());

    let local = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 40_000,
        tasks: vec![local_winner],
        tombstones: Some(TombstonesRecord {
            extra: BTreeMap::from([
                ("sharedTomb".to_string(), json!("local-old")),
                ("localOnlyTomb".to_string(), json!(1)),
            ]),
            ..TombstonesRecord::default()
        }),
        extra: BTreeMap::from([
            ("sharedKey".to_string(), json!("local-old")),
            ("localOnly".to_string(), json!(true)),
        ]),
        ..TasksFileSnapshot::default()
    };

    let remote = TasksFileSnapshot {
        schema_version: 2,
        updated_at: 80_000,
        tasks: vec![remote_loser],
        tombstones: Some(TombstonesRecord {
            extra: BTreeMap::from([
                ("sharedTomb".to_string(), json!("remote-new")),
                ("remoteOnlyTomb".to_string(), json!(2)),
            ]),
            ..TombstonesRecord::default()
        }),
        extra: BTreeMap::from([
            ("sharedKey".to_string(), json!("remote-new")),
            ("remoteOnly".to_string(), json!("yes")),
        ]),
        ..TasksFileSnapshot::default()
    };

    let res = reconcile_tasks_sync_data(&local, Some(&remote), now_ms);
    let task = res
        .merged
        .tasks
        .iter()
        .find(|t| t.id == "t-empty-link")
        .ok_or("missing task")?;
    assert_eq!(task.google_task_id.as_deref(), Some("gt-real-9"));
    assert_eq!(task.google_task_list_id.as_deref(), Some("list-9"));
    assert_eq!(
        res.merged.extra.get("sharedKey"),
        Some(&json!("remote-new"))
    );
    assert_eq!(res.merged.extra.get("localOnly"), Some(&json!(true)));
    assert_eq!(res.merged.extra.get("remoteOnly"), Some(&json!("yes")));

    let tombs = res.merged.tombstones.as_ref().ok_or("missing tombstones")?;
    assert_eq!(tombs.extra.get("sharedTomb"), Some(&json!("remote-new")));
    assert_eq!(tombs.extra.get("localOnlyTomb"), Some(&json!(1)));
    assert_eq!(tombs.extra.get("remoteOnlyTomb"), Some(&json!(2)));
    Ok(())
}

#[tokio::test]
async fn remote_deleted_google_task_records_both_uuid_and_gt_tombstone() -> TestResult {
    let now_ms = 1_765_000_000_000_i64;
    let api = FakeGoogleTasksApi::default();
    {
        let mut g = api.state.lock();
        g.tasks_by_list.insert(
            "list-a".to_string(),
            vec![GoogleTaskResource {
                id: "gt-del-1".to_string(),
                title: "Deleted remotely".to_string(),
                deleted: Some(true),
                updated: Some("2025-12-01T10:00:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            }],
        );
    }

    let mut local_linked = make_task("uuid-local-99", "Deleted remotely", now_ms - 5_000);
    local_linked.google_task_id = Some("gt-del-1".to_string());
    local_linked.google_task_list_id = Some("list-a".to_string());

    let cfg = GoogleTasksSyncConfig {
        is_enabled: true,
        last_synced_at: None,
        mappings: vec![GoogleTaskListMapping {
            google_task_list_id: "list-a".to_string(),
            google_task_list_title: "My Tasks".to_string(),
            is_enabled: true,
            target_type: GoogleTaskTargetType::Inbox,
            project_id: None,
            last_synced_at: None,
        }],
        links: HashMap::new(),
    };

    let res = sync_google_tasks_two_way(GoogleTasksSyncInput {
        tasks: vec![local_linked],
        projects: Vec::new(),
        tombstones: None,
        config: cfg,
        api_client: &api,
        now_ms,
        completed_lookback_ms: None,
        force_full_sync: true,
    })
    .await?;

    assert!(res.tasks.is_empty());
    assert!(res.tombstones.tasks.contains_key("uuid-local-99"));
    assert!(res.tombstones.tasks.contains_key("gt:list-a:gt-del-1"));
    Ok(())
}

#[tokio::test]
async fn google_tasks_import_enriches_voice_title_creates_project_and_patches_remote() -> TestResult
{
    let now_ms = 1_765_000_000_000_i64;
    let api = FakeGoogleTasksApi::default();
    {
        let mut g = api.state.lock();
        g.tasks_by_list.insert(
            "list-voice".to_string(),
            vec![GoogleTaskResource {
                id: "gt-voice-1".to_string(),
                title: "Họp khách hàng lúc 8 giờ sáng vào dự án Khách hàng VIP và bật báo thức"
                    .to_string(),
                status: "needsAction".to_string(),
                due: Some("2026-11-15T00:00:00.000Z".to_string()),
                updated: Some("2026-11-14T10:00:00.000Z".to_string()),
                ..GoogleTaskResource::default()
            }],
        );
    }

    let cfg = GoogleTasksSyncConfig {
        is_enabled: true,
        last_synced_at: None,
        mappings: vec![GoogleTaskListMapping {
            google_task_list_id: "list-voice".to_string(),
            google_task_list_title: "My Tasks".to_string(),
            is_enabled: true,
            target_type: GoogleTaskTargetType::Inbox,
            project_id: None,
            last_synced_at: None,
        }],
        links: HashMap::new(),
    };

    let res = sync_google_tasks_two_way(GoogleTasksSyncInput {
        tasks: Vec::new(),
        projects: Vec::new(),
        tombstones: None,
        config: cfg,
        api_client: &api,
        now_ms,
        completed_lookback_ms: None,
        force_full_sync: true,
    })
    .await?;

    assert_eq!(res.tasks.len(), 1);
    assert_eq!(res.tasks[0].title, "Họp khách hàng");
    assert_eq!(res.tasks[0].has_time, Some(true));
    assert_eq!(res.projects.len(), 1);
    assert_eq!(res.projects[0].name, "Khách hàng VIP");
    assert_eq!(
        res.tasks[0].project_id.as_deref(),
        Some(res.projects[0].id.as_str())
    );
    let reminders = res.tasks[0].reminders.as_deref().unwrap_or(&[]);
    assert_eq!(reminders.len(), 1);
    assert_eq!(reminders[0].is_alarm, Some(true));

    // Verify cleaned title was patched back to remote Google Tasks API
    let remote_title = api
        .state
        .lock()
        .tasks_by_list
        .get("list-voice")
        .and_then(|v| v.first())
        .map(|t| t.title.clone());
    assert_eq!(remote_title.as_deref(), Some("Họp khách hàng"));
    Ok(())
}

#[test]
fn reconciler_merges_project_sections_and_respects_section_tombstones() {
    use notoplus_domain::models::ProjectSectionRecord;

    let now_ms = 1_765_000_000_000_i64;
    let sec_keep_local = ProjectSectionRecord {
        id: "sec-1".to_string(),
        project_id: "p-1".to_string(),
        name: "Local Updated".to_string(),
        order: Some(0.0),
        created_at: Some(1_000),
        updated_at: Some(now_ms - 100),
        ..ProjectSectionRecord::default()
    };
    let sec_keep_remote_old = ProjectSectionRecord {
        id: "sec-1".to_string(),
        project_id: "p-1".to_string(),
        name: "Stale Remote".to_string(),
        order: Some(0.0),
        created_at: Some(1_000),
        updated_at: Some(now_ms - 5_000),
        ..ProjectSectionRecord::default()
    };
    let sec_deleted_remote = ProjectSectionRecord {
        id: "sec-del".to_string(),
        project_id: "p-1".to_string(),
        name: "To Be Tombstoned".to_string(),
        order: Some(1.0),
        created_at: Some(1_000),
        updated_at: Some(now_ms - 2_000),
        ..ProjectSectionRecord::default()
    };

    let local = TasksFileSnapshot {
        schema_version: 2,
        sections: vec![sec_keep_local, sec_deleted_remote],
        ..TasksFileSnapshot::default()
    };
    let remote = TasksFileSnapshot {
        schema_version: 2,
        sections: vec![sec_keep_remote_old],
        tombstones: Some(TombstonesRecord {
            sections: HashMap::from([("sec-del".to_string(), now_ms - 500)]),
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let res = reconcile_tasks_sync_data(&local, Some(&remote), now_ms);
    assert_eq!(res.merged.sections.len(), 1);
    assert_eq!(res.merged.sections[0].id, "sec-1");
    assert_eq!(res.merged.sections[0].name, "Local Updated");
}

#[test]
fn reconciler_merges_habits_and_logs_lww_and_respects_tombstones() {
    use notoplus_domain::models::{HabitLogRecord, HabitLogStatus, HabitRecord, habit_log_id};
    let now_ms = 1_764_000_000_000_i64;
    let h_keep_local = HabitRecord {
        id: "h-1".to_string(),
        name: "Drink Water (Local)".to_string(),
        created_at: 1_000,
        updated_at: now_ms - 100,
        ..HabitRecord::default()
    };
    let h_keep_remote_old = HabitRecord {
        id: "h-1".to_string(),
        name: "Drink Water (Old)".to_string(),
        created_at: 1_000,
        updated_at: now_ms - 5_000,
        ..HabitRecord::default()
    };
    let h_deleted = HabitRecord {
        id: "h-del".to_string(),
        name: "Deleted Habit".to_string(),
        created_at: 1_000,
        updated_at: now_ms - 2_000,
        ..HabitRecord::default()
    };
    let log_id = habit_log_id("h-1", "2026-12-26");
    let local_log = HabitLogRecord {
        id: log_id.clone(),
        habit_id: "h-1".to_string(),
        date_ymd: "2026-12-26".to_string(),
        value: 3,
        status: HabitLogStatus::Done,
        created_at: 1_000,
        updated_at: now_ms - 2_000,
        ..HabitLogRecord::default()
    };
    let remote_log = HabitLogRecord {
        id: log_id,
        habit_id: "h-1".to_string(),
        date_ymd: "2026-12-26".to_string(),
        value: 8,
        status: HabitLogStatus::Done,
        created_at: 1_000,
        updated_at: now_ms - 100,
        ..HabitLogRecord::default()
    };

    let local = TasksFileSnapshot {
        schema_version: 2,
        habits: vec![h_keep_local, h_deleted],
        habit_logs: vec![local_log],
        ..TasksFileSnapshot::default()
    };
    let remote = TasksFileSnapshot {
        schema_version: 2,
        habits: vec![h_keep_remote_old],
        habit_logs: vec![remote_log],
        tombstones: Some(TombstonesRecord {
            habits: HashMap::from([("h-del".to_string(), now_ms - 500)]),
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let res = reconcile_tasks_sync_data(&local, Some(&remote), now_ms);
    assert_eq!(res.merged.habits.len(), 1);
    assert_eq!(res.merged.habits[0].name, "Drink Water (Local)");
    assert_eq!(res.merged.habit_logs.len(), 1);
    assert_eq!(res.merged.habit_logs[0].value, 8);
}

#[test]
fn reconciler_merges_focus_sessions_and_respects_tombstones() {
    use notoplus_domain::models::FocusSessionRecord;

    let now_ms = 1_767_000_000_000_i64;
    let s_local = FocusSessionRecord {
        id: "fs-local".to_string(),
        task_id: Some("t-1".to_string()),
        label: "Mobile Focus".to_string(),
        started_at_ms: now_ms - 1_600_000,
        ended_at_ms: now_ms - 100_000,
        duration_minutes: 25,
        is_stopwatch: false,
    };
    let s_deleted = FocusSessionRecord {
        id: "fs-del".to_string(),
        task_id: None,
        label: "Removed".to_string(),
        started_at_ms: now_ms - 3_000_000,
        ended_at_ms: now_ms - 1_500_000,
        duration_minutes: 25,
        is_stopwatch: false,
    };
    let s_remote = FocusSessionRecord {
        id: "fs-remote".to_string(),
        task_id: Some("t-2".to_string()),
        label: "Desktop Focus".to_string(),
        started_at_ms: now_ms - 2_000_000,
        ended_at_ms: now_ms - 500_000,
        duration_minutes: 45,
        is_stopwatch: false,
    };

    let local = TasksFileSnapshot {
        schema_version: 2,
        focus_sessions: vec![s_local, s_deleted],
        ..TasksFileSnapshot::default()
    };
    let remote = TasksFileSnapshot {
        schema_version: 2,
        focus_sessions: vec![s_remote],
        tombstones: Some(TombstonesRecord {
            focus_sessions: HashMap::from([("fs-del".to_string(), now_ms - 10_000)]),
            ..TombstonesRecord::default()
        }),
        ..TasksFileSnapshot::default()
    };

    let res = reconcile_tasks_sync_data(&local, Some(&remote), now_ms);
    let ids: Vec<&str> = res
        .merged
        .focus_sessions
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&"fs-local"));
    assert!(ids.contains(&"fs-remote"));
    assert!(!ids.contains(&"fs-del"));
}

#[test]
fn passive_reminder_tick_never_resurrects_task_completed_on_other_device() {
    use notoplus_domain::models::{ReminderMode, ReminderRecord};
    use notoplus_domain::recurrence::toggle_task_completion;
    use notoplus_domain::tasks_ops::{
        dismiss_task_alarm_in_snapshot, mark_due_reminders_triggered,
    };

    let created_ms = 1_767_000_000_000_i64;
    let alarm_time_ms = created_ms + 60_000;
    let android_complete_ms = created_ms + 120_000;
    let windows_stale_tick_ms = created_ms + 420_000; // 5 min later on un-synced Windows!

    let base_task = TaskRecord {
        id: "task-alarm-1".to_string(),
        title: "Take medicine".to_string(),
        completed: false,
        created_at: created_ms,
        updated_at: created_ms,
        scheduled_date: Some(alarm_time_ms),
        due_date: Some(alarm_time_ms),
        has_time: Some(true),
        reminders: Some(vec![ReminderRecord {
            id: "rem-1".to_string(),
            r#type: "once".to_string(),
            time: alarm_time_ms,
            reminder_mode: Some(ReminderMode::Relative),
            offset_minutes: Some(0),
            constant: Some(true),
            is_alarm: Some(true),
            snooze_minutes: Some(5),
            snoozed_until: None,
            ringtone_path: None,
            status: None,
            extra: BTreeMap::new(),
        }]),
        ..TaskRecord::default()
    };

    // Device A (Android): user completes the task at T+2m.
    let mut android_snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![base_task.clone()],
        updated_at: created_ms,
        ..TasksFileSnapshot::default()
    };
    assert!(toggle_task_completion(&mut android_snap, "task-alarm-1", android_complete_ms).is_ok());
    assert!(android_snap.tasks[0].completed);
    let Some(android_rem) = android_snap.tasks[0]
        .reminders
        .as_ref()
        .and_then(|r| r.first())
    else {
        return;
    };
    assert_eq!(android_rem.status.as_deref(), Some("dismissed"));
    assert_eq!(android_rem.snoozed_until, None);

    // Device B (Windows, un-synced): constant alarm fires at T+7m and auto-snoozes locally.
    let mut windows_snap = TasksFileSnapshot {
        schema_version: 2,
        tasks: vec![base_task],
        updated_at: created_ms,
        ..TasksFileSnapshot::default()
    };
    let alerts = mark_due_reminders_triggered(&mut windows_snap, windows_stale_tick_ms);
    assert_eq!(alerts.len(), 1);
    assert!(alerts[0].is_alarm);
    assert!(alerts[0].constant);
    // Passive reminder trigger MUST NOT bump task.updated_at above Android's real completion!
    assert_eq!(windows_snap.tasks[0].updated_at, created_ms);

    // When Windows reconciles with Cloud (Android's snapshot), completion MUST win and silence alarm.
    let merged = reconcile_tasks_sync_data(
        &windows_snap,
        Some(&android_snap),
        windows_stale_tick_ms + 1_000,
    )
    .merged;
    let Some(task) = merged.tasks.iter().find(|t| t.id == "task-alarm-1") else {
        return;
    };
    assert!(
        task.completed,
        "Windows stale reminder tick must never resurrect a completed task"
    );
    let Some(merged_rem) = task.reminders.as_ref().and_then(|r| r.first()) else {
        return;
    };
    assert_eq!(merged_rem.status.as_deref(), Some("dismissed"));
    assert_eq!(merged_rem.snoozed_until, None);
    // Subsequent reminder ticks must fire zero alerts.
    let mut check_snap = merged;
    assert_eq!(
        mark_due_reminders_triggered(&mut check_snap, windows_stale_tick_ms + 600_000).len(),
        0
    );

    // Also verify explicit dismiss stops a constant alarm permanently even without completing.
    let mut dismiss_snap = windows_snap;
    assert!(dismiss_task_alarm_in_snapshot(
        &mut dismiss_snap,
        "task-alarm-1",
        Some("rem-1"),
        windows_stale_tick_ms + 5_000
    ));
    assert_eq!(
        mark_due_reminders_triggered(&mut dismiss_snap, windows_stale_tick_ms + 600_000).len(),
        0
    );
}
