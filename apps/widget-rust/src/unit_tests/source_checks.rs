use notoplus_domain::models::{
    AccentPreset, DarkShade, GlassMode, MotionMode, ThemeMode, WidgetConfig,
};
use std::path::{Path, PathBuf};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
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

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn widget_uses_direct2d_without_slint_or_raw_ui_emoji() {
    let cargo_toml = std::fs::read_to_string(manifest_dir().join("Cargo.toml")).unwrap_or_default();
    assert!(
        cargo_toml.contains("notoplus-d2d"),
        "Widget must depend on shared notoplus-d2d engine"
    );
    assert!(
        !cargo_toml.contains("slint"),
        "Legacy Slint dependency must not remain in widget-rust Cargo.toml"
    );

    let mut rs_files = Vec::new();
    collect_rs_files(&manifest_dir().join("src").join("views"), &mut rs_files);
    assert_ne!(rs_files.len(), 0);
    let forbidden = ['📌', '⚙', '📥', '⚠', '🔔', '⚑', '◷', '☑', '◢'];
    for file in rs_files {
        let content = std::fs::read_to_string(&file).unwrap_or_default();
        for ch in forbidden {
            assert!(
                !content.contains(ch),
                "Raw emoji/symbol `{ch}` found in {}; use notoplus_d2d::icons glyphs",
                file.display()
            );
        }
    }
}

