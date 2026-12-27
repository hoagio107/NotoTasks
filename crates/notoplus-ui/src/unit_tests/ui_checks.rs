use crate::assets::registered_icon_paths;
use crate::theme::{FS_DISPLAY_XS, FS_LG, FS_MD, FS_SM, FS_TITLE, FS_XL, FS_XS, palette};
use std::collections::HashSet;
use std::path::PathBuf;

#[test]
fn desktop_assets_contain_valid_current_color_svgs_without_emoji() {
    let icons_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("icons");
    assert!(icons_dir.is_dir(), "Expected assets/icons directory");

    let registered: HashSet<&'static str> = registered_icon_paths().into_iter().collect();
    let mut count = 0_usize;
    let Ok(entries) = std::fs::read_dir(&icons_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("svg") {
            continue;
        }
        count += 1;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let asset_key = format!("icons/{file_name}");
        assert!(
            registered.contains(asset_key.as_str()),
            "Desktop SVG exists on disk but is missing from NotoAssets::NOTO_ICONS: {asset_key}"
        );
        let svg = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(svg.contains("<svg"), "Invalid SVG: {}", path.display());
        assert!(
            svg.contains("currentColor"),
            "Desktop SVG must use stroke=\"currentColor\" for theme tinting: {}",
            path.display()
        );
    }
    assert!(count >= 25, "Expected at least 25 Tabler SVGs, got {count}");
}

#[test]
fn desktop_palette_and_typography_match_legacy_tokens() {
    let dark = palette(true);
    let light = palette(false);
    let expected_light_secondary: gpui::Hsla = gpui::rgb(0x00FA_FAFA).into();
    let expected_dark_bg: gpui::Hsla = gpui::rgb(0x000A_0A0A).into();
    let expected_dark_title_bar: gpui::Hsla = gpui::rgb(0x0026_2626).into();
    let expected_destructive: gpui::Hsla = gpui::rgb(0x00EF_4444).into();
    assert_ne!(dark.bg, light.bg);
    assert_ne!(dark.secondary_bg, light.secondary_bg);
    assert_eq!(dark.bg, expected_dark_bg);
    assert_eq!(dark.title_bar, expected_dark_title_bar);
    assert_eq!(light.secondary_bg, expected_light_secondary);
    assert_eq!(dark.destructive, expected_destructive);
    assert_eq!(light.destructive, expected_destructive);
    assert!((FS_XS - 12.0).abs() < f32::EPSILON);
    assert!((FS_SM - 14.0).abs() < f32::EPSILON);
    assert!((FS_MD - 16.0).abs() < f32::EPSILON);
    assert!((FS_LG - 18.0).abs() < f32::EPSILON);
    assert!((FS_XL - 20.0).abs() < f32::EPSILON);
    assert!((FS_DISPLAY_XS - 24.0).abs() < f32::EPSILON);
    assert!((FS_TITLE - 34.0).abs() < f32::EPSILON);
}

fn collect_rs_files(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn desktop_apps_forbid_blocking_std_sync_mpsc() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .map_or_default(std::path::Path::to_path_buf);
    let mut files = Vec::new();
    collect_rs_files(&workspace_root.join("apps/tasks-desktop/src"), &mut files);
    assert!(!files.is_empty(), "Expected desktop Rust source files");

    let mut violations = Vec::new();
    for file in files {
        let Ok(src) = std::fs::read_to_string(&file) else {
            continue;
        };
        for (idx, line) in src.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("//") {
                continue;
            }
            if trimmed.contains("std::sync::mpsc") {
                violations.push(format!("{}:{}", file.display(), idx + 1));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Blocking std::sync::mpsc found in desktop UI crate; use async channels or cx.spawn: {violations:?}"
    );
}
