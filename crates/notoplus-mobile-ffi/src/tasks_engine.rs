use crate::auth_engine::MobileAuthEngine;
use crate::dto_auth::{AccountVaultTransitionDto, MobileCloudProvider};
use crate::dto_habits::{HabitDetailDto, HabitRowDto, HabitUpsertInputDto};
use crate::dto_tasks::{
    AttachmentDto, FilteredTasksViewDto, FocusSessionDto, MatrixViewDto, MobileMatrixQuadrant,
    MobileStatsRange, MobileTaskViewMode, ParsedNaturalTaskDto, ProjectDto, ProjectSectionDto,
    RecurringOverviewDto, ScheduledAlarmDto, TagDto, TaskCreateInputDto, TaskDetailDto,
    TaskFilterQueryDto, TaskRowDto, TaskUpdatePatchDto, TasksStatisticsDto, TasksSyncReportDto,
    WeekDayCellDto, WidgetDashboardDto,
};
use crate::error::{MobileError, MobileResult};
use crate::habits_helpers::{build_habit_detail_dto, habit_row_to_dto, habit_upsert_from_dto};
use crate::runtime::{now_epoch_ms, parse_locale, shared_mobile_runtime};
use crate::tasks_helpers::{
    apply_alarm_action_in_snapshot, build_matrix_view_dto, build_new_task_input,
    build_recurring_series_item_dto, build_task_detail_dto, build_task_patch,
    build_trashed_task_rows, compute_upcoming_android_alarms, query_tasks_in_snapshot,
};
use chrono::Local;
use notoplus_domain::filters::{build_week_strip, filter_tasks_for_view};
use notoplus_domain::habits_ops::{
    create_habit_in_snapshot, delete_habit_in_snapshot, increment_habit_log_in_snapshot,
    list_habits_for_date, toggle_archive_habit_in_snapshot, toggle_habit_checkin_in_snapshot,
    toggle_habit_skip_in_snapshot, update_habit_in_snapshot, update_habit_log_note_in_snapshot,
};
use notoplus_domain::i18n::strings_for;
use notoplus_domain::lunar::format_lunar_badge;
use notoplus_domain::models::{LocaleMode, TasksFileSnapshot, ThemeMode};
use notoplus_domain::nlp_parser::{KnownProjectRef, parse_natural_task_command};
use notoplus_domain::recurrence::{
    auto_spawn_missed_tasks, cancel_task_with_recurrence, delete_task_with_cascade,
    format_repeat_summary, local_ms_to_naive_date, split_recurring_task, toggle_task_completion,
};
use notoplus_domain::tasks_analytics::{
    TagSortOrder, build_month_grid, collect_tag_summaries, compute_task_statistics,
    partition_recurring_tasks,
};
use notoplus_domain::tasks_ops::{
    NewTaskInput, add_attachment_to_task_in_snapshot, add_subtask_in_snapshot,
    apply_matrix_drop_in_snapshot, create_project_in_snapshot, create_section_in_snapshot,
    create_tag_in_snapshot, create_task_in_snapshot, delete_project_in_snapshot,
    delete_section_in_snapshot, delete_tag_in_snapshot, duplicate_task_in_snapshot,
    empty_trash_in_snapshot, move_task_to_section_in_snapshot, purge_task_permanently_in_snapshot,
    remove_attachment_from_task_in_snapshot, rename_section_in_snapshot,
    rename_subtask_in_snapshot, rename_tag_in_snapshot, reorder_projects_in_snapshot,
    reorder_tasks_by_ids, reschedule_task_to_date, restore_task_from_trash_in_snapshot,
    sections_for_project, soft_delete_task_in_snapshot, toggle_archive_project_in_snapshot,
    update_project_in_snapshot, update_tag_color_in_snapshot, update_task_in_snapshot,
};
use notoplus_storage::{
    PendingOnboardingMarker, VaultProfileKey, clear_pending_onboarding_marker,
    delete_attachment_file, ensure_vault_structure, existing_local_attachment_path,
    inspect_vault_data, load_pending_onboarding_marker, load_tasks_snapshot,
    merge_local_vault_into_target, save_pending_onboarding_marker, save_tasks_snapshot,
    store_attachment_bytes, vault_dir_for_profile, wipe_cloud_profile_vault_cache,
};
use notoplus_sync::{
    AccessTokenSource, AuthTokenSourceAdapter, DirtyTracker, DriveClient, DriveEndpoints,
    ManualSyncEndpoints, ManualSyncParams, PCloudClient, SyncSingleFlight,
    ensure_attachment_downloaded_drive, ensure_attachment_downloaded_pcloud,
    reconcile_tasks_sync_data, run_manual_sync_async, sync_tasks_via_pcloud_and_gtasks,
};
use parking_lot::{Mutex, RwLock};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn load_snapshot_strict(tasks_path: &Path) -> MobileResult<TasksFileSnapshot> {
    if !tasks_path.exists() {
        return Ok(TasksFileSnapshot::default());
    }
    load_tasks_snapshot(tasks_path).map_err(Into::into)
}

#[derive(Clone)]
struct PendingMobileTransition {
    account_label: String,
    provider: MobileCloudProvider,
    target_key: VaultProfileKey,
    target_vault_dir: PathBuf,
    local_vault_dir: PathBuf,
}

fn provider_to_wire(provider: MobileCloudProvider) -> &'static str {
    match provider {
        MobileCloudProvider::GoogleDrive => "gdrive",
        MobileCloudProvider::PCloud => "pcloud",
    }
}

fn provider_from_wire(wire: &str) -> MobileCloudProvider {
    match wire.trim() {
        "gdrive" | "googledrive" => MobileCloudProvider::GoogleDrive,
        _ => MobileCloudProvider::PCloud,
    }
}

#[derive(uniffi::Object)]
pub struct TasksMobileEngine {
    snapshot: RwLock<TasksFileSnapshot>,
    persist_lock: Mutex<()>,
    pending_transition: Mutex<Option<PendingMobileTransition>>,
    vault_generation: AtomicU64,
    dirty_tracker: DirtyTracker,
    single_flight: SyncSingleFlight,
    auth: Arc<MobileAuthEngine>,
}

impl TasksMobileEngine {
    fn current_tasks_path(&self) -> PathBuf {
        self.auth
            .current_vault_dir()
            .join("task")
            .join("tasks.json")
    }

