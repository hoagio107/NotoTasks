#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod bridge;
mod bridge_quick_add;
mod error;
mod quick_add;
mod slint_ui;
mod tray;

#[cfg(test)]
mod unit_tests;

use notoplus_platform::{SingleInstanceState, acquire_single_instance};
use notoplus_storage::resolve_default_workspace;

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let is_quick_add = std::env::args().any(|arg| arg == "--quick-add");
    if acquire_single_instance(is_quick_add) == SingleInstanceState::ExistingActivated {
        return Ok(());
    }

    let workspace = resolve_default_workspace()?;
    log::info!(
        "NotoPlus widget using workspace manifest: {}",
        workspace.manifest_path.display()
    );
    bridge::run_widget(&workspace, is_quick_add)
}
