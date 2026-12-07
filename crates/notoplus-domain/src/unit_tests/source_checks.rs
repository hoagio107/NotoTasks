use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| manifest.clone(), Path::to_path_buf)
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                continue;
            }
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn collect_active_rust_sources() -> Vec<(PathBuf, String)> {
    let root = workspace_root();
    let mut files = Vec::new();
    for subdir in ["crates", "apps"] {
        let base = root.join(subdir);
        let Ok(entries) = std::fs::read_dir(&base) else {
            continue;
        };
        for entry in entries.flatten() {
            let pkg_dir = entry.path();
            let src_dir = pkg_dir.join("src");
            if src_dir.is_dir() {
                collect_rs_files(&src_dir, &mut files);
            }
        }
    }
    files
        .into_iter()
        .map(|abs| {
            let rel = abs.strip_prefix(&root).unwrap_or(&abs);
            let rel_norm = rel.to_string_lossy().replace('\\', "/");
            (abs, rel_norm)
        })
        .collect()
}

#[test]
fn windows_api_is_isolated_to_platform_crate() {
    for (abs, rel) in collect_active_rust_sources() {
        if rel.starts_with("crates/notoplus-platform/") || rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        assert!(
            !content.contains("windows::") && !content.contains("windows_core::"),
            "Win32 crate import leaked outside crates/notoplus-platform/: {rel}"
        );
    }
}

#[test]
fn workspace_has_no_mod_rs_or_path_attributes() {
    for (abs, rel) in collect_active_rust_sources() {
        let name = abs.file_name().and_then(|n| n.to_str()).unwrap_or("");
        assert_ne!(name, "mod.rs", "Forbidden mod.rs found: {rel}");
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        assert!(
            !content.contains("#[path"),
            "Forbidden #[path] attribute found in {rel}"
        );
    }
}

#[test]
fn single_wide_helper_definition_in_workspace() {
    let mut defs = Vec::new();
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        if content.contains("fn wide(") {
            defs.push(rel);
        }
    }
    assert_eq!(
        defs,
        vec!["crates/notoplus-platform/src/win32.rs".to_string()],
        "Expected single `fn wide` definition in crates/notoplus-platform/src/win32.rs"
    );
}

#[test]
fn workspace_forbids_std_sync_locks_and_allow_attributes() {
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        for forbidden in [
            "std::sync::Mutex",
            "std::sync::RwLock",
            "std::sync::Condvar",
            "#[allow(",
            "#![allow(",
        ] {
            assert!(
                !content.contains(forbidden),
                "Forbidden `{forbidden}` found in {rel}; use parking_lot / #[expect(..., reason = \"...\")]"
            );
        }
    }
}

#[test]
fn workspace_never_logs_oauth_secrets() {
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        for (line_no, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            let is_log_call = trimmed.starts_with("log::")
                || trimmed.starts_with("tracing::")
                || trimmed.contains("log::info!")
                || trimmed.contains("log::debug!")
                || trimmed.contains("log::warn!")
                || trimmed.contains("log::error!");
            if is_log_call {
                assert!(
                    !trimmed.contains("refresh_token")
                        && !trimmed.contains("access_token")
                        && !trimmed.contains("client_secret"),
                    "Potential OAuth secret logged at {rel}:{}",
                    line_no + 1
                );
            }
        }
        if rel == "crates/notoplus-auth/src/session.rs"
            && let Some(start) = content.find("pub struct PublicGoogleAccount")
            && let Some(rel_end) = content[start..].find('}')
        {
            let public_account_block = &content[start..start + rel_end];
            assert!(
                !public_account_block.contains("access_token")
                    && !public_account_block.contains("refresh_token"),
                "PublicGoogleAccount metadata must never store OAuth tokens"
            );
        }
        if rel.starts_with("apps/desktop-rust/src/") {
            for forbidden in [
                "client_secret",
                "GOCSPX",
                "apps.googleusercontent.com",
                "save_client_config",
            ] {
                assert!(
                    !content.contains(forbidden),
                    "Desktop frontend {rel} must not contain OAuth credential input/secret symbol `{forbidden}`"
                );
            }
        }
    }
}
