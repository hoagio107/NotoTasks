use std::path::{Path, PathBuf};

fn collect_files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, ext, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn slint_theme_defines_core_tokens() {
    let theme_path = manifest_dir().join("ui").join("theme.slint");
    let theme = std::fs::read_to_string(&theme_path).unwrap_or_default();
    for token in [
        "bg-window",
        "bg-card",
        "bg-elevated",
        "bg-subtle",
        "bg-hover",
        "bg-selected",
        "border",
        "text-primary",
        "text-muted",
        "accent",
        "danger",
        "priority-color",
    ] {
        assert!(
            theme.contains(token),
            "Missing theme token `{token}` in ui/theme.slint"
        );
    }
}

#[test]
fn slint_ui_uses_vector_icons_without_raw_emoji() {
    let ui_dir = manifest_dir().join("ui");
    let mut slint_files = Vec::new();
    collect_files(&ui_dir, "slint", &mut slint_files);
    assert_ne!(slint_files.len(), 0);

    let forbidden = ['📌', '⚙', '📥', '⚠', '🔔', '⚑', '◷', '☑', '↻', '◢'];
    for file in slint_files {
        let content = std::fs::read_to_string(&file).unwrap_or_default();
        for ch in forbidden {
            assert!(
                !content.contains(ch),
                "Raw emoji/symbol `{ch}` found in {}; use SVG icons under ui/icons/",
                file.display()
            );
        }
    }
}