    fn activate_vault_locked(
        &self,
        key: VaultProfileKey,
        target_vault: PathBuf,
    ) -> MobileResult<()> {
        ensure_vault_structure(&target_vault)?;
        let tasks_path = target_vault.join("task").join("tasks.json");
        let mut snap = load_snapshot_strict(&tasks_path)?;
        let now = now_epoch_ms();
        if auto_spawn_missed_tasks(&mut snap, now) {
            save_tasks_snapshot(&tasks_path, &snap)?;
        }
        self.auth.set_active_profile(key, target_vault);
        self.vault_generation.fetch_add(1, Ordering::AcqRel);
        *self.snapshot.write() = snap;
        Ok(())
    }

    fn mutate_and_save<T>(
        &self,
        f: impl FnOnce(&mut TasksFileSnapshot, i64) -> MobileResult<T>,
    ) -> MobileResult<T> {
        let now = now_epoch_ms();
        let _persist_guard = self.persist_lock.lock();
        let tasks_path = self.current_tasks_path();
        let (out, snap_clone) = {
            let mut snap = self.snapshot.write();
            let out = f(&mut snap, now)?;
            (out, snap.clone())
        };
        save_tasks_snapshot(&tasks_path, &snap_clone)?;
        let _ = self.dirty_tracker.mark_dirty();
        Ok(out)
    }
}

