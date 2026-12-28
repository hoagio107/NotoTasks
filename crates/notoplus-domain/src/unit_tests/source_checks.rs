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
        if rel.starts_with("crates/notoplus-platform/")
            || rel.starts_with("crates/notoplus-d2d/src/backend/")
            || rel.contains("/unit_tests/")
        {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        assert!(
            !content.contains("windows::") && !content.contains("windows_core::"),
            "Win32 crate import leaked outside crates/notoplus-platform/ or crates/notoplus-d2d/src/backend/: {rel}"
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
                        && !trimmed.contains("pcloud_token")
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
        if rel.starts_with("apps/tasks-desktop-d2d/src/") {
            for forbidden in [
                "GOCSPX",
                "apps.googleusercontent.com",
                "save_client_config",
                "client_secret",
            ] {
                assert!(
                    !content.contains(forbidden),
                    "Desktop frontend {rel} must not contain hardcoded OAuth secret or bypass AuthSessionManager::configure_oauth_client (`{forbidden}`)"
                );
            }
        }
        assert!(
            !content.to_lowercase().contains("pcloud_client_secret")
                && !content.to_lowercase().contains("pcloud_secret"),
            "pCloud Token Flow must never accept or store any pCloud client_secret ({rel})"
        );
    }
}

fn collect_kt_files(dir: &Path, include_tests: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(name, "build" | ".gradle" | "uniffi")
                || (!include_tests && matches!(name, "test" | "androidTest"))
            {
                continue;
            }
            collect_kt_files(&path, include_tests, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("kt") {
            out.push(path);
        }
    }
}

fn collect_android_main_kt_sources() -> Vec<(PathBuf, String)> {
    let root = workspace_root();
    let android_dir = root.join("apps/mobile-android");
    if !android_dir.is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    collect_kt_files(&android_dir, false, &mut files);
    files
        .into_iter()
        .map(|abs| {
            let rel_norm = abs
                .strip_prefix(&root)
                .unwrap_or(&abs)
                .to_string_lossy()
                .replace('\\', "/");
            (abs, rel_norm)
        })
        .collect()
}

#[test]
fn android_kotlin_sources_never_contain_oauth_secrets() {
    let root = workspace_root();
    let android_dir = root.join("apps/mobile-android");
    if !android_dir.is_dir() {
        return;
    }
    let mut files = Vec::new();
    collect_kt_files(&android_dir, true, &mut files);
    for abs in files {
        let rel = abs
            .strip_prefix(&root)
            .unwrap_or(&abs)
            .to_string_lossy()
            .replace('\\', "/");
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        let lower = content.to_lowercase();
        for forbidden in ["gocspx", "pcloud_client_secret", "pcloud_secret"] {
            assert!(
                !lower.contains(forbidden),
                "Android Kotlin source {rel} must never contain `{forbidden}`"
            );
        }
        for (line_no, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.contains("Log.d(")
                || trimmed.contains("Log.i(")
                || trimmed.contains("Log.w(")
                || trimmed.contains("Log.e(")
                || trimmed.contains("Log.v(")
            {
                let low = trimmed.to_lowercase();
                for secret_word in [
                    "accesstoken",
                    "refreshtoken",
                    "pcloudtoken",
                    "clientsecret",
                    "pastedurl",
                    "rawurl",
                ] {
                    assert!(
                        !low.contains(secret_word),
                        "Potential OAuth secret logged at {rel}:{}",
                        line_no + 1
                    );
                }
            }
        }
    }
}

#[test]
fn android_kotlin_enforces_file_size_budget() {
    for (abs, rel) in collect_android_main_kt_sources() {
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        let code_lines = content
            .lines()
            .filter(|line| {
                let t = line.trim();
                !t.is_empty() && !t.starts_with("//") && !t.starts_with('*') && !t.starts_with("/*")
            })
            .count();
        assert!(
            code_lines <= 300,
            "Android Kotlin source {rel} has {code_lines} code lines (max 300)"
        );
    }
}

