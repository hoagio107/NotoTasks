#![cfg_attr(
    all(not(debug_assertions), not(test), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod assets;
mod editor;
mod runtime;
mod shell;
mod theme;
mod views;

#[cfg(test)]
mod unit_tests;

use assets::NotoAssets;
use gpui::{AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};
use notoplus_auth::{AuthSessionManager, PublicGoogleAccount};
use notoplus_domain::models::LocaleMode;
use notoplus_platform::{CredentialStore, OsCredentialStore, PlatformResult, system_prefers_dark};
use parking_lot::Mutex;
use shell::sidebar::{NavSection, TaskSubTab};
use shell::tasks_state::CommandPaletteState;
use shell::{DemoSyncMode, NotoShell, SandboxMode, ShellLaunchOptions, init_component_system};
use std::collections::HashMap;
use std::sync::Arc;
use theme::apply_notoplus_theme;

#[derive(Default)]
struct SandboxMemoryCredStore {
    map: Mutex<HashMap<String, String>>,
}

impl CredentialStore for SandboxMemoryCredStore {
    fn save_secret(&self, service: &str, account: &str, secret: &str) -> PlatformResult<()> {
        self.map
            .lock()
            .insert(format!("{service}:{account}"), secret.to_string());
        Ok(())
    }

    fn load_secret(&self, service: &str, account: &str) -> PlatformResult<Option<String>> {
        Ok(self
            .map
            .lock()
            .get(&format!("{service}:{account}"))
            .cloned())
    }

    fn delete_secret(&self, service: &str, account: &str) -> PlatformResult<()> {
        self.map.lock().remove(&format!("{service}:{account}"));
        Ok(())
    }
}

fn parse_initial_section(args: &[String]) -> NavSection {
    if args.iter().any(|a| a == "--tasks") {
        NavSection::Tasks
    } else if args.iter().any(|a| a == "--diary" || a == "--diary-locked") {
        NavSection::Diary
    } else if args.iter().any(|a| a == "--templates") {
        NavSection::Templates
    } else if args.iter().any(|a| a == "--trash") {
        NavSection::Trash
    } else if args.iter().any(|a| a == "--guide") {
        NavSection::UserGuide
    } else if args.iter().any(|a| a == "--auth") {
        NavSection::GoogleAuth
    } else {
        NavSection::AllDocs
    }
}

fn parse_initial_tab(args: &[String]) -> TaskSubTab {
    if args.iter().any(|a| a == "--tasks-tab=board") {
        TaskSubTab::Board
    } else if args.iter().any(|a| a == "--tasks-tab=overdue") {
        TaskSubTab::Overdue
    } else if args.iter().any(|a| a == "--tasks-tab=unplanned") {
        TaskSubTab::Unplanned
    } else if args.iter().any(|a| a == "--tasks-tab=recurring") {
        TaskSubTab::Recurring
    } else if args.iter().any(|a| a == "--tasks-tab=tags") {
        TaskSubTab::Tags
    } else if args.iter().any(|a| a == "--tasks-tab=statistics") {
        TaskSubTab::Statistics
    } else {
        TaskSubTab::Timeline
    }
}

fn init_logging(args: &[String], sandbox_demo: bool) {
    let custom_log = args
        .iter()
        .find_map(|a| a.strip_prefix("--log-file="))
        .map(std::path::PathBuf::from);
    let has_screenshot = args
        .iter()
        .any(|a| a == "--screenshot-out" || a.starts_with("--screenshot-out="));
    let log_path = if let Some(path) = custom_log {
        Some(path)
    } else if sandbox_demo || has_screenshot {
        Some(
            std::env::temp_dir()
                .join("NotoPlusSandbox")
                .join("desktop.log"),
        )
    } else {
        None
    };

    let mut builder =
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"));
    if let Some(path) = log_path {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            builder.target(env_logger::Target::Pipe(Box::new(file)));
        }
    }
    let _ = builder.try_init();
}

