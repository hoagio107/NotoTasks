use crate::runtime::shared_tokio_runtime;
use crate::shell::{NotoShell, SyncRunState};
use chrono::{Local, Timelike};
use gpui::{Context, Window};
use notoplus_auth::{
    AuthError, GoogleOAuthClientConfig, GoogleOAuthEndpoints, LOCAL_PROFILE_SUB, PCloudAccountMeta,
    connect_pcloud_from_redirect_url_async, disconnect_pcloud, has_embedded_pcloud_client_id,
    load_active_pcloud_bearer, load_pcloud_account_meta, load_pcloud_client_id,
    run_google_pkce_sign_in_async, run_pcloud_token_sign_in_async, save_pcloud_client_id,
};
use notoplus_domain::filters::active_projects;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{
    CloudSyncProvider, LocaleMode, NotificationKind, StoredNotification, TasksFileSnapshot,
    ThemeMode,
};
use notoplus_domain::tasks_ops::create_or_link_project_for_google_list_in_snapshot;
use notoplus_platform::{
    OsCredentialStore, TaskToastPayload, resolve_desktop_app_data_root,
    resolve_tasks_app_data_root, send_local_task_toast_with_audio,
};
use notoplus_sync::{
    AUTO_SYNC_DEBOUNCE_MS, AUTO_SYNC_FOCUS_COOLDOWN_MS, AUTO_SYNC_GTASKS_POLL_MS,
    AccessTokenSource, AuthTokenSourceAdapter, GoogleTaskTargetType, GoogleTasksApi as _,
    GoogleTasksEndpoints, GoogleTasksHttpClient, GoogleTasksSyncConfig, ManualSyncEndpoints,
    ManualSyncParams, PCloudClient, SyncError, SyncReport, load_google_tasks_sync_config,
    merge_discovered_google_lists, run_manual_sync_async, save_google_tasks_sync_config,
    sync_tasks_via_pcloud_and_gtasks,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyncTriggerSource {
    Manual,
    AutoStartup,
    AutoDebounced,
    AutoFocus,
    AutoPoll,
}

impl SyncTriggerSource {
    const fn is_auto(self) -> bool {
        !matches!(self, Self::Manual)
    }
}

struct CompletedTasksSync {
    snapshot: TasksFileSnapshot,
    report: SyncReport,
    gtasks_config: GoogleTasksSyncConfig,
}

/// Resolves `%LOCALAPPDATA%\NotoTasks` for standalone pCloud metadata, performing a one-time
/// non-destructive copy of legacy `pcloud_account.json` / `pcloud_client_id.txt` from `%LOCALAPPDATA%\NotoPlus`
/// if present so existing users stay signed in seamlessly after splitting `NotoTasks` and `NotoPlus`.
pub(crate) fn tasks_pcloud_data_dir() -> PathBuf {
    let target =
        resolve_tasks_app_data_root().unwrap_or_else(|_| std::env::temp_dir().join("NotoTasks"));
    let _ = std::fs::create_dir_all(&target);
    if let Ok(legacy_dir) = resolve_desktop_app_data_root()
        && legacy_dir != target
    {
        for file_name in ["pcloud_account.json", "pcloud_client_id.txt"] {
            let src = legacy_dir.join(file_name);
            let dst = target.join(file_name);
            if src.is_file() && !dst.is_file() {
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }
    target
}

fn format_sync_error(err: &SyncError, locale: LocaleMode) -> String {
    let strings = desktop_strings_for(locale);
    match err {
        SyncError::Offline(_) | SyncError::Unauthorized => strings.sync_offline_error.to_string(),
        SyncError::GoogleTasksScopeRequired => strings.sync_scope_required_error.to_string(),
        SyncError::SyncInProgress => strings.sync_in_progress_error.to_string(),
        other => other.to_string(),
    }
}

fn format_sync_alert_ok(report: &SyncReport, locale: LocaleMode) -> (String, String) {
    match locale {
        LocaleMode::Vi => (
            "Đồng bộ công việc hoàn tất".to_string(),
            format!(
                "Tải về: {} • Đẩy lên: {}",
                report.pulled_tasks + report.google_tasks_pulled,
                report.pushed_tasks + report.google_tasks_pushed,
            ),
        ),
        LocaleMode::En => (
            "Tasks Sync Completed".to_string(),
            format!(
                "Pulled: {} • Pushed: {}",
                report.pulled_tasks + report.google_tasks_pulled,
                report.pushed_tasks + report.google_tasks_pushed,
            ),
        ),
    }
}

fn has_cloud_connection_for(
    provider: CloudSyncProvider,
    has_pcloud: bool,
    has_google: bool,
    gtasks_enabled: bool,
) -> bool {
    match provider {
        CloudSyncProvider::GoogleDrive => has_google,
        CloudSyncProvider::PCloud => has_pcloud || (has_google && gtasks_enabled),
    }
}

struct TasksSyncJob {
    vault_dir: PathBuf,
    cloud_provider: CloudSyncProvider,
    pcloud_meta: Option<PCloudAccountMeta>,
    manager: Arc<notoplus_auth::AuthSessionManager>,
    google_cfg: Option<GoogleOAuthClientConfig>,
    has_google_session: bool,
    dirty_tracker: notoplus_sync::DirtyTracker,
    single_flight: notoplus_sync::SyncSingleFlight,
    tasks_watcher: Option<Arc<notoplus_storage::WorkspaceWatcher>>,
    theme: ThemeMode,
    locale: LocaleMode,
    force_full_gtasks: bool,
}

fn execute_tasks_sync_job(job: &TasksSyncJob) -> Result<CompletedTasksSync, SyncError> {
    let rt = shared_tokio_runtime().map_err(SyncError::Offline)?;
    if let Some(w) = job.tasks_watcher.as_ref() {
        w.mark_self_write();
    }

    let (snapshot, report) = match job.cloud_provider {
        CloudSyncProvider::GoogleDrive => {
            let cfg = job
                .google_cfg
                .as_ref()
                .filter(|_| job.has_google_session)
                .ok_or(SyncError::Unauthorized)?;
            let endpoints = ManualSyncEndpoints::default();
            let rep = rt.block_on(run_manual_sync_async(ManualSyncParams {
                vault_dir: &job.vault_dir,
                auth_manager: Arc::clone(&job.manager),
                client_cfg: cfg,
                endpoints: &endpoints,
                dirty_tracker: &job.dirty_tracker,
                single_flight: &job.single_flight,
                widget_root_override: None,
                theme: job.theme,
                locale: job.locale,
                now_ms: None,
                force_full_google_tasks_sync: job.force_full_gtasks,
            }))?;
            let snap =
                notoplus_storage::load_tasks_snapshot(&job.vault_dir.join("task/tasks.json"))?;
            (snap, rep)
        }
        CloudSyncProvider::PCloud => {
            let pcloud_client = if let Some(meta) = job.pcloud_meta.as_ref() {
                let bearer =
                    load_active_pcloud_bearer(&tasks_pcloud_data_dir(), &OsCredentialStore)
                        .map_err(|_cred_err| SyncError::Unauthorized)?
                        .ok_or(SyncError::Unauthorized)?;
                Some(PCloudClient::new(&meta.api_hostname, bearer)?)
            } else {
                None
            };
            let gtasks_client: Option<GoogleTasksHttpClient> = if job.has_google_session
                && let Some(cfg) = job.google_cfg.as_ref()
            {
                let adapter = Arc::new(AuthTokenSourceAdapter::new(
                    Arc::clone(&job.manager),
                    cfg.clone(),
                    GoogleOAuthEndpoints::default(),
                )?);
                let token_dyn: Arc<dyn AccessTokenSource> = adapter;
                Some(GoogleTasksHttpClient::new(
                    GoogleTasksEndpoints::default(),
                    token_dyn,
                )?)
            } else {
                None
            };
            if pcloud_client.is_none() && gtasks_client.is_none() {
                return Err(SyncError::Unauthorized);
            }
            let gt_ref = gtasks_client
                .as_ref()
                .map(|c| c as &dyn notoplus_sync::GoogleTasksApi);
            rt.block_on(sync_tasks_via_pcloud_and_gtasks(
                &job.vault_dir,
                pcloud_client.as_ref(),
                gt_ref,
                &job.dirty_tracker,
                &job.single_flight,
                None,
                job.force_full_gtasks,
            ))?
        }
    };

    let gtasks_config = load_google_tasks_sync_config(&job.vault_dir).unwrap_or_default();
    Ok(CompletedTasksSync {
        snapshot,
        report,
        gtasks_config,
    })
}

fn save_gtasks_config_async(
    vault_dir: PathBuf,
    cfg: GoogleTasksSyncConfig,
    cx: &mut Context<NotoShell>,
) {
    cx.spawn(async move |this, async_cx| {
        let res = async_cx
            .background_executor()
            .spawn(async move { save_google_tasks_sync_config(&vault_dir, &cfg) })
            .await;
        if let Err(err) = res {
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.set_status_error(err.to_string());
                inner_cx.notify();
            });
        }
    })
    .detach();
}

impl NotoShell {
    pub(crate) fn start_pcloud_connect(&mut self, cx: &mut Context<Self>) {
        if self.pcloud_connecting {
            return;
        }
        let pcloud_dir = tasks_pcloud_data_dir();
        let typed = self
            .pcloud_client_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let client_id = if typed.is_empty() {
            load_pcloud_client_id(&pcloud_dir).unwrap_or_default()
        } else {
            typed
        };
        if client_id.is_empty() {
            self.set_status_error(desktop_strings_for(self.locale).pcloud_missing_client_id);
            cx.notify();
            return;
        }
        if !has_embedded_pcloud_client_id() {
            let _ = save_pcloud_client_id(&pcloud_dir, &client_id);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.pcloud_cancel_flag = Some(Arc::clone(&cancel));
        self.pcloud_connecting = true;
        self.clear_status();
        cx.notify();

        cx.spawn(async move |this, async_cx| {
            let outcome: Result<PCloudAccountMeta, AuthError> = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(AuthError::OAuthRejected)?;
                    let creds = OsCredentialStore;
                    rt.block_on(run_pcloud_token_sign_in_async(
                        &pcloud_dir,
                        &creds,
                        &client_id,
                        cancel,
                    ))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.pcloud_connecting = false;
                shell.pcloud_cancel_flag = None;
                match outcome {
                    Ok(meta) => {
                        shell.pcloud_meta = Some(meta);
                        shell.clear_status();
                        shell.trigger_manual_sync(inner_cx);
                    }
                    Err(AuthError::Cancelled) => {}
                    Err(err) => {
                        shell.set_status_error(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn connect_pcloud_from_pasted_url(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(flag) = self.pcloud_cancel_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        let pcloud_dir = tasks_pcloud_data_dir();
        let typed = self
            .pcloud_client_id_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let client_id = if typed.is_empty() {
            load_pcloud_client_id(&pcloud_dir).unwrap_or_default()
        } else {
            typed
        };
        let pasted = self
            .pcloud_callback_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if client_id.is_empty() || pasted.is_empty() {
            self.set_status_error(desktop_strings_for(self.locale).pcloud_missing_client_id);
            cx.notify();
            return;
        }
        self.pcloud_callback_input
            .update(cx, |s, c| s.set_value("", window, c));
        self.pcloud_connecting = true;
        cx.notify();

        cx.spawn(async move |this, async_cx| {
            let outcome: Result<PCloudAccountMeta, AuthError> = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(AuthError::OAuthRejected)?;
                    let creds = OsCredentialStore;
                    rt.block_on(connect_pcloud_from_redirect_url_async(
                        &pcloud_dir,
                        &creds,
                        &client_id,
                        &pasted,
                        None,
                    ))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.pcloud_connecting = false;
                match outcome {
                    Ok(meta) => {
                        shell.pcloud_meta = Some(meta);
                        shell.clear_status();
                        shell.trigger_manual_sync(inner_cx);
                    }
                    Err(err) => {
                        shell.set_status_error(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn cancel_pcloud_connect(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = self.pcloud_cancel_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.pcloud_connecting = false;
        cx.notify();
    }

    pub(crate) fn disconnect_pcloud_account(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = self.pcloud_cancel_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.pcloud_connecting = false;
        let pcloud_dir = tasks_pcloud_data_dir();
        self.pcloud_meta = None;
        self.clear_status();
        cx.notify();
        cx.background_executor()
            .spawn(async move {
                if let Err(err) = disconnect_pcloud(&pcloud_dir, &OsCredentialStore) {
                    log::warn!("Failed clearing pCloud credentials on disconnect: {err}");
                }
            })
            .detach();
    }

    pub(crate) fn start_google_tasks_sign_in(&mut self, cx: &mut Context<Self>) {
        let Some(cfg) = self.client_config.clone() else {
            self.set_status_error(desktop_strings_for(self.locale).auth_missing_client_id);
            cx.notify();
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.oauth_cancel_flag = Some(Arc::clone(&cancel));
        self.google_connecting = true;
        let manager = Arc::clone(&self.auth_manager);
        let vault_dir = self.active_vault_path();
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let locale = self.locale;
        cx.notify();

        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(AuthError::OAuthRejected)?;
                    rt.block_on(run_google_pkce_sign_in_async(
                        &manager,
                        &cfg,
                        Some(&vault_dir),
                        locale,
                        theme,
                        cancel,
                    ))
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.google_connecting = false;
                shell.oauth_cancel_flag = None;
                match outcome {
                    Ok(acc) => {
                        shell.active_account = Some(acc);
                        shell.gtasks_scope_required = false;
                        shell.clear_status();
                        if shell.prefs.cloud_sync_provider == CloudSyncProvider::GoogleDrive {
                            shell.trigger_manual_sync(inner_cx);
                        }
                        if shell.google_tasks_config.is_enabled
                            || shell.prefs.cloud_sync_provider == CloudSyncProvider::PCloud
                        {
                            shell.refresh_google_task_lists(inner_cx);
                        }
                    }
                    Err(AuthError::Cancelled) => {}
                    Err(err) => {
                        shell.set_status_error(err.to_string());
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn sign_out_google_tasks(&mut self, cx: &mut Context<Self>) {
        let _ = self.auth_manager.sign_out_active();
        self.active_account = None;
        self.gtasks_scope_required = false;
        cx.notify();
    }

    pub(crate) fn set_cloud_sync_provider(
        &mut self,
        provider: CloudSyncProvider,
        cx: &mut Context<Self>,
    ) {
        if self.prefs.cloud_sync_provider == provider {
            return;
        }
        self.prefs.cloud_sync_provider = provider;
        self.clear_status();
        self.persist_prefs_async(cx);
        cx.notify();
    }

    pub(crate) fn has_any_cloud_connection(&self) -> bool {
        let has_google = self
            .active_account
            .as_ref()
            .is_some_and(|a| a.google_sub != LOCAL_PROFILE_SUB)
            && self.client_config.is_some();
        has_cloud_connection_for(
            self.prefs.cloud_sync_provider,
            self.pcloud_meta.is_some(),
            has_google,
            self.google_tasks_config.is_enabled,
        )
    }

    pub(crate) fn trigger_manual_sync(&mut self, cx: &mut Context<Self>) {
        self.trigger_sync_with_source(SyncTriggerSource::Manual, false, cx);
    }

    pub(crate) fn trigger_force_full_google_tasks_sync(&mut self, cx: &mut Context<Self>) {
        self.trigger_sync_with_source(SyncTriggerSource::Manual, true, cx);
    }

    pub(crate) fn trigger_sync_with_source(
        &mut self,
        source: SyncTriggerSource,
        force_full_gtasks: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.has_any_cloud_connection() {
            if !source.is_auto() {
                self.settings_modal_open = true;
                self.settings_tab = crate::shell::settings_modal::TasksSettingsTab::Sync;
                self.set_status_info(desktop_strings_for(self.locale).pcloud_subtitle);
                cx.notify();
            }
            return;
        }
        if source.is_auto() && !self.prefs.auto_sync_enabled {
            return;
        }
        if self.sync_state == SyncRunState::Syncing {
            if source == SyncTriggerSource::AutoDebounced {
                self.auto_sync.pending_retry = true;
            }
            return;
        }

        self.flush_detail_auto_save_blocking(cx);
        self.sync_state = SyncRunState::Syncing;
        if !source.is_auto() {
            self.clear_status();
        }
        cx.notify();

        let job = TasksSyncJob {
            vault_dir: self.active_vault_path(),
            cloud_provider: self.prefs.cloud_sync_provider,
            pcloud_meta: self.pcloud_meta.clone(),
            manager: Arc::clone(&self.auth_manager),
            google_cfg: self.client_config.clone(),
            has_google_session: self
                .active_account
                .as_ref()
                .is_some_and(|a| a.google_sub != LOCAL_PROFILE_SUB),
            dirty_tracker: self.dirty_tracker.clone(),
            single_flight: self.single_flight.clone(),
            tasks_watcher: self.tasks_ui.tasks_watcher.clone(),
            theme: if self.is_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            locale: self.locale,
            force_full_gtasks,
        };

        cx.spawn(async move |this, async_cx| {
            let outcome = async_cx
                .background_executor()
                .spawn(async move { execute_tasks_sync_job(&job) })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.sync_state = SyncRunState::Idle;
                match outcome {
                    Ok(done) => {
                        shell.gtasks_scope_required = false;
                        shell.snapshot = done.snapshot;
                        shell.google_tasks_config = done.gtasks_config;
                        let mut prefs_changed = false;
                        if let Some(tomb) = shell.snapshot.tombstones.as_ref() {
                            let before = shell.prefs.focus_sessions.len();
                            shell
                                .prefs
                                .focus_sessions
                                .retain(|s| !tomb.focus_sessions.contains_key(&s.id));
                            if shell.prefs.focus_sessions.len() != before {
                                prefs_changed = true;
                            }
                        }
                        for rec in &shell.snapshot.focus_sessions {
                            if !shell.prefs.focus_sessions.iter().any(|p| p.id == rec.id) {
                                shell.prefs.focus_sessions.push(rec.clone());
                                prefs_changed = true;
                            }
                        }
                        if prefs_changed {
                            shell.prefs.focus_sessions.sort_by_key(|a| a.ended_at_ms);
                            shell.persist_prefs_async(inner_cx);
                        }
                        if !source.is_auto() && shell.prefs.notifications.sync_alerts {
                            let now_ms = Local::now().timestamp_millis();
                            let (title, detail) = format_sync_alert_ok(&done.report, shell.locale);
                            shell.push_notification_entry(
                                StoredNotification {
                                    id: format!("sync-ok-{now_ms}"),
                                    task_id: None,
                                    title,
                                    detail,
                                    created_at_ms: now_ms,
                                    unread: true,
                                    kind: NotificationKind::SyncAlert,
                                },
                                inner_cx,
                            );
                        }
                        shell.last_sync_report = Some(done.report);
                        shell.refresh_view_cache();
                        if shell.auto_sync.pending_retry {
                            shell.auto_sync.pending_retry = false;
                            shell.auto_sync.dirty_since_ms = Some(Local::now().timestamp_millis());
                        }
                    }
                    Err(err) => {
                        if matches!(err, SyncError::GoogleTasksScopeRequired) {
                            shell.gtasks_scope_required = true;
                        }
                        let msg = format_sync_error(&err, shell.locale);
                        if !matches!(err, SyncError::SyncInProgress) {
                            shell.push_sync_error_alert(&msg, inner_cx);
                            shell.set_status_error(msg);
                        } else if !source.is_auto() {
                            shell.set_status_error(msg);
                        }
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    fn push_sync_error_alert(&mut self, msg: &str, cx: &mut Context<Self>) {
        if !self.prefs.notifications.sync_alerts {
            return;
        }
        let now_local = Local::now();
        let now_ms = now_local.timestamp_millis();
        let title = match self.locale {
            LocaleMode::Vi => "Đồng bộ công việc thất bại",
            LocaleMode::En => "Tasks Sync Failed",
        }
        .to_string();
        self.push_notification_entry(
            StoredNotification {
                id: format!("sync-err-{now_ms}"),
                task_id: None,
                title: title.clone(),
                detail: msg.to_string(),
                created_at_ms: now_ms,
                unread: true,
                kind: NotificationKind::SyncAlert,
            },
            cx,
        );
        let now_minutes = u16::try_from(now_local.hour() * 60 + now_local.minute()).unwrap_or(0);
        let dnd_active = self.prefs.notifications.is_within_dnd(now_minutes);
        if self.prefs.notifications.desktop_push && !dnd_active {
            let audio = self.toast_audio_mode();
            let payload = TaskToastPayload {
                title,
                body: msg.to_string(),
                attribution: desktop_strings_for(self.locale).tasks_app_title.to_string(),
            };
            cx.background_executor()
                .spawn(async move {
                    if let Err(toast_err) = send_local_task_toast_with_audio(&payload, audio) {
                        log::warn!("Failed dispatching sync error toast: {toast_err}");
                    }
                })
                .detach();
        }
    }

    pub(crate) fn refresh_google_task_lists(&mut self, cx: &mut Context<Self>) {
        let Some(cfg) = self.client_config.clone() else {
            return;
        };
        if self.active_account.is_none() {
            return;
        }
        let vault_dir = self.active_vault_path();
        let manager = Arc::clone(&self.auth_manager);
        let mut existing_cfg = self.google_tasks_config.clone();
        let projects = self.snapshot.projects.clone();

        cx.spawn(async move |this, async_cx| {
            let outcome: Result<GoogleTasksSyncConfig, SyncError> = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(SyncError::Offline)?;
                    let adapter = Arc::new(AuthTokenSourceAdapter::new(
                        manager,
                        cfg,
                        GoogleOAuthEndpoints::default(),
                    )?);
                    let token_dyn: Arc<dyn AccessTokenSource> = adapter;
                    let client =
                        GoogleTasksHttpClient::new(GoogleTasksEndpoints::default(), token_dyn)?;
                    let lists = rt.block_on(client.list_task_lists())?;
                    existing_cfg.mappings =
                        merge_discovered_google_lists(&existing_cfg.mappings, &lists, &projects);
                    save_google_tasks_sync_config(&vault_dir, &existing_cfg)?;
                    Ok(existing_cfg)
                })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                match outcome {
                    Ok(cfg) => {
                        shell.gtasks_scope_required = false;
                        shell.google_tasks_config = cfg;
                        shell.clear_status();
                    }
                    Err(err) => {
                        if matches!(err, SyncError::GoogleTasksScopeRequired) {
                            shell.gtasks_scope_required = true;
                        }
                        shell.set_status_error(format_sync_error(&err, shell.locale));
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_google_tasks_enabled(&mut self, cx: &mut Context<Self>) {
        self.google_tasks_config.is_enabled = !self.google_tasks_config.is_enabled;
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn toggle_google_list_mapping(&mut self, list_id: &str, cx: &mut Context<Self>) {
        if let Some(m) = self
            .google_tasks_config
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        {
            m.is_enabled = !m.is_enabled;
        }
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn cycle_google_list_target(&mut self, list_id: &str, cx: &mut Context<Self>) {
        let projects = active_projects(&self.snapshot);
        if let Some(m) = self
            .google_tasks_config
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        {
            if m.target_type == GoogleTaskTargetType::Inbox {
                if let Some(first) = projects.first() {
                    m.target_type = GoogleTaskTargetType::Project;
                    m.project_id = Some(first.id.clone());
                }
            } else {
                let next_idx = m
                    .project_id
                    .as_deref()
                    .and_then(|pid| projects.iter().position(|p| p.id == pid))
                    .map_or(0, |i| i + 1);
                if let Some(next_proj) = projects.get(next_idx) {
                    m.project_id = Some(next_proj.id.clone());
                } else {
                    m.target_type = GoogleTaskTargetType::Inbox;
                    m.project_id = None;
                }
            }
        }
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn auto_create_project_for_google_list(
        &mut self,
        list_id: &str,
        cx: &mut Context<Self>,
    ) {
        let Some(title) = self
            .google_tasks_config
            .mappings
            .iter()
            .find(|m| m.google_task_list_id == list_id)
            .map(|m| m.google_task_list_title.clone())
        else {
            return;
        };
        let now_ms = Local::now().timestamp_millis();
        let Ok(pid) = create_or_link_project_for_google_list_in_snapshot(
            &mut self.snapshot,
            list_id,
            &title,
            now_ms,
        ) else {
            return;
        };
        if let Some(m) = self
            .google_tasks_config
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        {
            m.target_type = GoogleTaskTargetType::Project;
            m.project_id = Some(pid);
        }
        self.persist_snapshot_change(cx);
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn poll_auto_sync_tick(&mut self, cx: &mut Context<Self>) {
        if !self.prefs.auto_sync_enabled || !self.has_any_cloud_connection() {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if !self.auto_sync.startup_synced {
            self.auto_sync.startup_synced = true;
            self.auto_sync.last_gtasks_poll_ms = now_ms;
            self.trigger_sync_with_source(SyncTriggerSource::AutoStartup, false, cx);
            return;
        }
        let current_rev = self.dirty_tracker.current_revision();
        if current_rev != self.auto_sync.last_dirty_rev {
            self.auto_sync.last_dirty_rev = current_rev;
            if self.dirty_tracker.pending_changes() > 0 {
                self.auto_sync.dirty_since_ms = Some(now_ms);
            }
        }
        if let Some(since) = self.auto_sync.dirty_since_ms
            && now_ms.saturating_sub(since) >= AUTO_SYNC_DEBOUNCE_MS
            && self.sync_state == SyncRunState::Idle
        {
            self.auto_sync.dirty_since_ms = None;
            self.trigger_sync_with_source(SyncTriggerSource::AutoDebounced, false, cx);
            return;
        }
        let has_gtasks = self.active_account.is_some()
            && self.google_tasks_config.is_enabled
            && self
                .google_tasks_config
                .mappings
                .iter()
                .any(|m| m.is_enabled);
        if has_gtasks
            && self.sync_state == SyncRunState::Idle
            && now_ms.saturating_sub(self.auto_sync.last_gtasks_poll_ms) >= AUTO_SYNC_GTASKS_POLL_MS
        {
            self.auto_sync.last_gtasks_poll_ms = now_ms;
            self.trigger_sync_with_source(SyncTriggerSource::AutoPoll, false, cx);
        }
    }

    pub(crate) fn handle_window_focus_sync(cx: &mut Context<Self>) {
        let pcloud_dir = tasks_pcloud_data_dir();
        cx.spawn(async move |this, async_cx| {
            let meta = async_cx
                .background_executor()
                .spawn(async move { load_pcloud_account_meta(&pcloud_dir) })
                .await;
            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.pcloud_meta = meta;
                let now_ms = Local::now().timestamp_millis();
                if shell.prefs.auto_sync_enabled
                    && shell.has_any_cloud_connection()
                    && now_ms.saturating_sub(shell.auto_sync.last_focus_sync_ms)
                        >= AUTO_SYNC_FOCUS_COOLDOWN_MS
                {
                    shell.auto_sync.last_focus_sync_ms = now_ms;
                    shell.trigger_sync_with_source(SyncTriggerSource::AutoFocus, false, inner_cx);
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_connection_routing_respects_active_provider_and_independent_gtasks() {
        assert!(!has_cloud_connection_for(
            CloudSyncProvider::GoogleDrive,
            true,
            false,
            false
        ));
        assert!(has_cloud_connection_for(
            CloudSyncProvider::GoogleDrive,
            false,
            true,
            false
        ));
        assert!(has_cloud_connection_for(
            CloudSyncProvider::PCloud,
            true,
            false,
            false
        ));
        assert!(!has_cloud_connection_for(
            CloudSyncProvider::PCloud,
            false,
            true,
            false
        ));
        assert!(has_cloud_connection_for(
            CloudSyncProvider::PCloud,
            false,
            true,
            true
        ));
    }
}
