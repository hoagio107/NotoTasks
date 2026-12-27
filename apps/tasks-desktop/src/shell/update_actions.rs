use crate::shell::NotoShell;
use chrono::Local;
use gpui::{Context, Window};
use notoplus_domain::models::LocaleMode;
use notoplus_platform::open_external_url;
use notoplus_sync::{
    AUTO_UPDATE_CHECK_COOLDOWN_MS, DEFAULT_UPDATE_REPO, ReleaseInfo, UpdateCheckOutcome,
    check_latest_github_release_blocking, download_and_stage_update_blocking, is_nsis_installed,
    launch_staged_update, validate_github_repo,
};

pub(crate) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum UpdateUiState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Box<ReleaseInfo>),
    Downloading,
    Restarting,
    Error(String),
}

impl NotoShell {
    pub(crate) fn commit_update_repo_input(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let raw = self.update_repo_input.read(cx).value().to_string();
        let trimmed = raw.trim();
        let candidate = if trimmed.is_empty() {
            DEFAULT_UPDATE_REPO
        } else {
            trimmed
        };
        match validate_github_repo(candidate) {
            Ok(clean) => {
                if self.prefs.update_repo != clean {
                    self.prefs.update_repo.clone_from(&clean);
                    self.persist_prefs_async(cx);
                }
                Some(clean)
            }
            Err(err) => {
                self.update_state = UpdateUiState::Error(err.to_string());
                cx.notify();
                None
            }
        }
    }

    pub(crate) fn maybe_auto_check_updates_on_startup(&self, cx: &mut Context<Self>) {
        if !self.prefs.auto_check_updates {
            return;
        }
        let now_ms = Local::now().timestamp_millis();
        if let Some(last) = self.prefs.last_update_check_ms
            && now_ms.saturating_sub(last) < AUTO_UPDATE_CHECK_COOLDOWN_MS
        {
            return;
        }
        cx.spawn(async move |weak, async_cx| {
            async_cx
                .background_executor()
                .timer(std::time::Duration::from_secs(4))
                .await;
            let _ = weak.update(async_cx, |shell, inner_cx| {
                if shell.prefs.auto_check_updates
                    && matches!(shell.update_state, UpdateUiState::Idle)
                {
                    shell.check_for_updates(false, inner_cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update_state,
            UpdateUiState::Checking | UpdateUiState::Downloading | UpdateUiState::Restarting
        ) {
            return;
        }
        let repo = if manual {
            let Some(clean) = self.commit_update_repo_input(cx) else {
                return;
            };
            clean
        } else {
            match validate_github_repo(&self.prefs.update_repo) {
                Ok(clean) => clean,
                Err(_) => DEFAULT_UPDATE_REPO.to_string(),
            }
        };

        let prefer_setup = std::env::current_exe().is_ok_and(|exe| is_nsis_installed(&exe));
        self.update_state = UpdateUiState::Checking;
        cx.notify();

        cx.spawn(async move |weak, async_cx| {
            let res = async_cx
                .background_executor()
                .spawn(async move {
                    check_latest_github_release_blocking(&repo, APP_VERSION, prefer_setup)
                })
                .await;
            let now_ms = Local::now().timestamp_millis();
            let _ = weak.update(async_cx, |shell, inner_cx| {
                shell.prefs.last_update_check_ms = Some(now_ms);
                shell.persist_prefs_async(inner_cx);
                match res {
                    Ok(UpdateCheckOutcome::UpToDate { .. }) => {
                        shell.update_state = UpdateUiState::UpToDate;
                    }
                    Ok(UpdateCheckOutcome::Available(rel)) => {
                        let ver = rel.version.to_string();
                        shell.update_state = UpdateUiState::Available(rel);
                        let msg = match shell.locale {
                            LocaleMode::Vi => format!(
                                "Đã có NotoTasks v{ver} trên GitHub — mở Cài đặt → Chung để cập nhật."
                            ),
                            LocaleMode::En => format!(
                                "NotoTasks v{ver} is available on GitHub — open Settings → General to update."
                            ),
                        };
                        shell.set_status_info(msg);
                    }
                    Err(err) => {
                        if manual {
                            shell.update_state = UpdateUiState::Error(err.to_string());
                        } else {
                            log::debug!("Background GitHub update check skipped: {err}");
                            shell.update_state = UpdateUiState::Idle;
                        }
                    }
                }
                inner_cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn download_and_install_update(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let release = match &self.update_state {
            UpdateUiState::Available(rel) => (**rel).clone(),
            _ => return,
        };
        self.update_state = UpdateUiState::Downloading;
        cx.notify();

        let entity = cx.entity().downgrade();
        window
            .spawn(cx, async move |async_cx| {
                let staged_res = async_cx
                    .background_executor()
                    .spawn(async move { download_and_stage_update_blocking(&release, APP_VERSION) })
                    .await;
                let _ = entity.update_in(async_cx, |shell, win, inner_cx| match staged_res {
                    Ok(staged) => {
                        let Ok(current_exe) = std::env::current_exe() else {
                            shell.update_state = UpdateUiState::Error(
                                "Cannot resolve current executable path".to_string(),
                            );
                            inner_cx.notify();
                            return;
                        };
                        shell.flush_detail_auto_save_blocking(inner_cx);
                        shell.capture_window_bounds(win);
                        shell.persist_prefs_blocking();
                        if let Err(err) =
                            launch_staged_update(&staged, &current_exe, std::process::id())
                        {
                            shell.update_state = UpdateUiState::Error(err.to_string());
                            inner_cx.notify();
                            return;
                        }
                        shell.update_state = UpdateUiState::Restarting;
                        shell.tray_force_quit = true;
                        inner_cx.notify();
                        win.remove_window();
                        inner_cx.quit();
                    }
                    Err(err) => {
                        shell.update_state = UpdateUiState::Error(err.to_string());
                        inner_cx.notify();
                    }
                });
            })
            .detach();
    }

    pub(crate) fn open_update_release_page(&mut self, cx: &mut Context<Self>) {
        let url = if let UpdateUiState::Available(rel) = &self.update_state {
            rel.html_url.clone()
        } else {
            let repo = validate_github_repo(&self.prefs.update_repo)
                .unwrap_or_else(|_| DEFAULT_UPDATE_REPO.to_string());
            format!("https://github.com/{repo}/releases")
        };
        if let Err(err) = open_external_url(&url) {
            self.set_status_error(err.to_string());
            cx.notify();
        }
    }
}