#[test]
fn widget_config_independent_appearance_roundtrips_and_clamps_safely() {
    // Legacy widget_config.json without new Direct2D appearance fields deserializes cleanly.
    let legacy: WidgetConfig =
        serde_json::from_str(r#"{"theme":"dark","opacity":88,"alwaysOnTop":true}"#)
            .unwrap_or_default();
    assert_eq!(legacy.theme, ThemeMode::Dark);
    assert_eq!(legacy.glass_mode, GlassMode::Wallpaper);
    assert_eq!(legacy.dark_shade, DarkShade::Dark);
    assert!(legacy.accent_from_wallpaper);
    assert!((legacy.normalized_glass_tint() - 0.68).abs() < 0.001);
    assert!((legacy.normalized_ui_zoom() - 1.0).abs() < 0.001);

    // Independent Widget appearance edits round-trip cleanly without touching DesktopPrefs.
    let custom = WidgetConfig {
        theme: ThemeMode::Light,
        dark_shade: DarkShade::Gray,
        glass_mode: GlassMode::Solid,
        glass_tint: 0.85,
        accent_from_wallpaper: false,
        accent_color: AccentPreset::Purple,
        motion_mode: MotionMode::Calm,
        ui_zoom: 1.2,
        ..WidgetConfig::default()
    };
    let json = serde_json::to_string(&custom).unwrap_or_default();
    let parsed: WidgetConfig = serde_json::from_str(&json).unwrap_or_default();
    assert_eq!(parsed.theme, ThemeMode::Light);
    assert_eq!(parsed.dark_shade, DarkShade::Gray);
    assert_eq!(parsed.glass_mode, GlassMode::Solid);
    assert!((parsed.normalized_glass_tint() - 0.85).abs() < 0.001);
    assert!(!parsed.accent_from_wallpaper);
    assert_eq!(parsed.accent_color, AccentPreset::Purple);
    assert_eq!(parsed.motion_mode, MotionMode::Calm);
    assert!((parsed.normalized_ui_zoom() - 1.2).abs() < 0.001);

    // Non-finite or out-of-range inputs clamp cleanly.
    let bad = WidgetConfig {
        glass_tint: f32::NAN,
        ui_zoom: 9.0,
        ..WidgetConfig::default()
    };
    assert!((bad.normalized_glass_tint() - 0.68).abs() < 0.001);
    assert!((bad.normalized_ui_zoom() - 2.0).abs() < 0.001);
}

#[test]
fn widget_settings_swatches_fit_inside_bounds_and_pin_locks_caption_drag() {
    use crate::actions::{ActiveOverlay, WidgetAction};
    use crate::app_state::AppState;
    use crate::delegate::WidgetApp;
    use crate::views::render_widget_frame;
    use notoplus_d2d::draw::ApproxTextMeasurer;
    use notoplus_d2d::geom::{Point, Rect};
    use notoplus_d2d::ui::{Ui, UiState, widget_id};
    use notoplus_domain::models::{LocaleMode, TasksFileSnapshot};
    use notoplus_storage::ResolvedWorkspace;

    let ws = ResolvedWorkspace {
        base_local_data_dir: PathBuf::new(),
        tasks_path: PathBuf::new(),
        manifest_path: PathBuf::new(),
        config_path: PathBuf::new(),
        manifest_locale: Some(LocaleMode::Vi),
        manifest_theme: None,
    };

    // 1. Pinned (`always_on_top == true`) disables header caption drag; unlocked enables it.
    let cfg = WidgetConfig {
        always_on_top: true,
        ..WidgetConfig::default()
    };
    let mut app = WidgetApp::new(
        AppState::new(ws, TasksFileSnapshot::default(), cfg),
        false,
        true,
    );
    let vp = Rect::new(0.0, 0.0, 396.0, 620.0);
    let measurer = ApproxTextMeasurer;
    let mut ui_state = UiState::default();
    let mut ui = Ui::<WidgetAction>::new(app.palette(), vp, &mut ui_state, &measurer);
    render_widget_frame(&mut ui, &app);
    let locked_frame = ui.finish();
    assert!(
        locked_frame.caption_rects.is_empty(),
        "Locked/pinned widget must not expose caption drag rects"
    );

    app.state.config.always_on_top = false;
    let mut ui_unlocked = Ui::<WidgetAction>::new(app.palette(), vp, &mut ui_state, &measurer);
    render_widget_frame(&mut ui_unlocked, &app);
    let unlocked_frame = ui_unlocked.finish();
    assert!(
        !unlocked_frame.caption_rects.is_empty(),
        "Unlocked widget must expose header caption drag rect"
    );

    // 2. Settings popover renders all AccentPreset::ALL swatches strictly inside viewport & blocks scrim clicks.
    app.overlay = ActiveOverlay::Settings;
    let mut ui_set = Ui::<WidgetAction>::new(app.palette(), vp, &mut ui_state, &measurer);
    render_widget_frame(&mut ui_set, &app);
    let set_frame = ui_set.finish();
    for i in 0..AccentPreset::ALL.len() {
        let sid = widget_id(("w-set-accent", i));
        let spot = set_frame.spots.iter().find(|s| s.id == sid);
        assert!(spot.is_some(), "Missing accent swatch spot {i}");
        if let Some(sp) = spot {
            assert!(
                sp.rect.x >= 8.0 && sp.rect.right() <= vp.w - 8.0,
                "Accent swatch {i} overflows popover bounds: {:?}",
                sp.rect
            );
        }
    }
    // Clicking neutral interior padding inside Settings popover must NOT hit DismissOverlay scrim.
    let inside_hit = set_frame.hit_test(Point::new(vp.w - 160.0, 108.0));
    assert!(
        !matches!(
            inside_hit.and_then(|s| s.action.as_ref()),
            Some(WidgetAction::DismissOverlay)
        ),
        "Settings popover interior must block clicks from falling through to dismiss scrim"
    );
    // Clicking outside Settings popover (far left edge) DOES hit DismissOverlay scrim.
    let outside_hit = set_frame.hit_test(Point::new(4.0, 300.0));
    assert!(
        matches!(
            outside_hit.and_then(|s| s.action.as_ref()),
            Some(WidgetAction::DismissOverlay)
        ),
        "Scrim outside Settings popover must dismiss overlay"
    );
}

#[test]
fn widget_text_input_click_caret_drag_select_and_double_click_word_select_work() {
    use crate::actions::WidgetInput;
    use crate::app_state::AppState;
    use crate::delegate::WidgetApp;
    use notoplus_d2d::backend::window::AppDelegate;
    use notoplus_d2d::draw::ApproxTextMeasurer;
    use notoplus_d2d::geom::{Point, Rect};
    use notoplus_d2d::ui::widget_id;
    use notoplus_domain::models::{LocaleMode, TasksFileSnapshot};
    use notoplus_storage::ResolvedWorkspace;

    let ws = ResolvedWorkspace {
        base_local_data_dir: PathBuf::new(),
        tasks_path: PathBuf::new(),
        manifest_path: PathBuf::new(),
        config_path: PathBuf::new(),
        manifest_locale: Some(LocaleMode::En),
        manifest_theme: None,
    };
    let mut app = WidgetApp::new(
        AppState::new(ws, TasksFileSnapshot::default(), WidgetConfig::default()),
        false,
        true,
    );
    app.quick_add.modal_open = true;
    app.focus_input(Some(WidgetInput::QaTitle));
    app.buf_mut(WidgetInput::QaTitle)
        .set_text("Alpha Beta Gamma");

    let vp = Rect::new(0.0, 0.0, 396.0, 620.0);
    let measurer = ApproxTextMeasurer;
    let _ = app.render(vp, &measurer);

    let spot_id = widget_id(("input", WidgetInput::QaTitle));
    let geom = app.ui_state.text_input_boxes.get(&spot_id).copied();
    assert!(
        geom.is_some(),
        "QuickAdd title box must record text input geometry"
    );
    let Some(geom) = geom else { return };

    // Click near the middle of "Beta" (~8 chars in).
    let beta_x = geom.inner.x + geom.font_size * 0.56 * 8.0;
    let mid_y = geom.inner.cy();
    app.place_caret_at_point(spot_id, Point::new(beta_x, mid_y), false);
    let caret = app.buf(WidgetInput::QaTitle).cursor();
    assert!(
        caret > 0 && caret < "Alpha Beta Gamma".len(),
        "Click must place caret inside text, got {caret}"
    );

    // Drag-select to the end of the field.
    app.place_caret_at_point(spot_id, Point::new(geom.inner.right(), mid_y), true);
    assert!(
        !app.buf(WidgetInput::QaTitle).selected_text().is_empty(),
        "Drag must select text range"
    );

    // Double-click selects whole word "Beta".
    app.select_word_at_point(spot_id, Point::new(beta_x, mid_y));
    assert_eq!(app.buf(WidgetInput::QaTitle).selected_text(), "Beta");
}

#[test]
fn widget_manifest_changed_switches_to_new_account_isolated_vault()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::app_state::AppState;
    use crate::delegate::WidgetApp;
    use notoplus_domain::models::{LocaleMode, TaskRecord, TasksFileSnapshot, ThemeMode};
    use notoplus_storage::{
        WatchSignal, WorkspaceManifestInput, resolve_workspace_from_root, save_tasks_snapshot,
        write_active_workspace_manifest,
    };

    let tmp = tempfile::tempdir()?;
    let base_root = tmp.path();
    let vault_a = base_root.join("vaults").join("google_user_a");
    let vault_b = base_root.join("vaults").join("pcloud_9002");

    let mut snap_a = TasksFileSnapshot::default();
    snap_a.tasks.push(TaskRecord {
        id: "alice-1".to_string(),
        title: "Alice private task".to_string(),
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&vault_a.join("task").join("tasks.json"), &snap_a)?;

    let mut snap_b = TasksFileSnapshot::default();
    snap_b.tasks.push(TaskRecord {
        id: "bob-1".to_string(),
        title: "Bob isolated task".to_string(),
        ..TaskRecord::default()
    });
    save_tasks_snapshot(&vault_b.join("task").join("tasks.json"), &snap_b)?;

    // Desktop starts on User A.
    write_active_workspace_manifest(&WorkspaceManifestInput {
        widget_root: Some(base_root),
        account_id: "google-user-a",
        account_name: "alice@example.com",
        vault_dir: &vault_a,
        theme: ThemeMode::Dark,
        locale: LocaleMode::Vi,
        now_ms: 1_000,
    })?;
    let ws = resolve_workspace_from_root(base_root);
    let mut app = WidgetApp::new(
        AppState::new(ws, snap_a, WidgetConfig::default()),
        false,
        true,
    );
    assert_eq!(app.state.snapshot.tasks.len(), 1);
    assert_eq!(app.state.snapshot.tasks[0].title, "Alice private task");

    // Desktop switches to User B and rewrites active_workspace.json.
    write_active_workspace_manifest(&WorkspaceManifestInput {
        widget_root: Some(base_root),
        account_id: "pcloud:9002",
        account_name: "bob@example.com",
        vault_dir: &vault_b,
        theme: ThemeMode::Dark,
        locale: LocaleMode::En,
        now_ms: 2_000,
    })?;
    app.reload_external(WatchSignal::ManifestChanged);

    assert_eq!(
        app.state.workspace.tasks_path,
        vault_b.join("task").join("tasks.json")
    );
    assert_eq!(app.state.snapshot.tasks.len(), 1);
    assert_eq!(app.state.snapshot.tasks[0].title, "Bob isolated task");

    // Corrupt target tasks.json fails closed: clears Alice/Bob stale tasks and locks corrupt_load_guard.
    std::fs::write(vault_b.join("task").join("tasks.json"), b"{corrupt")?;
    app.reload_external(WatchSignal::TasksChanged);
    assert!(app.state.corrupt_load_guard);
    assert!(app.state.snapshot.tasks.is_empty());

    // Glass tint percent helper renders accurate values below 50% (35..=100%).
    assert_eq!(crate::views::tint_percent_u32(0.35), 35);
    assert_eq!(crate::views::tint_percent_u32(0.42), 42);
    assert_eq!(crate::views::tint_percent_u32(0.68), 68);
    Ok(())
}

#[test]
fn desktop_widget_renders_all_eight_layouts_and_four_card_styles_cleanly()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::actions::WidgetAction;
    use crate::app_state::AppState;
    use crate::delegate::WidgetApp;
    use crate::views::render_widget_frame;
    use chrono::Local;
    use notoplus_d2d::draw::ApproxTextMeasurer;
    use notoplus_d2d::geom::Rect;
    use notoplus_d2d::ui::{Ui, UiState};
    use notoplus_domain::models::{
        LocaleMode, Priority, ProjectRecord, TaskRecord, TasksFileSnapshot, WidgetCardStyle,
        WidgetLayoutStyle,
    };
    use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;
    use notoplus_storage::ResolvedWorkspace;

    let today_ms = naive_date_to_local_midnight_ms(Local::now().date_naive());
    let mut snap = TasksFileSnapshot::default();
    snap.projects.push(ProjectRecord {
        id: "p1".to_string(),
        name: "Công việc".to_string(),
        color: Some("#4772FA".to_string()),
        ..ProjectRecord::default()
    });
    snap.tasks.push(TaskRecord {
        id: "t1".to_string(),
        title: "Họp dự án".to_string(),
        scheduled_date: Some(today_ms),
        due_date: Some(today_ms),
        priority: Some(Priority::High),
        project_id: Some("p1".to_string()),
        ..TaskRecord::default()
    });
    snap.tasks.push(TaskRecord {
        id: "t2".to_string(),
        title: "Đã hoàn thành".to_string(),
        completed: true,
        completed_at: Some(today_ms),
        scheduled_date: Some(today_ms),
        project_id: Some("p1".to_string()),
        ..TaskRecord::default()
    });

    let ws = ResolvedWorkspace {
        base_local_data_dir: PathBuf::new(),
        tasks_path: PathBuf::new(),
        manifest_path: PathBuf::new(),
        config_path: PathBuf::new(),
        manifest_locale: Some(LocaleMode::Vi),
        manifest_theme: None,
    };
    let mut app = WidgetApp::new(
        AppState::new(ws, snap, WidgetConfig::default()),
        false,
        true,
    );
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 420.0, 620.0);

    for layout in WidgetLayoutStyle::ALL {
        assert_eq!(WidgetLayoutStyle::from_wire(layout.as_wire()), layout);
        for card in WidgetCardStyle::ALL {
            assert_eq!(WidgetCardStyle::from_wire(card.as_wire()), card);
            app.state.config.layout_style = layout;
            app.state.config.card_style = card;
            let mut ui_state = UiState::default();
            let mut ui = Ui::<WidgetAction>::new(app.palette(), vp, &mut ui_state, &measurer);
            render_widget_frame(&mut ui, &app);
            let frame = ui.finish();
            assert!(
                !frame.spots.is_empty(),
                "Layout {layout:?} with card style {card:?} must emit interactive spots"
            );
            let pal = app.palette();
            let has_smooth_pill_rim = frame.draw.commands().iter().any(|cmd| {
                matches!(
                    cmd,
                    notoplus_d2d::draw::DrawCmd::StrokeLinearGradient {
                        rect,
                        width,
                        top,
                        bottom,
                        ..
                    } if *rect == vp
                        && (*width - 1.0).abs() < 0.01
                        && *top == pal.rim
                        && *bottom == pal.rim_bottom
                )
            });
            assert!(
                has_smooth_pill_rim,
                "Desktop widget must paint Smooth's exact 1px single-inset vertical gradient pill rim"
            );
        }
    }
    let json = serde_json::to_string(&app.state.config)?;
    let decoded: WidgetConfig = serde_json::from_str(&json)?;
    assert_eq!(decoded.layout_style, app.state.config.layout_style);
    assert_eq!(decoded.card_style, app.state.config.card_style);
    assert_eq!(decoded.show_lunar, app.state.config.show_lunar);
    Ok(())
}
