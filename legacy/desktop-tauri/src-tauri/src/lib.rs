mod platform;
mod widget_bridge;

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};
use tauri_plugin_fs::FsExt;
use widget_bridge::{
    launch_native_widget, mark_desktop_tasks_write, write_active_workspace_manifest,
};

#[derive(Serialize, Deserialize, Default)]
struct VaultScopesConfig {
    vault_dirs: Vec<String>,
}

fn vault_config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("Failed to resolve app_local_data_dir: {e}"))?;
    std::fs::create_dir_all(&base)
        .map_err(|e| format!("Failed to create app_local_data_dir: {e}"))?;
    Ok(base.join("vault_scopes.json"))
}

fn read_vault_scopes(app: &AppHandle) -> VaultScopesConfig {
    let Ok(cfg_path) = vault_config_path(app) else {
        return VaultScopesConfig::default();
    };
    let Ok(raw) = std::fs::read_to_string(cfg_path) else {
        return VaultScopesConfig::default();
    };
    serde_json::from_str::<VaultScopesConfig>(&raw).unwrap_or_default()
}

fn save_vault_scopes(app: &AppHandle, cfg: &VaultScopesConfig) -> Result<(), String> {
    let cfg_path = vault_config_path(app)?;
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize vault scopes: {e}"))?;
    std::fs::write(cfg_path, json).map_err(|e| format!("Failed to write vault scopes: {e}"))
}

fn grant_directory_scopes(app: &AppHandle, dir: &Path) -> Result<(), String> {
    app.fs_scope()
        .allow_directory(dir, true)
        .map_err(|e| format!("Failed to grant fs_scope for {}: {e}", dir.display()))?;
    let _ = app.asset_protocol_scope().allow_directory(dir, true);
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<u64, String> {
    if !src.exists() {
        std::fs::create_dir_all(dst)
            .map_err(|e| format!("Failed to create target vault {}: {e}", dst.display()))?;
        return Ok(0);
    }
    std::fs::create_dir_all(dst)
        .map_err(|e| format!("Failed to create directory {}: {e}", dst.display()))?;

    let mut copied_files = 0_u64;
    let entries = std::fs::read_dir(src)
        .map_err(|e| format!("Failed to read source directory {}: {e}", src.display()))?;

    for entry_res in entries {
        let entry = entry_res.map_err(|e| e.to_string())?;
        let file_type = entry.file_type().map_err(|e| e.to_string())?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if file_type.is_dir() {
            if src_path == dst {
                continue;
            }
            copied_files += copy_dir_recursive(&src_path, &dst_path)?;
        } else if file_type.is_file() {
            std::fs::copy(&src_path, &dst_path).map_err(|e| {
                format!(
                    "Failed copying {} to {}: {e}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            copied_files += 1;
        }
    }
    Ok(copied_files)
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri command deserializes owned arguments"
)]
fn register_vault_directory(app: AppHandle, path: String) -> Result<String, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("Vault directory path cannot be empty".to_string());
    }
    let dir = PathBuf::from(trimmed);
    std::fs::create_dir_all(&dir).map_err(|e| {
        format!(
            "Cannot create or access vault directory {}: {e}",
            dir.display()
        )
    })?;

    grant_directory_scopes(&app, &dir)?;

    let normalized = dir.to_string_lossy().to_string();
    let mut cfg = read_vault_scopes(&app);
    if !cfg.vault_dirs.iter().any(|d| d == &normalized) {
        cfg.vault_dirs.push(normalized.clone());
        save_vault_scopes(&app, &cfg)?;
    }
    Ok(normalized)
}

#[tauri::command]
async fn migrate_vault_directory(
    app: AppHandle,
    source_dir: String,
    target_dir: String,
) -> Result<u64, String> {
    let src = PathBuf::from(source_dir.trim());
    let dst = PathBuf::from(target_dir.trim());
    if dst.as_os_str().is_empty() {
        return Err("Target vault directory cannot be empty".to_string());
    }
    if src == dst {
        register_vault_directory(app, target_dir)?;
        return Ok(0);
    }

    let dst_for_copy = dst.clone();
    let copied =
        tauri::async_runtime::spawn_blocking(move || copy_dir_recursive(&src, &dst_for_copy))
            .await
            .map_err(|e| format!("Vault migration task failed: {e}"))??;

    register_vault_directory(app, dst.to_string_lossy().to_string())?;
    Ok(copied)
}

#[derive(Clone, Serialize)]
struct OAuthCallbackPayload {
    query: String,
}

#[tauri::command]
fn prepare_google_oauth_loopback(app: AppHandle) -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind local OAuth loopback port: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read local port: {e}"))?
        .port();
    let _ = listener.set_nonblocking(true);

    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(180);
        while Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _addr)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf = [0_u8; 4096];
                    let bytes_read = stream.read(&mut buf).unwrap_or(0);
                    let request_str = String::from_utf8_lossy(&buf[..bytes_read]);
                    let first_line = request_str.lines().next().unwrap_or("");
                    let path_and_query = first_line.split_whitespace().nth(1).unwrap_or("/");
                    let query = path_and_query
                        .split_once('?')
                        .map(|(_, q)| q.to_string())
                        .unwrap_or_default();

                    let html = "<!doctype html><html><head><meta charset=\"utf-8\"><title>NotoPlus Sync</title>\
                        <style>body{font-family:system-ui,sans-serif;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#09090b;color:#fafafa}.box{padding:32px;border:1px solid #27272a;border-radius:16px;text-align:center}</style></head>\
                        <body><div class=\"box\"><h2>&#10003; Google Drive Connected</h2><p>You can close this browser tab and return to NotoPlus.</p></div></body></html>";
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        html.len(),
                        html
                    );
                    let _ = stream.write_all(response.as_bytes());
                    let _ = stream.flush();

                    if !query.is_empty() {
                        let _ = app.emit("google-oauth-callback", OAuthCallbackPayload { query });
                        break;
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
    });

    Ok(port)
}