#[test]
fn android_kotlin_forbids_unsafe_patterns() {
    for (abs, rel) in collect_android_main_kt_sources() {
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        for (line_no, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") || trimmed.starts_with('*') || trimmed.starts_with("/*") {
                continue;
            }
            for forbidden in ["!!", "GlobalScope", "println(", "System.out", "runBlocking"] {
                assert!(
                    !trimmed.contains(forbidden),
                    "Forbidden Kotlin pattern `{forbidden}` at {rel}:{}",
                    line_no + 1
                );
            }
        }
    }
}

#[test]
fn android_kotlin_enforces_layer_and_theme_isolation() {
    for (abs, rel) in collect_android_main_kt_sources() {
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        if rel.starts_with("apps/mobile-android/core-ui/") {
            for forbidden in [
                "import uniffi.",
                "import com.notoplus.core.auth.",
                "import com.notoplus.feature.",
                "NotoCoreRuntime",
            ] {
                assert!(
                    !content.contains(forbidden),
                    ":core-ui must remain pure UI without `{forbidden}` ({rel})"
                );
            }
        }
        if rel.starts_with("apps/mobile-android/core-auth/") {
            assert!(
                !content.contains("import com.notoplus.feature."),
                ":core-auth must not depend on feature modules ({rel})"
            );
        }
        if rel.starts_with("apps/mobile-android/feature-tasks/") {
            assert!(
                !content.contains("import com.notoplus.feature.notes."),
                ":feature-tasks must stay decoupled from :feature-notes ({rel})"
            );
        }
        if rel
            != "apps/mobile-android/core-ui/src/main/java/com/notoplus/core/ui/theme/NotoTheme.kt"
        {
            for raw_color in [
                "Color(0x",
                "Color.White",
                "Color.Black",
                "Color.Red",
                "Color.Blue",
                "Color.Green",
                "Color.Gray",
            ] {
                assert!(
                    !content.contains(raw_color),
                    "Use semantic NotoThemeTokens.colors instead of `{raw_color}` in {rel}"
                );
            }
        }
    }
}

fn extract_keys_from_str(content: &str, label: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some((lhs, rhs)) = trimmed.split_once(" = ") {
            let key = lhs.trim();
            if !key.is_empty()
                && key
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            {
                assert!(
                    rhs.trim() != "\"\",",
                    "Empty i18n string for key `{key}` in {label}"
                );
                keys.push(key.to_string());
            }
        }
    }
    keys
}

fn extract_string_table_keys(path: &Path) -> Vec<String> {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    extract_keys_from_str(&content, &path.display().to_string())
}

#[test]
fn android_strings_have_vi_en_parity() {
    let base = workspace_root()
        .join("apps/mobile-android/core-ui/src/main/java/com/notoplus/core/ui/i18n");
    let vi = base.join("NotoStringsVi.kt");
    let en = base.join("NotoStringsEn.kt");
    if !vi.is_file() || !en.is_file() {
        return;
    }
    let vi_keys = extract_string_table_keys(&vi);
    let en_keys = extract_string_table_keys(&en);
    assert!(
        !vi_keys.is_empty(),
        "Expected non-empty NotoStringsVi key table"
    );
    assert_eq!(
        vi_keys, en_keys,
        "NotoStringsVi.kt and NotoStringsEn.kt must define identical keys in identical order"
    );

    for file_name in [
        "NotoCloudStrings.kt",
        "NotoHabitStrings.kt",
        "NotoParityStrings.kt",
        "NotoPomodoroStrings.kt",
        "NotoAdvancedStrings.kt",
    ] {
        let path = base.join(file_name);
        assert!(path.is_file(), "Expected delegated i18n file {file_name}");
        let content = std::fs::read_to_string(&path).unwrap_or_default();
        let vi_pos = content.find("internal fun buildVi");
        let en_pos = content.find("internal fun buildEn");
        assert!(
            vi_pos.is_some() && en_pos.is_some(),
            "{file_name} must define both buildVi* and buildEn* builders"
        );
        if let (Some(vs), Some(es)) = (vi_pos, en_pos) {
            let (vi_block, en_block) = if vs < es {
                (&content[vs..es], &content[es..])
            } else {
                (&content[vs..], &content[es..vs])
            };
            let d_vi = extract_keys_from_str(vi_block, file_name);
            let d_en = extract_keys_from_str(en_block, file_name);
            assert!(
                !d_vi.is_empty(),
                "Expected non-empty VI keys in {file_name}"
            );
            assert_eq!(
                d_vi, d_en,
                "{file_name} VI and EN builders must define identical keys in identical order"
            );
        }
    }
}

#[test]
fn android_manifests_enforce_security_invariants() {
    let root = workspace_root().join("apps/mobile-android");
    if !root.is_dir() {
        return;
    }
    let app = "app-nototasks";
    let manifest_path = root.join(app).join("src/main/AndroidManifest.xml");
    let manifest = std::fs::read_to_string(&manifest_path).unwrap_or_default();
    assert!(
        !manifest.contains("USE_EXACT_ALARM"),
        "{app} manifest must not request Play-restricted USE_EXACT_ALARM"
    );
    assert!(
        !manifest.contains("REQUEST_INSTALL_PACKAGES"),
        "{app} main manifest must never request REQUEST_INSTALL_PACKAGES (must be isolated to src/github/ flavor only)"
    );
    let play_manifest_path = root.join(app).join("src/play/AndroidManifest.xml");
    if play_manifest_path.is_file() {
        let play_manifest = std::fs::read_to_string(&play_manifest_path).unwrap_or_default();
        assert!(
            !play_manifest.contains("REQUEST_INSTALL_PACKAGES"),
            "{app} play flavor manifest must never declare REQUEST_INSTALL_PACKAGES"
        );
    }
    let play_handler_path = root
        .join(app)
        .join("src/play/java/com/hoagio107/nototasks/FlavorUpdateHandler.kt");
    assert!(
        play_handler_path.is_file(),
        "Expected Play flavor FlavorUpdateHandler.kt"
    );
    let play_handler = std::fs::read_to_string(&play_handler_path).unwrap_or_default();
    assert!(
        !play_handler.contains("package-archive") && !play_handler.contains("FileProvider"),
        "Play flavor FlavorUpdateHandler must contain zero APK install or FileProvider code"
    );
    let github_manifest =
        std::fs::read_to_string(root.join(app).join("src/github/AndroidManifest.xml"))
            .unwrap_or_default();
    assert!(
        github_manifest.contains("REQUEST_INSTALL_PACKAGES")
            && github_manifest.contains("android:exported=\"false\""),
        "GitHub flavor manifest must declare REQUEST_INSTALL_PACKAGES and non-exported FileProvider"
    );
    assert!(
        manifest.contains("data_extraction_rules") && manifest.contains("backup_rules"),
        "{app} manifest must declare backup_rules and data_extraction_rules"
    );
    let extraction = std::fs::read_to_string(
        root.join(app)
            .join("src/main/res/xml/data_extraction_rules.xml"),
    )
    .unwrap_or_default();
    let backup = std::fs::read_to_string(root.join(app).join("src/main/res/xml/backup_rules.xml"))
        .unwrap_or_default();
    for (kind, xml) in [
        ("data_extraction_rules.xml", extraction),
        ("backup_rules.xml", backup),
    ] {
        assert!(
            xml.contains("notoplus_encrypted_secrets_v1.xml")
                && xml.contains("notoplus_oauth_pending_v1.xml"),
            "{app} {kind} must exclude encrypted secrets and OAuth pending SharedPreferences"
        );
    }
    let widget_manifest =
        std::fs::read_to_string(root.join("feature-widget/src/main/AndroidManifest.xml"))
            .unwrap_or_default();
    assert!(
        !widget_manifest.contains("com.notoplus.widget.ACTION_"),
        "feature-widget manifest must not expose internal widget actions in exported intent-filters"
    );
    assert!(
        !widget_manifest.contains("showWhenLocked=\"true\""),
        "QuickVoiceActivity must not bypass the Android lock screen"
    );
}

#[test]
fn workspace_forbids_swallowing_tasks_snapshot_load_errors() {
    let mut violations = Vec::new();
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        let lines: Vec<&str> = content.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            if !line.contains("load_tasks_snapshot(") {
                continue;
            }
            let next_line = lines.get(idx + 1).copied().unwrap_or("");
            if line.contains("unwrap_or_default") || next_line.contains("unwrap_or_default") {
                violations.push(format!("{rel}:{}", idx + 1));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Never swallow load_tasks_snapshot errors with unwrap_or_default() (causes silent tasks.json overwrite): {violations:?}"
    );
}

#[test]
fn workspace_has_single_manifest_writer_and_auto_sync_state() {
    let mut manifest_writers = Vec::new();
    let mut auto_sync_defs = Vec::new();
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        if rel != "crates/notoplus-domain/src/models/config.rs"
            && content.contains("ActiveWorkspaceManifest {")
        {
            manifest_writers.push(rel.clone());
        }
        if content.contains("struct AutoSyncRuntimeState") {
            auto_sync_defs.push(rel);
        }
    }
    assert_eq!(
        manifest_writers,
        vec!["crates/notoplus-storage/src/manifest.rs".to_string()],
        "Expected single ActiveWorkspaceManifest writer in crates/notoplus-storage/src/manifest.rs"
    );
    assert_eq!(
        auto_sync_defs,
        vec!["crates/notoplus-sync/src/state.rs".to_string()],
        "Expected single AutoSyncRuntimeState definition in crates/notoplus-sync/src/state.rs"
    );
}

#[test]
fn byod_isolation_prefs_locking_and_presync_backup_invariants() {
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/") {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        if !rel.starts_with("crates/notoplus-auth/") {
            assert!(
                !content.contains("load_pcloud_bearer("),
                "Use UID-isolated load_active_pcloud_bearer instead of legacy load_pcloud_bearer in {rel}"
            );
        }
        if rel.starts_with("apps/reminder-daemon/") || rel.starts_with("apps/tasks-desktop-d2d/") {
            assert!(
                !content.contains("save_desktop_prefs("),
                "Multi-process writer {rel} must use save_desktop_prefs_three_way_locked_hlc instead of unlocked save_desktop_prefs"
            );
        }
        if rel == "crates/notoplus-sync/src/manual_sync.rs"
            || rel == "crates/notoplus-sync/src/pcloud_tasks_sync.rs"
        {
            assert!(
                content.contains("create_rotating_tasks_backup("),
                "Cloud sync engine {rel} must create a rotating pre-sync tasks.json backup before saving"
            );
        }
    }
}

#[test]
fn android_forbids_direct_vault_bypassing_disconnect() {
    for (abs, rel) in collect_android_main_kt_sources() {
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        assert!(
            !content.contains(".disconnectPcloud(")
                && !content.contains(".disconnectGoogleTasks()"),
            "Android Kotlin {rel} must route sign-out through tasksEngine.disconnectCloudAccount instead of bypassing vault isolation"
        );
    }
}

#[test]
fn workspace_forbids_legacy_gpui_tauri_or_slint_dependencies() {
    let root = workspace_root();
    let cargo_toml = std::fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    for forbidden in [
        "gpui",
        "tauri",
        "slint",
        "apps/tasks-desktop\"",
        "crates/notoplus-ui",
    ] {
        assert!(
            !cargo_toml.contains(forbidden),
            "Legacy UI framework reference `{forbidden}` must not remain in root Cargo.toml"
        );
    }
    assert!(
        !root.join("apps/tasks-desktop").exists(),
        "Legacy GPUI crate apps/tasks-desktop must stay removed"
    );
    assert!(
        !root.join("crates/notoplus-ui").exists(),
        "Legacy GPUI UI crate crates/notoplus-ui must stay removed"
    );
}

#[test]
fn direct2d_views_forbid_raw_ui_emojis() {
    let banned_symbols = ['⏰', '🔔', '📌', '⚙', '📥', '⚠', '⚑', '◷', '☑', '◢'];
    for (abs, rel) in collect_active_rust_sources() {
        if rel.contains("/unit_tests/")
            || (!rel.starts_with("apps/tasks-desktop-d2d/src/views/")
                && !rel.starts_with("apps/widget-rust/src/views/"))
        {
            continue;
        }
        let content = std::fs::read_to_string(&abs).unwrap_or_default();
        for (line_no, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            for ch in trimmed.chars() {
                let is_emoji_block = ('\u{1F300}'..='\u{1FAFF}').contains(&ch);
                assert!(
                    !is_emoji_block && !banned_symbols.contains(&ch),
                    "Forbidden raw UI emoji `{ch}` in Direct2D view {rel}:{} (use Segoe Fluent Icons)",
                    line_no + 1
                );
            }
        }
    }
}
