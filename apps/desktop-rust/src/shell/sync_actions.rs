use crate::runtime::shared_tokio_runtime;
use crate::shell::{
    NotoShell, SyncRunState, compute_project_links, compute_project_names, read_vault_blocking,
};
use gpui::Context;
use notoplus_auth::{GoogleOAuthEndpoints, PublicGoogleAccount};
use notoplus_domain::filters::active_projects;
use notoplus_domain::i18n::desktop_strings_for;
use notoplus_domain::models::{LocaleMode, TasksFileSnapshot, ThemeMode, VaultSummary};
use notoplus_sync::{
    AccessTokenSource, AuthTokenSourceAdapter, GoogleTaskTargetType, GoogleTasksApi as _,
    GoogleTasksEndpoints, GoogleTasksHttpClient, GoogleTasksSyncConfig, ManualSyncEndpoints,
    ManualSyncParams, SyncError, SyncReport, load_google_tasks_sync_config,
    merge_discovered_google_lists, run_manual_sync_async, save_google_tasks_sync_config,
};
use std::path::PathBuf;
use std::sync::Arc;

struct CompletedManualSync {
    report: SyncReport,
    account: Option<PublicGoogleAccount>,
    snapshot: TasksFileSnapshot,
    vault_summary: VaultSummary,
    gtasks_config: GoogleTasksSyncConfig,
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
                shell.status_note = Some(err.to_string());
                inner_cx.notify();
            });
        }
    })
    .detach();
}

impl NotoShell {
    pub(crate) fn trigger_manual_sync(&mut self, cx: &mut Context<Self>) {
        self.trigger_manual_sync_with_mode(false, cx);
    }

    pub(crate) fn trigger_force_full_google_tasks_sync(&mut self, cx: &mut Context<Self>) {
        self.trigger_manual_sync_with_mode(true, cx);
    }

    fn trigger_manual_sync_with_mode(
        &mut self,
        force_full_google_tasks: bool,
        cx: &mut Context<Self>,
    ) {
        if self.sync_state == SyncRunState::Syncing || self.active_account.is_none() {
            return;
        }
        let strings = desktop_strings_for(self.locale);
        let Some(cfg) = self.client_config.clone() else {
            self.active_section = crate::shell::sidebar::NavSection::GoogleAuth;
            self.status_note = Some(strings.auth_missing_client_id.to_string());
            cx.notify();
            return;
        };

        self.sync_state = SyncRunState::Syncing;
        self.status_note = None;
        cx.notify();

        let vault_dir = self.active_vault_path();
        let manager = Arc::clone(&self.auth_manager);
        let dirty_tracker = self.dirty_tracker.clone();
        let single_flight = self.single_flight.clone();
        let tasks_watcher = self.tasks_ui.tasks_watcher.clone();
        let widget_root_override = (self.sandbox_mode == crate::shell::SandboxMode::IsolatedDemo)
            .then(|| self.auth_manager.data_dir().to_path_buf());
        let locale = self.locale;
        let theme = if self.is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };

        cx.spawn(async move |this, async_cx| {
            let outcome: Result<CompletedManualSync, SyncError> = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(SyncError::Offline)?;
                    if let Some(w) = tasks_watcher.as_ref() {
                        w.mark_self_write();
                    }
                    let endpoints = ManualSyncEndpoints::default();
                    let sync_res = rt.block_on(run_manual_sync_async(ManualSyncParams {
                        vault_dir: &vault_dir,
                        auth_manager: Arc::clone(&manager),
                        client_cfg: &cfg,
                        endpoints: &endpoints,
                        dirty_tracker: &dirty_tracker,
                        single_flight: &single_flight,
                        widget_root_override: widget_root_override.as_deref(),
                        theme,
                        locale,
                        now_ms: None,
                        force_full_google_tasks_sync: force_full_google_tasks,
                    }));
                    if let Some(w) = tasks_watcher.as_ref() {
                        w.mark_self_write();
                    }
                    let report = sync_res?;
                    let (snapshot, vault_summary) = read_vault_blocking(&vault_dir);
                    let gtasks_config =
                        load_google_tasks_sync_config(&vault_dir).unwrap_or_default();
                    let account = manager.active_account().ok().flatten();
                    Ok(CompletedManualSync {
                        report,
                        account,
                        snapshot,
                        vault_summary,
                        gtasks_config,
                    })
                })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.sync_state = SyncRunState::Idle;
                match outcome {
                    Ok(done) => {
                        if let Some(acc) = done.account {
                            shell.active_account = Some(acc);
                        }
                        shell.snapshot = done.snapshot;
                        shell.vault_summary = done.vault_summary;
                        shell.project_names = compute_project_names(&shell.snapshot);
                        shell.project_links = compute_project_links(&shell.snapshot);
                        shell.google_tasks_config = done.gtasks_config;
                        shell.last_sync_report = Some(done.report);
                        shell.refresh_view_cache();
                        shell.refresh_vault_content_async(inner_cx);
                    }
                    Err(err) => {
                        shell.status_note = Some(format_sync_error(&err, shell.locale));
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn fetch_google_task_lists(&mut self, cx: &mut Context<Self>) {
        if self.sync_state == SyncRunState::Syncing || self.active_account.is_none() {
            return;
        }
        let strings = desktop_strings_for(self.locale);
        let Some(cfg) = self.client_config.clone() else {
            self.status_note = Some(strings.auth_missing_client_id.to_string());
            cx.notify();
            return;
        };

        self.sync_state = SyncRunState::Syncing;
        self.status_note = None;
        cx.notify();

        let vault_dir = self.active_vault_path();
        let manager = Arc::clone(&self.auth_manager);
        let mut existing_cfg = self.google_tasks_config.clone();
        let projects = active_projects(&self.snapshot);

        cx.spawn(async move |this, async_cx| {
            let outcome: Result<GoogleTasksSyncConfig, SyncError> = async_cx
                .background_executor()
                .spawn(async move {
                    let rt = shared_tokio_runtime().map_err(SyncError::Offline)?;
                    let token_source: Arc<dyn AccessTokenSource> = Arc::new(
                        AuthTokenSourceAdapter::new(manager, cfg, GoogleOAuthEndpoints::default())?,
                    );
                    let client =
                        GoogleTasksHttpClient::new(GoogleTasksEndpoints::default(), token_source)?;
                    let lists = rt.block_on(client.list_task_lists())?;
                    existing_cfg.mappings =
                        merge_discovered_google_lists(&existing_cfg.mappings, &lists, &projects);
                    save_google_tasks_sync_config(&vault_dir, &existing_cfg)?;
                    Ok(existing_cfg)
                })
                .await;

            let _ = this.update(async_cx, |shell, inner_cx| {
                shell.sync_state = SyncRunState::Idle;
                match outcome {
                    Ok(merged) => {
                        let changed = merged.mappings != shell.google_tasks_config.mappings;
                        shell.google_tasks_config = merged;
                        if changed {
                            let _ = shell.dirty_tracker.mark_dirty();
                        }
                    }
                    Err(err) => {
                        shell.status_note = Some(format_sync_error(&err, shell.locale));
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn toggle_google_tasks_enabled(&mut self, cx: &mut Context<Self>) {
        if self.sync_state == SyncRunState::Syncing {
            return;
        }
        self.google_tasks_config.is_enabled = !self.google_tasks_config.is_enabled;
        let _ = self.dirty_tracker.mark_dirty();
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn toggle_task_list_mapping_enabled(
        &mut self,
        list_id: &str,
        cx: &mut Context<Self>,
    ) {
        if self.sync_state == SyncRunState::Syncing {
            return;
        }
        if let Some(m) = self
            .google_tasks_config
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        {
            m.is_enabled = !m.is_enabled;
            let _ = self.dirty_tracker.mark_dirty();
            save_gtasks_config_async(
                self.active_vault_path(),
                self.google_tasks_config.clone(),
                cx,
            );
            cx.notify();
        }
    }

    pub(crate) fn cycle_task_list_target(&mut self, list_id: &str, cx: &mut Context<Self>) {
        if self.sync_state == SyncRunState::Syncing {
            return;
        }
        let projects = active_projects(&self.snapshot);
        let Some(m) = self
            .google_tasks_config
            .mappings
            .iter_mut()
            .find(|m| m.google_task_list_id == list_id)
        else {
            return;
        };

        match m.target_type {
            GoogleTaskTargetType::Inbox => {
                if let Some(first) = projects.first() {
                    m.target_type = GoogleTaskTargetType::Project;
                    m.project_id = Some(first.id.clone());
                }
            }
            GoogleTaskTargetType::Project => {
                let cur_idx = m
                    .project_id
                    .as_deref()
                    .and_then(|pid| projects.iter().position(|p| p.id == pid));
                let next_proj = cur_idx.and_then(|idx| projects.get(idx + 1));
                if let Some(proj) = next_proj {
                    m.project_id = Some(proj.id.clone());
                } else {
                    m.target_type = GoogleTaskTargetType::Inbox;
                    m.project_id = None;
                }
            }
        }

        let _ = self.dirty_tracker.mark_dirty();
        save_gtasks_config_async(
            self.active_vault_path(),
            self.google_tasks_config.clone(),
            cx,
        );
        cx.notify();
    }
}