#[uniffi::export]
impl TasksMobileEngine {
    /// Opens or initializes the active account's isolated `task/tasks.json` and auto-spawns missed recurring tasks.
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if the vault directory cannot be initialized.
    #[uniffi::constructor]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI constructor retains vault_dir String signature for Android ABI compatibility"
    )]
    pub fn new(vault_dir: String, auth: Arc<MobileAuthEngine>) -> MobileResult<Self> {
        let _ = vault_dir;
        let dir = auth.current_vault_dir();
        ensure_vault_structure(&dir)?;
        let tasks_path = dir.join("task").join("tasks.json");
        let mut snap = load_snapshot_strict(&tasks_path)?;
        let now = now_epoch_ms();
        if auto_spawn_missed_tasks(&mut snap, now) {
            save_tasks_snapshot(&tasks_path, &snap)?;
        }
        let restored_pending =
            load_pending_onboarding_marker(auth.data_dir_path()).and_then(|marker| {
                let (desired_key, _, _) = auth.desired_profile_from_auth();
                if marker.target_key == desired_key
                    && desired_key != VaultProfileKey::Local
                    && auth.current_profile_key() == VaultProfileKey::Local
                    && inspect_vault_data(&marker.local_vault_dir)
                        .is_ok_and(|s| s.has_meaningful_data())
                {
                    Some(PendingMobileTransition {
                        account_label: marker.account_label,
                        provider: provider_from_wire(&marker.provider_wire),
                        target_key: marker.target_key,
                        target_vault_dir: marker.target_vault_dir,
                        local_vault_dir: marker.local_vault_dir,
                    })
                } else {
                    if let Err(err) = clear_pending_onboarding_marker(auth.data_dir_path()) {
                        log::warn!("Failed clearing obsolete onboarding marker: {err}");
                    }
                    None
                }
            });
        Ok(Self {
            snapshot: RwLock::new(snap),
            persist_lock: Mutex::new(()),
            pending_transition: Mutex::new(restored_pending),
            vault_generation: AtomicU64::new(1),
            dirty_tracker: DirtyTracker::default(),
            single_flight: SyncSingleFlight::default(),
            auth,
        })
    }

    /// Returns any crash-persisted pending Local -> Cloud onboarding choice that must be resolved before syncing.
    #[must_use]
    pub fn get_pending_account_transition(&self) -> Option<AccountVaultTransitionDto> {
        let pending = self.pending_transition.lock().clone()?;
        let summary = inspect_vault_data(&pending.local_vault_dir).unwrap_or_default();
        Some(AccountVaultTransitionDto {
            needs_local_merge_choice: true,
            switched_immediately: false,
            account_label: pending.account_label,
            provider: pending.provider,
            local_tasks_count: u32::try_from(summary.task_count).unwrap_or(u32::MAX),
            local_projects_count: u32::try_from(summary.project_count).unwrap_or(u32::MAX),
            local_habits_count: u32::try_from(summary.habit_count).unwrap_or(u32::MAX),
            local_focus_count: u32::try_from(summary.focus_count).unwrap_or(u32::MAX),
        })
    }

    /// Re-reads `tasks.json` from disk and spawns missed recurring tasks for the current day.
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if reading or writing auto-spawned updates fails.
    pub fn reload_from_disk(&self) -> MobileResult<()> {
        let _persist_guard = self.persist_lock.lock();
        let tasks_path = self.current_tasks_path();
        let mut snap = load_snapshot_strict(&tasks_path)?;
        let now = now_epoch_ms();
        if auto_spawn_missed_tasks(&mut snap, now) {
            save_tasks_snapshot(&tasks_path, &snap)?;
        }
        *self.snapshot.write() = snap;
        Ok(())
    }

    /// Evaluates an account/provider switch after sign-in or provider toggle.
    /// Switches immediately when safe (empty Local, returning Cloud account, or Cloud User A -> Cloud User B),
    /// or pauses and returns `needs_local_merge_choice = true` when upgrading non-empty Local into a fresh Cloud vault.
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if inspecting or loading vaults fails.
    pub fn prepare_account_vault_transition(&self) -> MobileResult<AccountVaultTransitionDto> {
        let _persist_guard = self.persist_lock.lock();
        *self.pending_transition.lock() = None;
        clear_pending_onboarding_marker(self.auth.data_dir_path())?;

        let (target_key, account_label, provider) = self.auth.desired_profile_from_auth();
        let cur_key = self.auth.current_profile_key();
        let cur_vault = self.auth.current_vault_dir();
        if cur_key == target_key {
            return Ok(AccountVaultTransitionDto {
                needs_local_merge_choice: false,
                switched_immediately: false,
                account_label,
                provider,
                local_tasks_count: 0,
                local_projects_count: 0,
                local_habits_count: 0,
                local_focus_count: 0,
            });
        }

        let target_vault = vault_dir_for_profile(self.auth.data_dir_path(), &target_key);
        let target_has_data = target_vault.join("task").join("tasks.json").is_file()
            && inspect_vault_data(&target_vault)?.has_meaningful_data();

        if target_key != VaultProfileKey::Local
            && !target_has_data
            && cur_key == VaultProfileKey::Local
        {
            let summary = inspect_vault_data(&cur_vault)?;
            if summary.has_meaningful_data() {
                let marker = PendingOnboardingMarker {
                    account_label: account_label.clone(),
                    provider_wire: provider_to_wire(provider).to_string(),
                    target_key: target_key.clone(),
                    local_vault_dir: cur_vault.clone(),
                    target_vault_dir: target_vault.clone(),
                };
                save_pending_onboarding_marker(self.auth.data_dir_path(), &marker)?;
                *self.pending_transition.lock() = Some(PendingMobileTransition {
                    account_label: account_label.clone(),
                    provider,
                    target_key,
                    target_vault_dir: target_vault,
                    local_vault_dir: cur_vault,
                });
                return Ok(AccountVaultTransitionDto {
                    needs_local_merge_choice: true,
                    switched_immediately: false,
                    account_label,
                    provider,
                    local_tasks_count: u32::try_from(summary.task_count).unwrap_or(u32::MAX),
                    local_projects_count: u32::try_from(summary.project_count).unwrap_or(u32::MAX),
                    local_habits_count: u32::try_from(summary.habit_count).unwrap_or(u32::MAX),
                    local_focus_count: u32::try_from(summary.focus_count).unwrap_or(u32::MAX),
                });
            }
        }

        self.activate_vault_locked(target_key, target_vault)?;
        Ok(AccountVaultTransitionDto {
            needs_local_merge_choice: false,
            switched_immediately: true,
            account_label,
            provider,
            local_tasks_count: 0,
            local_projects_count: 0,
            local_habits_count: 0,
            local_focus_count: 0,
        })
    }

    /// Completes a paused Local -> Cloud transition after user chooses Merge vs Keep Separate.
    ///
    /// # Errors
    /// Returns `MobileError::Storage` if merging or activating the target vault fails.
    pub fn apply_account_vault_transition(&self, merge_local: bool) -> MobileResult<bool> {
        let _persist_guard = self.persist_lock.lock();
        let Some(pending) = self.pending_transition.lock().clone() else {
            return Ok(false);
        };
        if merge_local {
            merge_local_vault_into_target(
                &pending.local_vault_dir,
                &pending.target_vault_dir,
                now_epoch_ms(),
            )?;
        }
        self.activate_vault_locked(pending.target_key, pending.target_vault_dir)?;
        *self.pending_transition.lock() = None;
        clear_pending_onboarding_marker(self.auth.data_dir_path())?;
        Ok(true)
    }

    /// Signs out `provider`, switches immediately to the remaining active Cloud account or Local vault,
    /// and optionally wipes the signed-out cloud account's local cache folder (for shared devices).
    ///
    /// # Errors
    /// Returns `MobileError::Auth`, `MobileError::Sync`, or `MobileError::Storage`.
    pub fn disconnect_cloud_account(
        &self,
        provider: MobileCloudProvider,
        wipe_local_cache: bool,
    ) -> MobileResult<()> {
        let _flight_guard = self
            .single_flight
            .try_acquire()
            .map_err(|err| MobileError::Sync {
                detail: format!(
                    "Sync is currently in progress; wait a moment before signing out ({err})"
                ),
            })?;
        let _persist_guard = self.persist_lock.lock();
        *self.pending_transition.lock() = None;
        clear_pending_onboarding_marker(self.auth.data_dir_path())?;
        let prev_key = self.auth.provider_profile_key(provider);
        match provider {
            MobileCloudProvider::GoogleDrive => self.auth.disconnect_google_tasks()?,
            MobileCloudProvider::PCloud => self.auth.disconnect_pcloud()?,
        }
        let (next_key, _, next_provider) = self.auth.desired_profile_from_auth();
        if next_key != VaultProfileKey::Local && self.auth.get_cloud_provider() != next_provider {
            self.auth.set_cloud_provider(next_provider)?;
        }
        let next_vault = vault_dir_for_profile(self.auth.data_dir_path(), &next_key);
        self.activate_vault_locked(next_key.clone(), next_vault)?;
        if wipe_local_cache
            && let Some(pk) = prev_key
            && pk != next_key
        {
            let _ = wipe_cloud_profile_vault_cache(self.auth.data_dir_path(), &pk)?;
        }
        Ok(())
    }

    #[must_use]
    pub fn query_tasks(&self, query: TaskFilterQueryDto) -> FilteredTasksViewDto {
        let now = now_epoch_ms();
        let vault_dir = self.auth.current_vault_dir();
        let snap = self.snapshot.read();
        query_tasks_in_snapshot(&snap, query, now, &vault_dir)
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_task_detail(&self, task_id: String, locale: String) -> Option<TaskDetailDto> {
        let vault_dir = self.auth.current_vault_dir();
        let snap = self.snapshot.read();
        build_task_detail_dto(&snap, &task_id, parse_locale(&locale), &vault_dir)
    }

    /// Creates a new task and returns its UUID.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    pub fn create_task(&self, input: TaskCreateInputDto) -> MobileResult<String> {
        let parsed_input = build_new_task_input(input)?;
        self.mutate_and_save(|snap, now| {
            create_task_in_snapshot(snap, parsed_input, now).map_err(Into::into)
        })
    }

    /// Updates an existing task via patch semantics.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound`, `MobileError::Validation`, or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn update_task(&self, task_id: String, patch: TaskUpdatePatchDto) -> MobileResult<()> {
        let domain_patch = build_task_patch(patch)?;
        self.mutate_and_save(|snap, now| {
            update_task_in_snapshot(snap, &task_id, domain_patch, now).map_err(Into::into)
        })
    }

    /// Toggles task completion (materializing virtual occurrences and spawning next recurring tasks).
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_task(&self, task_id: String) -> MobileResult<bool> {
        self.mutate_and_save(|snap, now| {
            toggle_task_completion(snap, &task_id, now).map_err(Into::into)
        })
    }

    /// Toggles Won't Do (`cancelled`) status while advancing/rolling back recurring chains.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_cancel_task(&self, task_id: String) -> MobileResult<bool> {
        self.mutate_and_save(|snap, now| {
            cancel_task_with_recurrence(snap, &task_id, now).map_err(Into::into)
        })
    }

    /// Splits a recurring task so edits only apply to this single occurrence, returning the newly spawned next occurrence ID if any.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn split_recurring_occurrence(&self, task_id: String) -> MobileResult<Option<String>> {
        self.mutate_and_save(|snap, now| {
            split_recurring_task(snap, &task_id, now).map_err(Into::into)
        })
    }

    /// Duplicates a task including its subtasks, returning the new task UUID.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn duplicate_task(&self, task_id: String) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            duplicate_task_in_snapshot(snap, &task_id, now).map_err(Into::into)
        })
    }

    /// Reschedules a task to a local calendar date (or clears date to Inbox when `target_date_ms` is `None`),
    /// preserving any existing time of day cleanly.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn reschedule_task(
        &self,
        task_id: String,
        target_date_ms: Option<i64>,
    ) -> MobileResult<()> {
        let target_date = target_date_ms.map(local_ms_to_naive_date);
        self.mutate_and_save(|snap, now| {
            reschedule_task_to_date(snap, &task_id, target_date, now).map_err(Into::into)
        })
    }

    /// Deletes a task (and subtasks/tombstones, optionally whole recurring series).
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn delete_task(&self, task_id: String, delete_series: bool) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            delete_task_with_cascade(snap, &task_id, delete_series, now)?;
            Ok(())
        })
    }

    /// Soft-deletes a task (or whole recurring series) into Trash (`deleted_at = Some(now)`).
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn soft_delete_task(&self, task_id: String, delete_series: bool) -> MobileResult<u32> {
        self.mutate_and_save(|snap, now| {
            let count = soft_delete_task_in_snapshot(snap, &task_id, delete_series, now)?;
            Ok(u32::try_from(count).unwrap_or(u32::MAX))
        })
    }

    /// Restores a soft-deleted task and its descendants from Trash.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn restore_trashed_task(&self, task_id: String) -> MobileResult<u32> {
        self.mutate_and_save(|snap, now| {
            let count = restore_task_from_trash_in_snapshot(snap, &task_id, now)?;
            Ok(u32::try_from(count).unwrap_or(u32::MAX))
        })
    }

    /// Permanently purges a single task from Trash and records sync tombstones.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn purge_task_permanently(&self, task_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            purge_task_permanently_in_snapshot(snap, &task_id, now).map_err(Into::into)
        })
    }

    /// Permanently empties all tasks in Trash and records sync tombstones, returning purged count.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    pub fn empty_trash(&self) -> MobileResult<u32> {
        self.mutate_and_save(|snap, now| {
            let count = empty_trash_in_snapshot(snap, now);
            Ok(u32::try_from(count).unwrap_or(u32::MAX))
        })
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn list_trashed_tasks(&self, locale: String) -> Vec<TaskRowDto> {
        let vault_dir = self.auth.current_vault_dir();
        let snap = self.snapshot.read();
        build_trashed_task_rows(&snap, parse_locale(&locale), &vault_dir)
    }

    /// Reorders tasks according to the provided ordered ID list.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned Vec values"
    )]
    pub fn reorder_tasks(&self, ordered_ids: Vec<String>) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            reorder_tasks_by_ids(snap, &ordered_ids, now);
            Ok(())
        })
    }

    /// Adds a subtask under `parent_id` and returns its UUID.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn add_subtask(&self, parent_id: String, title: String) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            add_subtask_in_snapshot(snap, &parent_id, &title, now).map_err(Into::into)
        })
    }

    /// Renames an existing subtask.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Validation`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn rename_subtask(&self, subtask_id: String, title: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            rename_subtask_in_snapshot(snap, &subtask_id, &title, now).map_err(Into::into)
        })
    }

    #[must_use]
    pub fn list_projects(&self, include_archived: bool) -> Vec<ProjectDto> {
        let snap = self.snapshot.read();
        let mut active_counts: HashMap<&str, u32> = HashMap::new();
        let mut completed_counts: HashMap<&str, u32> = HashMap::new();
        for t in &snap.tasks {
            if t.parent_id.is_none()
                && !t.is_cancelled()
                && !t.is_trashed()
                && let Some(pid) = t.project_id.as_deref()
            {
                if t.completed {
                    *completed_counts.entry(pid).or_insert(0) += 1;
                } else {
                    *active_counts.entry(pid).or_insert(0) += 1;
                }
            }
        }
        let mut out: Vec<ProjectDto> = snap
            .projects
            .iter()
            .filter(|p| include_archived || p.status.as_deref() != Some("archived"))
            .map(|p| {
                ProjectDto::from_record(
                    p,
                    active_counts.get(p.id.as_str()).copied().unwrap_or(0),
                    completed_counts.get(p.id.as_str()).copied().unwrap_or(0),
                )
            })
            .collect();
        drop(snap);
        out.sort_by(|a, b| a.order.total_cmp(&b.order));
        out
    }

    /// Creates a new project and returns its UUID.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn create_project(
        &self,
        name: String,
        color_hex: String,
        icon: Option<String>,
    ) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            let pid = create_project_in_snapshot(snap, &name, &color_hex, now)?;
            if icon.is_some() {
                update_project_in_snapshot(snap, &pid, &name, &color_hex, icon.as_deref(), now)?;
            }
            Ok(pid)
        })
    }

    /// Updates a project's name, color, and icon.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn update_project(
        &self,
        project_id: String,
        name: String,
        color_hex: String,
        icon: Option<String>,
    ) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            update_project_in_snapshot(snap, &project_id, &name, &color_hex, icon.as_deref(), now)
                .map_err(Into::into)
        })
    }

    /// Toggles archive status on a project.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_archive_project(&self, project_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            let _ = toggle_archive_project_in_snapshot(snap, &project_id, now)?;
            Ok(())
        })
    }

    /// Archives a project, optionally completing all pending top-level tasks inside it first.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn archive_project_with_tasks(
        &self,
        project_id: String,
        complete_pending: bool,
    ) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            if complete_pending {
                for task in &mut snap.tasks {
                    if task.project_id.as_deref() == Some(project_id.as_str())
                        && !task.completed
                        && !task.is_cancelled()
                        && !task.is_trashed()
                    {
                        task.completed = true;
                        task.completed_at = Some(now);
                        task.updated_at = now;
                    }
                }
            }
            if let Some(proj) = snap.projects.iter_mut().find(|p| p.id == project_id) {
                proj.status = Some("archived".to_string());
                proj.updated_at = Some(now);
                Ok(())
            } else {
                Err(crate::error::MobileError::NotFound {
                    detail: format!("Project not found: {project_id}"),
                })
            }
        })
    }

    /// Reorders projects according to the provided ordered ID list.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned Vec values"
    )]
    pub fn reorder_projects(&self, ordered_ids: Vec<String>) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            reorder_projects_in_snapshot(snap, &ordered_ids, now);
            Ok(())
        })
    }

    /// Permanently deletes a project (tasks in it move back to Inbox).
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn delete_project(&self, project_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            delete_project_in_snapshot(snap, &project_id, now)?;
            Ok(())
        })
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn list_project_sections(&self, project_id: String) -> Vec<ProjectSectionDto> {
        let snap = self.snapshot.read();
        let mut counts: HashMap<&str, u32> = HashMap::new();
        for t in &snap.tasks {
            if t.parent_id.is_none()
                && !t.completed
                && !t.is_cancelled()
                && !t.is_trashed()
                && t.project_id.as_deref() == Some(project_id.as_str())
                && let Some(sid) = t.section_id.as_deref()
            {
                *counts.entry(sid).or_insert(0) += 1;
            }
        }
        let out = sections_for_project(&snap, &project_id)
            .iter()
            .map(|s| {
                ProjectSectionDto::from_record(s, counts.get(s.id.as_str()).copied().unwrap_or(0))
            })
            .collect();
        drop(snap);
        out
    }

    /// Creates a custom section inside `project_id` and returns its UUID.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn create_project_section(&self, project_id: String, name: String) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            create_section_in_snapshot(snap, &project_id, &name, now).map_err(Into::into)
        })
    }

    /// Renames an existing project section.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn rename_project_section(&self, section_id: String, name: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            rename_section_in_snapshot(snap, &section_id, &name, now).map_err(Into::into)
        })
    }

    /// Deletes a project section (moving its tasks back to unsectioned) and writes a tombstone.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn delete_project_section(&self, section_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            delete_section_in_snapshot(snap, &section_id, now).map_err(Into::into)
        })
    }

    /// Moves a task into a project section (or clears section when `None`).
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn move_task_to_section(
        &self,
        task_id: String,
        section_id: Option<String>,
    ) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            move_task_to_section_in_snapshot(snap, &task_id, section_id.as_deref(), now)
                .map_err(Into::into)
        })
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_eisenhower_matrix(&self, locale: String) -> MatrixViewDto {
        let today = Local::now().date_naive();
        let now = now_epoch_ms();
        let vault_dir = self.auth.current_vault_dir();
        let snap = self.snapshot.read();
        build_matrix_view_dto(&snap, today, now, parse_locale(&locale), &vault_dir)
    }

    /// Reclassifies a task into an Eisenhower Matrix quadrant (updating priority & schedule).
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn move_task_to_matrix_quadrant(
        &self,
        task_id: String,
        quadrant: MobileMatrixQuadrant,
    ) -> MobileResult<()> {
        let today = Local::now().date_naive();
        self.mutate_and_save(|snap, now| {
            apply_matrix_drop_in_snapshot(snap, &task_id, quadrant.into(), today, now)
                .map_err(Into::into)
        })
    }

    #[must_use]
    pub fn list_tags(&self) -> Vec<TagDto> {
        let snap = self.snapshot.read();
        collect_tag_summaries(&snap, "", TagSortOrder::CountDesc)
            .iter()
            .map(TagDto::from)
            .collect()
    }

    /// Creates a new tag.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn create_tag(&self, name: String, color_hex: String) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            create_tag_in_snapshot(snap, &name, &color_hex, now).map_err(Into::into)
        })
    }

    /// Renames a tag across all tasks.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn rename_tag(&self, old_name: String, new_name: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            rename_tag_in_snapshot(snap, &old_name, &new_name, now).map_err(Into::into)
        })
    }

    /// Updates a tag's hex color.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn update_tag_color(&self, tag_name: String, color_hex: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            update_tag_color_in_snapshot(snap, &tag_name, &color_hex, now).map_err(Into::into)
        })
    }

    /// Deletes a tag from the registry and strips it from all tasks.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn delete_tag(&self, tag_name: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            delete_tag_in_snapshot(snap, &tag_name, now);
            Ok(())
        })
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_week_strip(&self, selected_date_ms: i64, locale: String) -> Vec<WeekDayCellDto> {
        let snap = self.snapshot.read();
        let today = Local::now().date_naive();
        let selected = local_ms_to_naive_date(if selected_date_ms > 0 {
            selected_date_ms
        } else {
            now_epoch_ms()
        });
        let strings = strings_for(parse_locale(&locale));
        build_week_strip(&snap, selected, today, strings)
            .iter()
            .map(WeekDayCellDto::from)
            .collect()
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_month_grid(
        &self,
        anchor_date_ms: i64,
        selected_date_ms: i64,
        locale: String,
    ) -> Vec<WeekDayCellDto> {
        let snap = self.snapshot.read();
        let today = Local::now().date_naive();
        let now = now_epoch_ms();
        let anchor = local_ms_to_naive_date(if anchor_date_ms > 0 {
            anchor_date_ms
        } else {
            now
        });
        let selected = local_ms_to_naive_date(if selected_date_ms > 0 {
            selected_date_ms
        } else {
            now
        });
        let strings = strings_for(parse_locale(&locale));
        build_month_grid(&snap, anchor, selected, today, strings)
            .iter()
            .map(WeekDayCellDto::from)
            .collect()
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_recurring_overview(&self, locale: String) -> RecurringOverviewDto {
        let loc = parse_locale(&locale);
        let today = Local::now().date_naive();
        let now = now_epoch_ms();
        let vault_dir = self.auth.current_vault_dir();
        let (active, ended) = {
            let snap = self.snapshot.read();
            let ov = partition_recurring_tasks(&snap);
            let active = ov
                .active
                .iter()
                .filter_map(|t| {
                    build_recurring_series_item_dto(&snap, t, today, now, loc, &vault_dir)
                })
                .collect();
            let ended = ov
                .ended
                .iter()
                .filter_map(|t| {
                    build_recurring_series_item_dto(&snap, t, today, now, loc, &vault_dir)
                })
                .collect();
            drop(snap);
            (active, ended)
        };
        RecurringOverviewDto { active, ended }
    }

    #[must_use]
    pub fn get_statistics(&self, range: MobileStatsRange) -> TasksStatisticsDto {
        let today = Local::now().date_naive();
        let stats = {
            let snap = self.snapshot.read();
            compute_task_statistics(&snap, range.into(), today, now_epoch_ms())
        };
        TasksStatisticsDto::from(&stats)
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn parse_natural_task(&self, raw_text: String, locale: String) -> ParsedNaturalTaskDto {
        let known: Vec<KnownProjectRef> = self
            .snapshot
            .read()
            .projects
            .iter()
            .filter(|p| p.status.as_deref() != Some("archived"))
            .map(|p| KnownProjectRef {
                id: p.id.clone(),
                name: p.name.clone(),
            })
            .collect();
        let parsed = parse_natural_task_command(&raw_text, now_epoch_ms(), &known);
        let summary = parsed
            .repeat_config
            .as_ref()
            .map_or_default(|cfg| format_repeat_summary(cfg, parse_locale(&locale)));
        ParsedNaturalTaskDto::from_parsed(&parsed, summary)
    }

    /// Parses voice/natural text, auto-creates a matched new project if indicated, and saves the new task.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn quick_create_from_natural_text(
        &self,
        raw_text: String,
        default_date_ms: Option<i64>,
    ) -> MobileResult<String> {
        self.mutate_and_save(|snap, now| {
            let known: Vec<KnownProjectRef> = snap
                .projects
                .iter()
                .filter(|p| p.status.as_deref() != Some("archived"))
                .map(|p| KnownProjectRef {
                    id: p.id.clone(),
                    name: p.name.clone(),
                })
                .collect();
            let parsed = parse_natural_task_command(&raw_text, now, &known);
            let project_id = if parsed.is_new_project
                && let Some(name) = parsed.project_name.as_deref()
            {
                Some(create_project_in_snapshot(snap, name, "#4772FA", now)?)
            } else {
                parsed.project_id
            };
            let sched = parsed.scheduled_date.or(default_date_ms);
            let due = parsed.due_date.or(sched);
            let input = NewTaskInput {
                title: parsed.title,
                description: None,
                scheduled_date: sched,
                due_date: due,
                has_time: parsed.has_time,
                duration: None,
                priority: parsed.priority,
                project_id,
                section_id: None,
                tags: parsed.tags,
                repeat_config: parsed.repeat_config,
                reminders: (!parsed.reminders.is_empty()).then_some(parsed.reminders),
                attachments: None,
            };
            create_task_in_snapshot(snap, input, now).map_err(Into::into)
        })
    }

    #[must_use]
    pub fn compute_upcoming_alarms(&self, horizon_hours: u32) -> Vec<ScheduledAlarmDto> {
        let snap = self.snapshot.read();
        compute_upcoming_android_alarms(&snap, now_epoch_ms(), horizon_hours)
    }

    /// Handles a lockscreen alarm action (`DISMISS`, `SNOOZE`, `COMPLETE`) directly in native Rust.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn handle_alarm_action(
        &self,
        alarm_id: String,
        action: String,
        snooze_minutes: i32,
    ) -> MobileResult<bool> {
        self.mutate_and_save(|snap, now| {
            Ok(apply_alarm_action_in_snapshot(
                snap,
                &alarm_id,
                &action,
                snooze_minutes,
                now,
            ))
        })
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn build_widget_dashboard(
        &self,
        mode: MobileTaskViewMode,
        selected_date_ms: i64,
        locale: String,
    ) -> WidgetDashboardDto {
        let now = now_epoch_ms();
        let today = Local::now().date_naive();
        let selected = local_ms_to_naive_date(if selected_date_ms > 0 {
            selected_date_ms
        } else {
            now
        });
        let strings = strings_for(parse_locale(&locale));
        let vault_dir = self.auth.current_vault_dir();
        let (today_count, inbox_count, overdue_count, items) = {
            let snap = self.snapshot.read();
            let view = filter_tasks_for_view(
                &snap,
                mode.into(),
                selected,
                None,
                true,
                today,
                now,
                strings,
            );
            let by_id: HashMap<&str, &notoplus_domain::models::TaskRecord> =
                snap.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
            let items = view
                .active
                .iter()
                .take(30)
                .map(|r| {
                    TaskRowDto::from_projected(
                        r,
                        by_id.get(r.source_task_id.as_str()).copied(),
                        &vault_dir,
                    )
                })
                .collect();
            drop(snap);
            (
                view.timeline_today_count,
                view.inbox_count,
                view.overdue_count,
                items,
            )
        };
        WidgetDashboardDto {
            today_count,
            inbox_count,
            overdue_count,
            lunar_today: format_lunar_badge(today),
            lunar_selected: format_lunar_badge(selected),
            items,
        }
    }

    /// Runs two-way sync using the active primary storage provider (`GoogleDrive` or `PCloud`,
    /// storing `nototasks_data.json`) plus optional two-way Google Tasks API reconciliation.
    ///
    /// # Errors
    /// Returns `MobileError::Auth` or `MobileError::Sync`.
    pub fn sync_tasks_now(&self, force_full_gtasks: bool) -> MobileResult<TasksSyncReportDto> {
        self.sync_tasks_now_inner(force_full_gtasks, &ManualSyncEndpoints::default())
    }
}

impl TasksMobileEngine {
    pub(crate) fn sync_tasks_now_inner(
        &self,
        force_full_gtasks: bool,
        endpoints: &ManualSyncEndpoints,
    ) -> MobileResult<TasksSyncReportDto> {
        if self.pending_transition.lock().is_some() {
            return Err(MobileError::Validation {
                detail: "Waiting for Local Merge or Keep Separate choice before syncing"
                    .to_string(),
            });
        }
        let active_key = self.auth.current_profile_key();
        let (desired_key, _, _) = self.auth.desired_profile_from_auth();
        if active_key == VaultProfileKey::Local || active_key != desired_key {
            return Err(MobileError::Validation {
                detail:
                    "Active vault does not match signed-in cloud account; transition vault first"
                        .to_string(),
            });
        }
        let gen_before = self.vault_generation.load(Ordering::Acquire);
        let vault_dir = self.auth.current_vault_dir();
        let tasks_path = vault_dir.join("task").join("tasks.json");
        let rt = shared_mobile_runtime()?;
        let rev_before = self.dirty_tracker.current_revision();
        let (mut merged, report) = match self.auth.get_cloud_provider() {
            MobileCloudProvider::GoogleDrive => {
                let (auth_manager, client_cfg) =
                    self.auth
                        .google_drive_sync_context()
                        .ok_or_else(|| MobileError::Auth {
                            detail: "Google account not connected for Google Drive sync"
                                .to_string(),
                        })?;
                let rep = rt.block_on(run_manual_sync_async(ManualSyncParams {
                    vault_dir: &vault_dir,
                    auth_manager,
                    client_cfg: &client_cfg,
                    endpoints,
                    dirty_tracker: &self.dirty_tracker,
                    single_flight: &self.single_flight,
                    widget_root_override: Some(self.auth.data_dir_path()),
                    theme: ThemeMode::System,
                    locale: LocaleMode::Vi,
                    now_ms: None,
                    force_full_google_tasks_sync: force_full_gtasks,
                }))?;
                let snap = load_tasks_snapshot(&tasks_path)?;
                (snap, rep)
            }
            MobileCloudProvider::PCloud => {
                let pcloud_client = if let Some(meta) = self.auth.pcloud_meta() {
                    let bearer =
                        self.auth
                            .load_pcloud_token()?
                            .ok_or_else(|| MobileError::Auth {
                                detail: "pCloud token missing in Android Keystore".to_string(),
                            })?;
                    Some(PCloudClient::new(&meta.api_hostname, bearer)?)
                } else {
                    None
                };
                let gtasks_client = self.auth.build_google_tasks_client();
                if pcloud_client.is_none() && gtasks_client.is_none() {
                    return Err(MobileError::Auth {
                        detail: "No cloud sync provider connected".to_string(),
                    });
                }
                let gt_ref = gtasks_client
                    .as_ref()
                    .map(|c| c as &dyn notoplus_sync::GoogleTasksApi);
                rt.block_on(sync_tasks_via_pcloud_and_gtasks(
                    &vault_dir,
                    pcloud_client.as_ref(),
                    gt_ref,
                    &self.dirty_tracker,
                    &self.single_flight,
                    None,
                    force_full_gtasks,
                ))?
            }
        };
        let now = now_epoch_ms();
        let _persist_guard = self.persist_lock.lock();
        if self.vault_generation.load(Ordering::Acquire) == gen_before
            && self.auth.current_vault_dir() == vault_dir
        {
            let mut snap_guard = self.snapshot.write();
            let had_concurrent_edit = self.dirty_tracker.current_revision() > rev_before;
            if had_concurrent_edit {
                merged = reconcile_tasks_sync_data(&snap_guard, Some(&merged), now).merged;
            }
            let spawned = auto_spawn_missed_tasks(&mut merged, now);
            if had_concurrent_edit || spawned {
                save_tasks_snapshot(&tasks_path, &merged)?;
            }
            *snap_guard = merged;
        }
        Ok(TasksSyncReportDto {
            pulled_tasks: u32::try_from(report.pulled_tasks).unwrap_or(u32::MAX),
            pushed_tasks: u32::try_from(report.pushed_tasks).unwrap_or(u32::MAX),
            deduplicated_count: u32::try_from(report.deduplicated_count).unwrap_or(u32::MAX),
            google_tasks_pulled: u32::try_from(report.google_tasks_pulled).unwrap_or(u32::MAX),
            google_tasks_pushed: u32::try_from(report.google_tasks_pushed).unwrap_or(u32::MAX),
            google_tasks_deleted: u32::try_from(report.google_tasks_deleted).unwrap_or(u32::MAX),
            synced_at_ms: report.synced_at_ms,
        })
    }
}

#[uniffi::export]
impl TasksMobileEngine {
    #[must_use]
    pub fn list_habits_for_date(&self, date_ms: i64, include_archived: bool) -> Vec<HabitRowDto> {
        let date = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            Local::now().date_naive()
        };
        let snap = self.snapshot.read();
        list_habits_for_date(&snap, date, include_archived)
            .into_iter()
            .map(habit_row_to_dto)
            .collect()
    }

    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn get_habit_detail(
        &self,
        habit_id: String,
        date_ms: i64,
        heatmap_weeks: i32,
    ) -> Option<HabitDetailDto> {
        let today = Local::now().date_naive();
        let selected = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            today
        };
        let weeks = u32::try_from(heatmap_weeks.clamp(4, 53)).unwrap_or(20);
        let snap = self.snapshot.read();
        build_habit_detail_dto(&snap, &habit_id, selected, today, weeks)
    }

    /// Creates a new habit and returns its UUID.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    pub fn create_habit(&self, input: HabitUpsertInputDto) -> MobileResult<String> {
        let parsed = habit_upsert_from_dto(input);
        self.mutate_and_save(|snap, now| {
            create_habit_in_snapshot(snap, parsed, now).map_err(Into::into)
        })
    }

    /// Updates an existing habit configuration.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn update_habit(&self, habit_id: String, input: HabitUpsertInputDto) -> MobileResult<()> {
        let parsed = habit_upsert_from_dto(input);
        self.mutate_and_save(|snap, now| {
            update_habit_in_snapshot(snap, &habit_id, parsed, now).map_err(Into::into)
        })
    }

    /// Toggles check-in completion for a habit on `date_ms`.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_habit_checkin(&self, habit_id: String, date_ms: i64) -> MobileResult<bool> {
        let date = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            Local::now().date_naive()
        };
        self.mutate_and_save(|snap, now| {
            toggle_habit_checkin_in_snapshot(snap, &habit_id, date, now).map_err(Into::into)
        })
    }

    /// Increments or decrements a count habit log on `date_ms` and returns the new value.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn increment_habit_log(
        &self,
        habit_id: String,
        date_ms: i64,
        delta: i32,
    ) -> MobileResult<i32> {
        let date = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            Local::now().date_naive()
        };
        self.mutate_and_save(|snap, now| {
            let v = increment_habit_log_in_snapshot(snap, &habit_id, date, delta, now)?;
            Ok(i32::try_from(v).unwrap_or(i32::MAX))
        })
    }

    /// Toggles skipped (rest day) status for a habit on `date_ms`.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_habit_skip(&self, habit_id: String, date_ms: i64) -> MobileResult<bool> {
        let date = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            Local::now().date_naive()
        };
        self.mutate_and_save(|snap, now| {
            toggle_habit_skip_in_snapshot(snap, &habit_id, date, None, now).map_err(Into::into)
        })
    }

    /// Saves or clears a short daily reflection note for a habit on `date_ms`.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn set_habit_log_note(
        &self,
        habit_id: String,
        date_ms: i64,
        note: String,
    ) -> MobileResult<()> {
        let date = if date_ms > 0 {
            local_ms_to_naive_date(date_ms)
        } else {
            Local::now().date_naive()
        };
        self.mutate_and_save(|snap, now| {
            update_habit_log_note_in_snapshot(snap, &habit_id, date, &note, now).map_err(Into::into)
        })
    }

    /// Archives or unarchives a habit and returns the new archived flag.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn toggle_archive_habit(&self, habit_id: String) -> MobileResult<bool> {
        self.mutate_and_save(|snap, now| {
            toggle_archive_habit_in_snapshot(snap, &habit_id, now).map_err(Into::into)
        })
    }

    /// Permanently deletes a habit and cascades tombstones for its logs.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn delete_habit(&self, habit_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            delete_habit_in_snapshot(snap, &habit_id, now).map_err(Into::into)
        })
    }

    /// Lists all Pomodoro/focus sessions stored in `tasks.json`, sorted newest-first.
    #[must_use]
    pub fn list_focus_sessions(&self) -> Vec<FocusSessionDto> {
        let mut out: Vec<FocusSessionDto> = self
            .snapshot
            .read()
            .focus_sessions
            .iter()
            .map(FocusSessionDto::from)
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.ended_at_ms));
        out
    }

    /// Upserts a completed Pomodoro/focus session into `tasks.json` for 2-way pCloud sync.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    pub fn record_focus_session(&self, session: FocusSessionDto) -> MobileResult<()> {
        if session.id.trim().is_empty() {
            return Err(MobileError::Validation {
                detail: "Focus session id cannot be empty".to_string(),
            });
        }
        let rec: notoplus_domain::models::FocusSessionRecord = session.into();
        self.mutate_and_save(|snap, _now| {
            if let Some(tomb) = snap.tombstones.as_mut() {
                tomb.focus_sessions.remove(&rec.id);
            }
            if let Some(existing) = snap.focus_sessions.iter_mut().find(|s| s.id == rec.id) {
                *existing = rec;
            } else {
                snap.focus_sessions.push(rec);
            }
            snap.focus_sessions
                .sort_by_key(|a| std::cmp::Reverse(a.ended_at_ms));
            snap.focus_sessions.truncate(500);
            Ok(())
        })
    }

    /// Deletes a Pomodoro/focus session and records a tombstone so pCloud sync propagates deletion.
    ///
    /// # Errors
    /// Returns `MobileError::Storage`.
    pub fn delete_focus_session(&self, session_id: String) -> MobileResult<()> {
        self.mutate_and_save(|snap, now| {
            snap.focus_sessions.retain(|s| s.id != session_id);
            snap.tombstones
                .get_or_insert_with(Default::default)
                .focus_sessions
                .insert(session_id, now);
            Ok(())
        })
    }

    /// Stores raw attachment bytes into the active account's isolated vault (`attachments/`) and links it to `task_id`.
    ///
    /// # Errors
    /// Returns `MobileError::Validation` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String/Vec values"
    )]
    pub fn add_task_attachment(
        &self,
        task_id: String,
        file_name: String,
        mime_type: Option<String>,
        bytes: Vec<u8>,
    ) -> MobileResult<AttachmentDto> {
        let vault_dir = self.auth.current_vault_dir();
        let now = now_epoch_ms();
        let (record, _) =
            store_attachment_bytes(&vault_dir, &file_name, mime_type.as_deref(), &bytes, now)?;
        let dto = AttachmentDto::from_record(&record, &vault_dir);
        let attach_res = self.mutate_and_save(|snap, ts| {
            add_attachment_to_task_in_snapshot(snap, &task_id, record.clone(), ts)
                .map_err(Into::into)
        });
        if let Err(err) = attach_res {
            let _ = delete_attachment_file(&vault_dir, &record);
            return Err(err);
        }
        Ok(dto)
    }

    /// Unlinks an attachment from `task_id` and removes its local cached file if no other task references it.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound` or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn remove_task_attachment(
        &self,
        task_id: String,
        attachment_id: String,
    ) -> MobileResult<()> {
        let vault_dir = self.auth.current_vault_dir();
        let removed_and_still_used = self.mutate_and_save(|snap, now| {
            let removed =
                remove_attachment_from_task_in_snapshot(snap, &task_id, &attachment_id, now)?;
            let still_used = removed.as_ref().is_some_and(|rem| {
                snap.tasks.iter().any(|t| {
                    t.attachments
                        .as_ref()
                        .is_some_and(|list| list.iter().any(|a| a.id == rem.id))
                })
            });
            Ok((removed, still_used))
        })?;
        if let (Some(rem), false) = removed_and_still_used {
            let _ = delete_attachment_file(&vault_dir, &rem);
        }
        Ok(())
    }

    /// Ensures an attachment file exists locally inside the active vault (downloading lazily from
    /// Google Drive or pCloud on first open/preview) and returns its absolute local file path.
    ///
    /// # Errors
    /// Returns `MobileError::NotFound`, `MobileError::Auth`, `MobileError::Sync`, or `MobileError::Storage`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "UniFFI exported methods accept owned String values"
    )]
    pub fn ensure_attachment_local_path(
        &self,
        task_id: String,
        attachment_id: String,
    ) -> MobileResult<String> {
        let vault_dir = self.auth.current_vault_dir();
        let att = {
            let snap = self.snapshot.read();
            snap.tasks
                .iter()
                .find(|t| t.id == task_id)
                .and_then(|t| t.attachments.as_ref())
                .and_then(|list| list.iter().find(|a| a.id == attachment_id))
                .cloned()
                .ok_or_else(|| MobileError::NotFound {
                    detail: format!("Attachment {attachment_id} not found on task {task_id}"),
                })?
        };
        if let Some(existing) = existing_local_attachment_path(&vault_dir, &att) {
            return Ok(existing.to_string_lossy().into_owned());
        }
        let rt = shared_mobile_runtime()?;
        let provider_tag =
            att.cloud_provider
                .as_deref()
                .unwrap_or_else(|| match self.auth.get_cloud_provider() {
                    MobileCloudProvider::GoogleDrive => "gdrive",
                    MobileCloudProvider::PCloud => "pcloud",
                });
        let downloaded = if provider_tag == "gdrive" {
            let (auth_manager, client_cfg) =
                self.auth
                    .google_drive_sync_context()
                    .ok_or_else(|| MobileError::Auth {
                        detail: "Google account not connected to download attachment".to_string(),
                    })?;
            let token_adapter = Arc::new(AuthTokenSourceAdapter::new(
                auth_manager,
                client_cfg,
                ManualSyncEndpoints::default().oauth,
            )?);
            let token_dyn: Arc<dyn AccessTokenSource> = token_adapter;
            let drive = DriveClient::new(DriveEndpoints::default(), token_dyn)?;
            rt.block_on(ensure_attachment_downloaded_drive(&vault_dir, &att, &drive))?
        } else {
            let meta = self.auth.pcloud_meta().ok_or_else(|| MobileError::Auth {
                detail: "pCloud account not connected to download attachment".to_string(),
            })?;
            let bearer = self
                .auth
                .load_pcloud_token()?
                .ok_or_else(|| MobileError::Auth {
                    detail: "pCloud token missing in Android Keystore".to_string(),
                })?;
            let pc = PCloudClient::new(&meta.api_hostname, bearer)?;
            rt.block_on(ensure_attachment_downloaded_pcloud(&vault_dir, &att, &pc))?
        };
        Ok(downloaded.to_string_lossy().into_owned())
    }
}
