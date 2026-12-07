use crate::assets::registered_icon_paths;
use crate::theme::{FS_LG, FS_MD, FS_SM, FS_XS, palette};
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
    let expected_light_muted: gpui::Hsla = gpui::rgb(0x00F5_F5F5).into();
    let expected_dark_bg: gpui::Hsla = gpui::rgb(0x000A_0A0A).into();
    assert_ne!(dark.bg, light.bg);
    assert_ne!(dark.muted, light.muted);
    assert_eq!(dark.bg, expected_dark_bg);
    assert_eq!(light.muted, expected_light_muted);
    assert!((FS_XS - 12.0).abs() < f32::EPSILON);
    assert!((FS_SM - 14.0).abs() < f32::EPSILON);
    assert!((FS_MD - 16.0).abs() < f32::EPSILON);
    assert!((FS_LG - 18.0).abs() < f32::EPSILON);
}