#[cfg(target_os = "windows")]
use platform::ensure_windows_aumid_registered;

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri command deserializes owned arguments"
)]
fn send_os_notification(
    app: AppHandle,
    title: String,
    body: String,
    silent: bool,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use tauri_winrt_notification::{Sound, Toast};

        let identifier = app.config().identifier.clone();
        let product_name = app
            .config()
            .product_name
            .clone()
            .unwrap_or_else(|| "NotoTasks".to_string());
        ensure_windows_aumid_registered(&identifier, &product_name);

        let sound = if silent { None } else { Some(Sound::Default) };
        let primary = Toast::new(&identifier)
            .title(&title)
            .text1(&body)
            .sound(sound)
            .show();

        if primary.is_err() {
            Toast::new(Toast::POWERSHELL_APP_ID)
                .title(&title)
                .text1(&body)
                .sound(sound)
                .show()
                .map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    #[cfg(not(target_os = "windows"))]
    {
        use tauri_plugin_notification::NotificationExt;
        let _ = silent;
        app.notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}! You've been greeted from Rust!")
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri command extracts owned Window handle"
)]
fn set_widget_pin(window: tauri::Window, pinned: bool) {
    if pinned {
        let _ = window.set_always_on_bottom(false);
        let _ = window.set_always_on_top(true);
    } else {
        let _ = window.set_always_on_top(false);
        let _ = window.set_always_on_bottom(true);
    }
}

#[tauri::command]
async fn spawn_task_widget(app: AppHandle, widget_id: Option<String>) -> Result<(), String> {
    let id = widget_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let label = format!("task_widget_{id}");

    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.show();
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(());
    }

    let url = format!("widget.html?widget=true&id={id}");

    let window = WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title("Tasks")
        .inner_size(320.0, 520.0)
        .center()
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .visible(true)
        .focused(true)
        .skip_taskbar(true)
        .build()
        .map_err(|e| e.to_string())?;

    let w = window.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Resized(_) = event
            && let Ok(true) = w.is_minimized()
        {
            let _ = w.unminimize();
        }
    });

    Ok(())
}

#[tauri::command]
async fn spawn_widget_config(
    app: AppHandle,
    widget_id: String,
    x: Option<f64>,
    y: Option<f64>,
) -> Result<(), String> {
    let label = format!("widget_config_{widget_id}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.set_focus();
        return Ok(());
    }

    let url = format!("widget.html?widget_config=true&id={widget_id}");

    let mut builder = WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title("Widget Config")
        .inner_size(400.0, 600.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .shadow(false);

    if let (Some(px), Some(py)) = (x, y) {
        builder = builder.position(px, py);
    }

    builder.build().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn close_widget(app: AppHandle, widget_id: String) -> Result<(), String> {
    let label = format!("task_widget_{widget_id}");
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.close();
    }

    let config_label = format!("widget_config_{widget_id}");
    if let Some(window) = app.get_webview_window(&config_label) {
        let _ = window.close();
    }

    let add_label = format!("add_task_widget_{widget_id}");
    if let Some(window) = app.get_webview_window(&add_label) {
        let _ = window.close();
    }

    Ok(())
}

#[tauri::command]
async fn spawn_widget_popup(
    app: AppHandle,
    widget_id: String,
    parent_label: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    data: String,
) -> Result<(), String> {
    let unique_id = uuid::Uuid::new_v4().to_string();
    let label = format!("widget_popup_{widget_id}_{unique_id}");

    for (existing_label, window) in app.webview_windows() {
        if existing_label.starts_with(&format!("widget_popup_{widget_id}")) {
            let _ = window.close();
        }
    }

    let url = format!(
        "widget.html?widget_popup=true&widget_id={widget_id}&parent_label={}&data={}",
        urlencoding::encode(&parent_label),
        urlencoding::encode(&data)
    );

    WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title("")
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(true)
        .position(x, y)
        .inner_size(width, height)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn spawn_add_task_widget(
    app: AppHandle,
    widget_id: String,
    x: f64,
    y: f64,
) -> Result<(), String> {
    let label = format!("add_task_widget_{widget_id}");

    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.show();
        let _ = window.set_focus();
        return Ok(());
    }

    let url = format!("widget.html?add_task_widget=true&id={widget_id}");

    WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App(url.into()))
        .title("Add Task")
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(true)
        .focused(true)
        .position(x, y)
        .inner_size(400.0, 60.0)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_opener::init())
        .manage(widget_bridge::TasksWatchState::default())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let scopes = read_vault_scopes(&handle);
            for dir_str in scopes.vault_dirs {
                let p = PathBuf::from(&dir_str);
                if p.exists() {
                    let _ = grant_directory_scopes(&handle, &p);
                }
            }

            #[cfg(target_os = "windows")]
            {
                let identifier = app.config().identifier.clone();
                let product_name = app
                    .config()
                    .product_name
                    .clone()
                    .unwrap_or_else(|| "NotoTasks".to_string());
                ensure_windows_aumid_registered(&identifier, &product_name);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            send_os_notification,
            register_vault_directory,
            migrate_vault_directory,
            prepare_google_oauth_loopback,
            write_active_workspace_manifest,
            mark_desktop_tasks_write,
            launch_native_widget,
            spawn_task_widget,
            set_widget_pin,
            spawn_widget_config,
            spawn_widget_popup,
            spawn_add_task_widget,
            close_widget
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|_err| {
            std::process::exit(1);
        });
}