fn parse_cli_flags() -> (ShellLaunchOptions, bool, Vec<String>) {
    let args: Vec<String> = std::env::args().collect();
    let is_dark = if args.iter().any(|a| a == "--light") {
        false
    } else if args.iter().any(|a| a == "--dark") {
        true
    } else {
        system_prefers_dark()
    };
    let locale = if args.iter().any(|a| a == "--en") {
        LocaleMode::En
    } else {
        LocaleMode::Vi
    };
    let initial_section = parse_initial_section(&args);
    let initial_tab = parse_initial_tab(&args);
    let initial_palette = if args.iter().any(|a| a == "--cmd-palette") {
        CommandPaletteState::Open
    } else {
        CommandPaletteState::Closed
    };
    let select_first_task = args.iter().any(|a| a == "--select-first-task");
    let initial_slash_menu = args.iter().any(|a| a == "--slash-menu");
    let initial_diary_locked = args.iter().any(|a| a == "--diary-locked");
    let initial_move_menu = args.iter().any(|a| a == "--move-menu");
    let initial_confirm_delete = args.iter().any(|a| a == "--confirm-delete");
    let initial_note_tag = args
        .iter()
        .find_map(|a| a.strip_prefix("--tag-filter="))
        .map(str::to_string);
    let sandbox_demo = args
        .iter()
        .any(|a| a == "--sandbox-demo-session" || a == "--sandbox-demo");
    let sandbox_mode = if sandbox_demo {
        SandboxMode::IsolatedDemo
    } else {
        SandboxMode::Production
    };
    let demo_sync_mode = if args.iter().any(|a| a == "--sandbox-demo-sync") {
        DemoSyncMode::PreviewDirtyAndReport
    } else {
        DemoSyncMode::Normal
    };
    (
        ShellLaunchOptions {
            is_dark,
            locale,
            initial_section,
            initial_tab,
            initial_palette,
            select_first_task,
            initial_slash_menu,
            initial_diary_locked,
            initial_move_menu,
            initial_confirm_delete,
            initial_note_tag,
            demo_sync_mode,
            sandbox_mode,
        },
        sandbox_demo,
        args,
    )
}

fn build_auth_manager(
    sandbox_demo: bool,
    demo_sync_mode: DemoSyncMode,
) -> (Arc<AuthSessionManager>, Option<PublicGoogleAccount>) {
    let cred_store: Arc<dyn CredentialStore> = if sandbox_demo {
        Arc::new(SandboxMemoryCredStore::default())
    } else {
        Arc::new(OsCredentialStore)
    };
    let manager = if sandbox_demo {
        let sandbox_root = std::env::temp_dir().join("NotoPlusSandbox");
        AuthSessionManager::with_paths(sandbox_root.join("AppData"), None, cred_store)
    } else {
        AuthSessionManager::from_default_env(cred_store).unwrap_or_else(|_| {
            AuthSessionManager::with_paths(
                std::env::temp_dir().join("NotoPlusFallback"),
                None,
                Arc::new(SandboxMemoryCredStore::default()),
            )
        })
    };
    let demo_account = if sandbox_demo {
        let vault = std::env::temp_dir().join("NotoPlusSandbox").join("Vault");
        Some(PublicGoogleAccount {
            google_sub: "sandbox-sub-001".to_string(),
            email: "sandbox.user@gmail.com".to_string(),
            name: "NotoPlus Reviewer".to_string(),
            picture_url: None,
            avatar_cache_path: None,
            vault_dir: vault.to_string_lossy().to_string(),
            last_synced_at: if demo_sync_mode == DemoSyncMode::PreviewDirtyAndReport {
                Some(1_764_000_050_000)
            } else {
                None
            },
        })
    } else {
        None
    };
    (Arc::new(manager), demo_account)
}

fn main() {
    let (opts, sandbox_demo, args) = parse_cli_flags();
    init_logging(&args, sandbox_demo);
    let (auth_manager, demo_account) = build_auth_manager(sandbox_demo, opts.demo_sync_mode);
    let app = gpui_platform::application().with_assets(NotoAssets);

    app.run(move |cx| {
        init_component_system(cx);
        apply_notoplus_theme(opts.is_dark, None, cx);

        let bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(900.), px(600.))),
            ..TitleBar::window_options()
        };

        if let Err(err) = cx.open_window(options, move |window, app_cx| {
            let view = app_cx.new(|shell_cx| {
                NotoShell::new(
                    window,
                    shell_cx,
                    opts,
                    Arc::clone(&auth_manager),
                    demo_account,
                )
            });
            app_cx.new(|root_cx| Root::new(view, window, root_cx))
        }) {
            log::error!("Failed opening NotoPlus Desktop window: {err}");
        }
    });
}
