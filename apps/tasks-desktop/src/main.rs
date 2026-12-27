#![cfg_attr(
    all(not(debug_assertions), not(test), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod runtime;
mod shell;
mod theme;
mod views;

use gpui::{AppContext, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};
use notoplus_auth::AuthSessionManager;
use notoplus_domain::models::LocaleMode;
use notoplus_platform::{
    CredentialStore, OsCredentialStore, SingleInstanceState, TASKS_WINDOW_TITLE,
    acquire_tasks_single_instance, find_tasks_window_handle, resolve_desktop_app_data_root,
    resolve_tasks_app_data_root, system_prefers_dark,
};
use notoplus_storage::{
    default_local_data_root, ensure_vault_structure, load_desktop_prefs, resolve_default_workspace,
};
use notoplus_ui::{NotoAssets, restored_window_bounds};
use shell::{NotoShell, init_component_system};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use theme::{ArkeSurface, apply_arke_theme, set_ui_zoom, window_background_for};

fn find_legacy_tasks_source() -> Option<(PathBuf, PathBuf)> {
    let mut candidates: Vec<(PathBuf, PathBuf)> = Vec::new();
    if let Ok(resolved) = resolve_default_workspace()
        && let Some(vault_root) = resolved.tasks_path.parent().and_then(Path::parent)
    {
        candidates.push((vault_root.to_path_buf(), resolved.tasks_path));
    }
    if let Ok(desktop_root) = resolve_desktop_app_data_root() {
        let vault = desktop_root.join("vault");
        candidates.push((vault.clone(), vault.join("task").join("tasks.json")));
    }
    if let Ok(legacy_root) = default_local_data_root() {
        for sub in ["vault", "MyNotes"] {
            let vault = legacy_root.join(sub);
            candidates.push((vault.clone(), vault.join("task").join("tasks.json")));
        }
    }
    candidates.into_iter().find(|(_, tasks)| tasks.is_file())
}

fn migrate_legacy_tasks_if_first_launch(tasks_vault: &Path) {
    let dest_tasks = tasks_vault.join("task").join("tasks.json");
    if dest_tasks.is_file() {
        return;
    }
    let Some((legacy_vault, src_tasks)) = find_legacy_tasks_source() else {
        return;
    };
    if src_tasks == dest_tasks {
        return;
    }
    let _ = ensure_vault_structure(tasks_vault);
    if let Err(err) = std::fs::copy(&src_tasks, &dest_tasks) {
        log::warn!("First-launch tasks migration skipped: {err}");
        return;
    }
    let legacy_gtasks_cfg = legacy_vault
        .join(".localnote")
        .join("google_tasks_sync.json");
    let dst_gtasks_cfg = tasks_vault
        .join(".localnote")
        .join("google_tasks_sync.json");
    if legacy_gtasks_cfg.is_file() && !dst_gtasks_cfg.is_file() {
        let _ = std::fs::copy(&legacy_gtasks_cfg, &dst_gtasks_cfg);
    }
}

fn load_persisted_vault_dir(app_root: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(app_root.join("vault_dir.txt")).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

fn main() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    let app_root =
        resolve_tasks_app_data_root().unwrap_or_else(|_| std::env::temp_dir().join("NotoTasks"));
    let _ = std::fs::create_dir_all(&app_root);
    let crash_log_path = app_root.join("crash.log");
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let msg = format!("PANIC: {info}\n{bt}\n");
        let _ = std::fs::write(&crash_log_path, &msg);
        log::error!("{msg}");
    }));

    if acquire_tasks_single_instance() == SingleInstanceState::ExistingActivated {
        return;
    }

    let args: Vec<String> = std::env::args().collect();
    let prefs_path = app_root.join("tasks_desktop_prefs.json");
    let vault_dir = args
        .iter()
        .find_map(|a| a.strip_prefix("--vault="))
        .map(PathBuf::from)
        .or_else(|| load_persisted_vault_dir(&app_root))
        .unwrap_or_else(|| app_root.join("vault"));
    migrate_legacy_tasks_if_first_launch(&vault_dir);

    let prefs = load_desktop_prefs(&prefs_path).unwrap_or_default();
    set_ui_zoom(prefs.normalized_ui_zoom());
    let init_surface =
        ArkeSurface::resolve(prefs.theme_mode, prefs.dark_shade, system_prefers_dark());
    let init_accent = prefs.accent_color;
    let is_dark = init_surface.is_dark();
    let locale: LocaleMode = prefs.locale;
    let init_material = prefs.window_material;

    let cred_store: Arc<dyn CredentialStore> = Arc::new(OsCredentialStore);
    let auth_manager = Arc::new(AuthSessionManager::with_paths(app_root, None, cred_store));

    let bounds_prefs = prefs.clone();
    let app = gpui_platform::application().with_assets(NotoAssets);
    app.run(move |cx| {
        init_component_system(cx);
        apply_arke_theme(init_surface, init_accent, init_material, None, cx);

        let window_bounds = restored_window_bounds(&bounds_prefs, 1180.0, 760.0, 860.0, 560.0, cx);
        let mut options = WindowOptions {
            window_bounds: Some(window_bounds),
            window_min_size: Some(size(px(860.), px(560.))),
            window_background: window_background_for(init_material),
            ..TitleBar::window_options()
        };
        if let Some(tb) = options.titlebar.as_mut() {
            tb.title = Some(TASKS_WINDOW_TITLE.into());
        }

        if let Err(err) = cx.open_window(options, move |window, app_cx| {
            let _ = find_tasks_window_handle();
            apply_arke_theme(
                init_surface,
                init_accent,
                init_material,
                Some(window),
                app_cx,
            );
            let view = app_cx.new(|shell_cx| {
                NotoShell::new(
                    window,
                    shell_cx,
                    prefs,
                    prefs_path,
                    &vault_dir,
                    Arc::clone(&auth_manager),
                    is_dark,
                    locale,
                )
            });
            app_cx.new(|root_cx| Root::new(view, window, root_cx))
        }) {
            log::error!("Failed opening NotoTasks window: {err}");
        }
    });
}
