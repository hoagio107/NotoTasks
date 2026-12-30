use crate::color::{Color, GlassPalette, accent_for_preset, extract_wallpaper_accent};
use crate::draw::ApproxTextMeasurer;
use crate::geom::{Point, Rect};
use crate::spring::{Animated, Spring};
use crate::text_edit::TextBuffer;
use crate::ui::{CursorKind, Ui, UiState, widget_id};
use crate::widgets::{ButtonTone, pill_button, segmented_control, switch_control, text_input_box};
use notoplus_domain::models::{AccentPreset, MotionMode};

#[test]
fn glass_palette_guarantees_wcag_aa_contrast_across_all_360_hues_and_extremes() {
    let mut seeds: Vec<Color> = (0_u16..36_u16)
        .map(|bin| Color::from_hsl(f32::from(bin * 10), 0.85, 0.55))
        .collect();
    seeds.extend([
        Color::WHITE,
        Color::BLACK,
        Color::rgb_u8(255, 255, 0),
        Color::rgb_u8(0, 255, 255),
        Color::rgb_u8(255, 0, 255),
    ]);
    for preset in AccentPreset::ALL {
        seeds.push(accent_for_preset(preset));
    }

    for is_dark in [true, false] {
        for seed in &seeds {
            let p = GlassPalette::build(is_dark, *seed, 0.68);
            assert!(
                p.text.contrast_ratio(p.solid) >= 7.0,
                "Primary text failed 7:1 (is_dark={is_dark}, seed={seed:?})"
            );
            assert!(
                p.dim.contrast_ratio(p.solid) >= 4.5,
                "Secondary text failed 4.5:1 (is_dark={is_dark}, seed={seed:?})"
            );
            assert!(
                p.on_accent.contrast_ratio(p.accent) >= 4.5,
                "on_accent vs accent failed 4.5:1 (is_dark={is_dark}, seed={seed:?})"
            );
            let rail_eff = p.rail_bg.over(p.solid);
            assert!(
                p.rail_icon.contrast_ratio(rail_eff) >= 4.2,
                "rail_icon vs rail_bg failed contrast (is_dark={is_dark}, seed={seed:?})"
            );
            assert!(
                p.rail_icon_muted.contrast_ratio(rail_eff) >= 4.2,
                "rail_icon_muted vs rail_bg failed contrast (is_dark={is_dark}, seed={seed:?})"
            );
            let card_eff = p.card.over(p.solid);
            for (name, semantic) in [
                ("urgent", p.urgent),
                ("high", p.high),
                ("medium", p.medium),
                ("low", p.low),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
            ] {
                assert!(
                    semantic.contrast_ratio(card_eff) >= 4.5,
                    "Semantic {name} failed 4.5:1 on card (is_dark={is_dark}, seed={seed:?})"
                );
            }
        }
    }
}

#[test]
fn wallpaper_accent_extractor_finds_dominant_hue_and_rejects_grey_or_empty() {
    assert!(extract_wallpaper_accent(&[]).is_none());
    let grey: Vec<u8> = [128_u8, 128, 128, 255].repeat(64);
    assert!(extract_wallpaper_accent(&grey).is_none());

    let mut rgba = Vec::with_capacity(64 * 4);
    for _ in 0..48 {
        rgba.extend_from_slice(&[35, 110, 235, 255]); // strong blue
    }
    for _ in 0..16 {
        rgba.extend_from_slice(&[20, 20, 20, 255]); // dark border
    }
    let extracted = extract_wallpaper_accent(&rgba);
    assert!(extracted.is_some());
    if let Some(c) = extracted {
        let (h, s, _) = c.to_hsl();
        assert!((195.0..=245.0).contains(&h), "Expected blue hue, got {h}");
        assert!(s >= 0.40);
    }
}

#[test]
fn text_buffer_handles_vietnamese_ime_composition_multibyte_backspace_and_undo() {
    let mut buf = TextBuffer::new(false);
    buf.insert_str("Họp ");
    assert_eq!(buf.text(), "Họp ");

    // Simulate Telex preedit "nhom" -> "nhóm" -> commit ("Họp " = 1 + 3 + 1 + 1 = 6 UTF-8 bytes)
    buf.set_composition("nhom", 4);
    let (disp1, range1, caret1) = buf.display_text_and_ranges();
    assert_eq!(disp1, "Họp nhom");
    assert_eq!(range1, Some(6..10));
    assert_eq!(caret1, 10);

    buf.set_composition("nhóm", "nhóm".len());
    let (disp2, range2, _) = buf.display_text_and_ranges();
    assert_eq!(disp2, "Họp nhóm");
    assert_eq!(range2, Some(6..11));

    buf.commit_composition("nhóm");
    assert_eq!(buf.text(), "Họp nhóm");
    assert!(buf.composition().is_none());

    // Multibyte emoji + Vietnamese diacritic backspace must never panic on UTF-8 boundaries
    buf.insert_str(" 🎯");
    assert_eq!(buf.text(), "Họp nhóm 🎯");
    buf.backspace(false);
    assert_eq!(buf.text(), "Họp nhóm ");
    buf.backspace(true);
    assert_eq!(buf.text(), "Họp ");

    assert!(buf.undo());
    assert_eq!(buf.text(), "Họp nhóm ");
    assert!(buf.redo());
    assert_eq!(buf.text(), "Họp ");

    // Out-of-bounds / mid-char cursor clamping must stay safe
    buf.set_cursor(2, false);
    assert!(buf.text().is_char_boundary(buf.cursor()));
    buf.set_cursor(999, false);
    assert_eq!(buf.cursor(), buf.text().len());
}

#[test]
fn spring_converges_cleanly_and_reduced_motion_snaps_immediately() {
    let mut anim = Animated::new(0.0);
    anim.set_target(120.0);
    let spring = Spring::for_mode(MotionMode::Springy, true);
    let mut steps = 0;
    while anim.step(spring, 1.0 / 60.0) && steps < 240 {
        steps += 1;
    }
    assert!(steps < 120, "Spring should settle within 2s, took {steps}");
    assert!((anim.value - 120.0).abs() < 0.01);

    let mut reduced = Animated::new(10.0);
    reduced.set_target(250.0);
    assert!(!reduced.step(Spring::for_mode(MotionMode::Reduced, true), 1.0 / 60.0));
    assert!((reduced.value - 250.0).abs() < f32::EPSILON);

    let mut os_disabled = Animated::new(10.0);
    os_disabled.set_target(250.0);
    assert!(!os_disabled.step(Spring::for_mode(MotionMode::Springy, false), 1.0 / 60.0));
    assert!((os_disabled.value - 250.0).abs() < f32::EPSILON);
}

#[test]
fn rect_sanitizes_nan_and_negative_dims_and_clamps_popovers_inside_viewport() {
    let bad = Rect::new(f32::NAN, f32::INFINITY, -50.0, f32::NAN);
    assert_eq!(bad, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(bad.is_empty());

    let bounds = Rect::new(0.0, 0.0, 800.0, 600.0);
    let offscreen = Rect::new(750.0, 560.0, 260.0, 220.0);
    let clamped = offscreen.clamp_to(bounds, 12.0);
    assert!(clamped.x >= 12.0);
    assert!(clamped.right() <= 788.0);
    assert!(clamped.bottom() <= 588.0);

    let mut area = Rect::new(0.0, 0.0, 100.0, 100.0);
    let top = area.cut_top(30.0);
    let left = area.cut_left(40.0);
    assert_eq!(top, Rect::new(0.0, 0.0, 100.0, 30.0));
    assert_eq!(left, Rect::new(0.0, 30.0, 40.0, 70.0));
    assert_eq!(area, Rect::new(40.0, 30.0, 60.0, 70.0));
}

#[test]
fn immediate_ui_widgets_respect_layer_hit_testing_scroll_clamping_and_caret_bounds() {
    let palette = GlassPalette::build(true, Color::rgb_u8(71, 114, 250), 0.68);
    let mut state = UiState::default();
    state.focused_id = Some(widget_id("input"));
    state.caret_blink_visible = true;
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 1024.0, 720.0);
    let mut ui = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);

    let scroll_y = ui.register_scroll(widget_id("list"), Rect::new(0.0, 40.0, 400.0, 300.0), 120.0);
    assert!((scroll_y - 0.0).abs() < f32::EPSILON);

    pill_button(
        &mut ui,
        widget_id("btn"),
        Rect::new(20.0, 20.0, 120.0, 36.0),
        None,
        "Save",
        ButtonTone::Primary,
        "save",
    );
    switch_control(
        &mut ui,
        widget_id("sw"),
        Rect::new(20.0, 70.0, 44.0, 26.0),
        true,
        "toggle",
    );
    segmented_control(
        &mut ui,
        widget_id("seg"),
        Rect::new(20.0, 110.0, 200.0, 32.0),
        &[("Drive", "drive"), ("pCloud", "pcloud")],
        0,
    );
    let buf = TextBuffer::from_text("Xin chào", false);
    text_input_box(
        &mut ui,
        widget_id("input"),
        Rect::new(20.0, 160.0, 240.0, 36.0),
        &buf,
        "Type...",
        "focus_input",
    );

    // Overlay layer 2 button overlapping layer 0 button must win hit test
    ui.set_layer(2);
    pill_button(
        &mut ui,
        widget_id("overlay_btn"),
        Rect::new(20.0, 20.0, 120.0, 36.0),
        None,
        "Modal OK",
        ButtonTone::Primary,
        "modal_ok",
    );

    let frame = ui.finish();
    assert_eq!(
        frame
            .hit_test(Point::new(50.0, 35.0))
            .and_then(|s| s.action),
        Some("modal_ok")
    );
    assert_eq!(
        frame
            .hit_test(Point::new(170.0, 125.0))
            .and_then(|s| s.action),
        Some("pcloud")
    );
    assert_eq!(frame.cursor_at(Point::new(50.0, 175.0)), CursorKind::IBeam);
    assert!(frame.active_caret_rect.is_some());
}

#[cfg(target_os = "windows")]
#[test]
fn offscreen_direct2d_wic_png_renders_valid_png_file() -> Result<(), Box<dyn std::error::Error>> {
    use crate::backend::render_draw_list_to_png;
    use crate::draw::DrawList;
    use crate::widgets::{draw_bar_chart, draw_card_14};
    use tempfile::tempdir;

    let palette = GlassPalette::build(true, Color::rgb_u8(71, 114, 250), 0.70);
    let mut state = UiState::default();
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 640.0, 360.0);
    let mut ui = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);
    ui.out
        .draw
        .fill_gradient(vp, 0.0, palette.tint_top, palette.tint_bottom);
    draw_card_14(&mut ui, Rect::new(24.0, 24.0, 592.0, 312.0), false);
    draw_bar_chart(
        &mut ui,
        Rect::new(48.0, 64.0, 540.0, 220.0),
        &[
            ("T2", 4.0, palette.accent),
            ("T3", 7.0, palette.success),
            ("T4", 3.0, palette.warning),
        ],
    );
    let draw: DrawList = ui.finish().draw;

    let dir = tempdir()?;
    let png = dir.path().join("smoke_d2d.png");
    render_draw_list_to_png(&draw, palette, vp.w, vp.h, 1.5, &png)?;
    let bytes = std::fs::read(&png)?;
    assert!(bytes.len() > 256, "Expected non-trivial PNG output");
    assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
    Ok(())
}

#[test]
fn text_buffer_word_navigation_and_deletion_step_over_punctuation_and_ime_cancel() {
    let mut buf = TextBuffer::from_text("Họp #work !1 09:30", false);
    // Repeated Ctrl+Backspace must always make progress past punctuation and never stall
    let mut steps = 0;
    while !buf.text().is_empty() && steps < 20 {
        let before = buf.text().len();
        buf.backspace(true);
        assert!(
            buf.text().len() < before,
            "Ctrl+Backspace stalled at {:?}",
            buf.text()
        );
        steps += 1;
    }
    assert_eq!(buf.text(), "");

    // Repeated Ctrl+Delete from start must also advance past punctuation without stalling
    buf.set_text("alpha-beta:09/12 #tag");
    buf.move_home(false);
    let mut del_steps = 0;
    while !buf.text().is_empty() && del_steps < 20 {
        let before = buf.text().len();
        buf.delete_forward(true);
        assert!(
            buf.text().len() < before,
            "Ctrl+Delete stalled at {:?}",
            buf.text()
        );
        del_steps += 1;
    }
    assert_eq!(buf.text(), "");

    // IME composition cancel restores clean text without mutating committed content
    buf.set_text("Ghi chú");
    buf.set_composition("tieengs", 7);
    assert_eq!(buf.display_text_and_ranges().0, "Ghi chútieengs");
    buf.cancel_composition();
    assert_eq!(buf.text(), "Ghi chú");
    assert!(buf.composition().is_none());

    // Single-line flattens newlines while multiline preserves LF
    let mut single = TextBuffer::new(false);
    single.insert_str("line1\r\nline2");
    assert_eq!(single.text(), "line1 line2");
    let mut multi = TextBuffer::new(true);
    multi.insert_str("line1\r\nline2");
    assert_eq!(multi.text(), "line1\nline2");
}

#[test]
fn badge_tint_guarantees_wcag_aa_on_tinted_chip_backgrounds_and_drop_zones_do_not_swallow_clicks() {
    let custom_hexes = [
        "#000000", "#FFFFFF", "#FFFF00", "#00FFFF", "#FF00FF", "#10B981", "#4772FA", "#EA580C",
    ];
    for is_dark in [true, false] {
        let p = GlassPalette::build(is_dark, Color::rgb_u8(71, 114, 250), 0.68);
        let card_eff = p.card.over(p.solid);
        for hex in custom_hexes {
            let raw = Color::from_hex(hex).unwrap_or(Color::WHITE);
            let tinted = p.badge_tint(raw);
            let chip_bg = tinted.alpha(0.16).over(card_eff);
            assert!(
                tinted.contrast_ratio(chip_bg) >= 4.45,
                "badge_tint({hex}) contrast failed in dark={is_dark}: {:.2}",
                tinted.contrast_ratio(chip_bg)
            );
        }
    }

    // Verify drop-only zone pushed AFTER a card does NOT block clicking the card,
    // while draw_popover_surface DOES block clicking through to the scrim behind it.
    let palette = GlassPalette::build(true, Color::rgb_u8(71, 114, 250), 0.68);
    let mut state = UiState::default();
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut ui = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);

    ui.click_spot(
        widget_id("card"),
        Rect::new(20.0, 20.0, 160.0, 50.0),
        "select_card",
        CursorKind::Hand,
        None,
    );
    ui.add_spot(crate::ui::HitSpot {
        id: widget_id("drop_col"),
        rect: Rect::new(10.0, 10.0, 200.0, 300.0),
        action: None,
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::Arrow,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: Some("prio:High".to_string()),
        layer: 0,
    });

    ui.set_layer(2);
    ui.click_spot(
        widget_id("scrim"),
        vp,
        "close_modal",
        CursorKind::Arrow,
        None,
    );
    crate::widgets::draw_popover_surface(&mut ui, Rect::new(300.0, 150.0, 320.0, 240.0));

    let frame = ui.finish();
    // Inside modal whitespace hits the inert popover blocker (action == None), NOT close_modal
    let modal_hit = frame.hit_test(Point::new(420.0, 250.0));
    assert!(modal_hit.is_some());
    assert_eq!(modal_hit.and_then(|s| s.action), None);
    // Outside modal hits close_modal scrim
    assert_eq!(
        frame
            .hit_test(Point::new(50.0, 40.0))
            .and_then(|s| s.action),
        Some("close_modal")
    );

    // Without layer-2 modal, card inside drop zone wins over drop-only spot
    let mut ui2 = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);
    ui2.click_spot(
        widget_id("card2"),
        Rect::new(20.0, 20.0, 160.0, 50.0),
        "select_card",
        CursorKind::Hand,
        None,
    );
    ui2.add_spot(crate::ui::HitSpot {
        id: widget_id("drop_col2"),
        rect: Rect::new(10.0, 10.0, 200.0, 300.0),
        action: None,
        alt_action: None,
        hover_action: None,
        cursor: CursorKind::Arrow,
        tooltip: None,
        is_text_input: false,
        drag_source: None,
        drop_target: Some("prio:High".to_string()),
        layer: 0,
    });
    let frame2 = ui2.finish();
    assert_eq!(
        frame2
            .hit_test(Point::new(50.0, 40.0))
            .and_then(|s| s.action),
        Some("select_card")
    );
}

#[test]
fn multiline_text_buffer_navigation_word_select_hit_test_and_line2_ime() {
    let mut buf = TextBuffer::from_text("Dòng một\nDòng hai tiếng Việt\nBa", true);
    buf.set_cursor(0, false);
    buf.move_end(false);
    assert_eq!(&buf.text()[..buf.cursor()], "Dòng một");

    buf.move_down(false);
    assert!(buf.text()[..buf.cursor()].starts_with("Dòng một\nDòng hai"));
    buf.move_home(false);
    assert_eq!(&buf.text()[..buf.cursor()], "Dòng một\n");

    // IME preedit on line 2 stays anchored cleanly on line 2
    buf.set_composition("tieng", 5);
    let (disp, comp_rng, caret) = buf.display_text_and_ranges();
    assert!(disp.starts_with("Dòng một\ntiengDòng hai"));
    assert_eq!(comp_rng, Some("Dòng một\n".len().."Dòng một\ntieng".len()));
    assert_eq!(caret, "Dòng một\ntieng".len());
    buf.commit_composition("Tiếng ");
    assert!(buf.text().starts_with("Dòng một\nTiếng Dòng hai"));

    buf.move_up(false);
    assert!(buf.cursor() <= "Dòng một".len());

    // Word double-click selection & coordinate hit test
    let measurer = ApproxTextMeasurer;
    let byte =
        buf.hit_test_byte_offset(35.0, 2.0, 13.0, crate::draw::FontWeight::Regular, &measurer);
    buf.select_word_at(byte);
    assert_ne!(buf.selected_text(), "");
}

#[test]
fn scroll_layer_isolation_horizontal_scroll_obsidian_palette_and_win32_helpers() {
    let palette = GlassPalette::build_with_shade(
        true,
        Color::rgb_u8(71, 114, 250),
        0.68,
        notoplus_domain::models::DarkShade::Dark,
    );
    assert!(palette.text.contrast_ratio(palette.solid) >= 7.0);
    assert!(palette.dim.contrast_ratio(palette.solid) >= 4.5);

    let mut state = UiState::default();
    state.begin_frame();
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut ui = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);

    let _ = ui.register_scroll(
        widget_id("bg_vscroll"),
        Rect::new(0.0, 0.0, 800.0, 600.0),
        1400.0,
    );
    let _ = ui.register_hscroll(
        widget_id("bg_hscroll"),
        Rect::new(0.0, 0.0, 800.0, 600.0),
        1600.0,
    );
    ui.set_layer(2);
    crate::widgets::draw_popover_surface(&mut ui, Rect::new(200.0, 100.0, 400.0, 300.0));
    let frame = ui.finish();

    // Inside Layer-2 modal, Layer-0 background scroll MUST NOT be matched (zero bleed-through)
    assert!(frame.scroll_at(Point::new(300.0, 200.0)).is_none());
    // Outside Layer-2 modal, Layer-0 vertical & horizontal scrolls match cleanly
    assert_eq!(
        frame.scroll_at(Point::new(50.0, 50.0)).map(|r| r.id),
        Some(widget_id("bg_vscroll"))
    );
    assert_eq!(
        frame
            .scroll_at_axis(Point::new(50.0, 50.0), true)
            .map(|r| r.id),
        Some(widget_id("bg_hscroll"))
    );

    #[cfg(target_os = "windows")]
    {
        use crate::backend::window::{
            clamp_window_bounds_to_monitors, clamp_window_rect_to_monitors, map_virtual_key,
            utf16_offset_to_utf8_byte,
        };
        use crate::ui::Key;
        assert_eq!(map_virtual_key(0xBC), Some(Key::Char(',')));
        assert_eq!(map_virtual_key(0xBB), Some(Key::Char('=')));
        assert_eq!(map_virtual_key(0xBD), Some(Key::Char('-')));
        assert_eq!(map_virtual_key(0x6B), Some(Key::Char('+')));
        assert_eq!(map_virtual_key(0x6D), Some(Key::Char('-')));
        // Surrogate-pair emoji (2 UTF-16 units, 4 UTF-8 bytes) + Vietnamese diacritics
        let s = "🎉Việt";
        assert_eq!(utf16_offset_to_utf8_byte(s, 2), 4);
        assert_eq!(utf16_offset_to_utf8_byte(s, 4), "🎉Vi".len());
        let (cx, cy) = clamp_window_bounds_to_monitors(-50_000, -50_000, 1000, 700);
        assert!(cx > -40_000 && cy > -40_000);
        let (_rx, _ry, rw, rh) = clamp_window_rect_to_monitors(0, 0, 99_999, 99_999);
        assert!(rw < 99_999 && rh < 99_999);
    }
}

#[cfg(target_os = "windows")]
#[test]
fn offscreen_direct2d_renders_rounded_clip_arcs_tooltips_and_multiline_inputs()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let out = dir.path().join("phase1_primitives.png");
    let palette = GlassPalette::build(true, Color::rgb_u8(99, 102, 241), 0.70);
    let mut state = UiState::default();
    let measurer = ApproxTextMeasurer;
    let vp = Rect::new(0.0, 0.0, 480.0, 320.0);
    let mut ui = Ui::<&'static str>::new(palette, vp, &mut state, &measurer);

    ui.push_clip(Rect::new(12.0, 12.0, 456.0, 296.0), 14.0);
    ui.out.draw.fill_rect(vp, 0.0, palette.solid);
    ui.out.draw.ring_arc_with_track_sweep(
        Point::new(90.0, 100.0),
        48.0,
        6.0,
        135.0,
        180.0,
        palette.accent,
        Some(palette.track),
        270.0,
    );
    let ml = TextBuffer::from_text("Dòng 1 tiếng Việt\nDòng 2 ghi chú", true);
    let inp_id = widget_id("ml-test");
    ui.state.focused_id = Some(inp_id);
    ui.state.caret_blink_visible = true;
    crate::widgets::text_input_styled(
        &mut ui,
        inp_id,
        Rect::new(160.0, 30.0, 280.0, 90.0),
        &ml,
        "Ghi chú...",
        13.0,
        crate::draw::FontWeight::Regular,
        true,
        "focus",
    );
    crate::widgets::slider_control(
        &mut ui,
        widget_id("zoom-sl"),
        Rect::new(160.0, 140.0, 220.0, 24.0),
        0.65,
        "slide",
    );
    crate::widgets::render_tooltip_overlay(
        &mut ui,
        "Phóng to",
        Rect::new(40.0, 200.0, 32.0, 32.0),
        Some(Color::rgb_u8(40, 200, 64)),
    );
    crate::widgets::render_drag_ghost(&mut ui, Point::new(220.0, 220.0), "Kéo thả thẻ");
    ui.pop_clip();

    let frame = ui.finish();
    assert!(frame.active_caret_rect.is_some());
    crate::backend::device::render_draw_list_to_png(&frame.draw, palette, vp.w, vp.h, 1.0, &out)?;
    let bytes = std::fs::read(&out)?;
    assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
    Ok(())
}

#[cfg(target_os = "windows")]
struct LiveWinTestDelegate {
    buf: TextBuffer,
    paints: u32,
    ime_ends: u32,
    nc_moves: u32,
    nc_downs: u32,
    nc_ups: u32,
    close_requested: bool,
}

#[cfg(target_os = "windows")]
impl crate::backend::AppDelegate for LiveWinTestDelegate {
    fn on_init(&mut self, _handle: crate::backend::WindowHandle) {}
    fn on_event(
        &mut self,
        event: crate::ui::Event,
        _handle: &crate::backend::WindowHandle,
    ) -> bool {
        match event {
            crate::ui::Event::KeyDown {
                key: crate::ui::Key::Backspace,
                ..
            } => {
                self.buf.backspace(false);
                true
            }
            crate::ui::Event::CharInput(s) => {
                self.buf.insert_str(&s);
                true
            }
            crate::ui::Event::ImeEnd => {
                self.buf.cancel_composition();
                self.ime_ends += 1;
                true
            }
            crate::ui::Event::PointerMove(_) => {
                self.nc_moves += 1;
                true
            }
            crate::ui::Event::PointerDown { .. } => {
                self.nc_downs += 1;
                true
            }
            crate::ui::Event::PointerUp { .. } => {
                self.nc_ups += 1;
                true
            }
            _ => false,
        }
    }
    fn on_wake(&mut self, _handle: &crate::backend::WindowHandle) -> bool {
        false
    }
    fn on_tick(&mut self, _dt_secs: f32, _handle: &crate::backend::WindowHandle) -> bool {
        false
    }
    fn on_second_tick(&mut self, _handle: &crate::backend::WindowHandle) -> bool {
        false
    }
    fn on_system_setting_changed(&mut self, _handle: &crate::backend::WindowHandle) {}
    fn on_close_requested(&mut self, _handle: &crate::backend::WindowHandle) -> bool {
        self.close_requested = true;
        false
    }
    fn backdrop_config(&self) -> (bool, notoplus_domain::models::GlassMode, f32) {
        (true, notoplus_domain::models::GlassMode::default(), 0.72)
    }
    fn ui_zoom(&self) -> f32 {
        1.0
    }
    fn render(
        &mut self,
        viewport: Rect,
        _measurer: &dyn crate::draw::TextMeasurer,
    ) -> (crate::draw::DrawList, GlassPalette, Option<Rect>, bool) {
        self.paints += 1;
        let palette = GlassPalette::build(true, Color::rgb_u8(99, 102, 241), 0.72);
        let mut draw = crate::draw::DrawList::new();
        draw.fill_rect(viewport, 0.0, palette.solid);
        (draw, palette, Some(Rect::new(20.0, 20.0, 2.0, 18.0)), false)
    }
    fn is_caption(&self, _pos: Point) -> bool {
        false
    }
    fn is_maximize_button(&self, pos: Point) -> bool {
        Rect::new(760.0, 6.0, 20.0, 22.0).contains(pos)
    }
    fn cursor_at(&self, _pos: Point) -> crate::ui::CursorKind {
        crate::ui::CursorKind::Arrow
    }
}

#[cfg(target_os = "windows")]
#[test]
fn live_win32_hwnd_handles_unikey_bursts_wm_unichar_surrogates_ime_and_d2d_paint()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::backend::window::{WindowConfig, run_hidden_win32_window_for_test};
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_BACK;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GWL_STYLE, GetWindowLongW, HTMAXBUTTON, SendMessageW, WM_CHAR, WM_CLOSE,
        WM_IME_COMPOSITION, WM_KEYDOWN, WM_NCHITTEST, WM_NCLBUTTONDOWN, WM_NCLBUTTONUP,
        WM_NCMOUSEMOVE, WM_PAINT, WM_UNICHAR, WS_CAPTION, WS_EX_APPWINDOW,
        WS_EX_NOREDIRECTIONBITMAP, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME,
    };

    let cfg = WindowConfig {
        title: "NotoTasks Live Win32 Test".to_string(),
        class_name: format!("NotoTasksLiveWinTest_{}", std::process::id()),
        width: 820,
        height: 560,
        x: None,
        y: None,
        maximized: false,
        start_minimized: false,
        min_width: None,
        min_height: None,
        tool_window: false,
    };
    let mut initial = LiveWinTestDelegate {
        buf: TextBuffer::new(false),
        paints: 0,
        ime_ends: 0,
        nc_moves: 0,
        nc_downs: 0,
        nc_ups: 0,
        close_requested: false,
    };
    initial.buf.set_composition("viee", 4);

    let finished = run_hidden_win32_window_for_test(&cfg, initial, |hwnd, _handle| {
        // Verify borderless Win32 frame omits `WS_CAPTION` (so Windows 11 DWM never paints native
        // minimize/maximize/close controls) while keeping Aero Snap, shadows, and DirectComposition.
        // SAFETY: Reading standard window style bits on our hidden live test HWND.
        let style = u32::from_ne_bytes(unsafe { GetWindowLongW(hwnd, GWL_STYLE) }.to_ne_bytes());
        // SAFETY: Reading extended window style bits on our hidden live test HWND.
        let ex_style =
            u32::from_ne_bytes(unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) }.to_ne_bytes());
        assert_eq!(style & WS_CAPTION.0, 0, "WS_CAPTION must remain stripped");
        assert_ne!(style & WS_THICKFRAME.0, 0);
        assert_ne!(style & WS_MINIMIZEBOX.0, 0);
        assert_ne!(style & WS_MAXIMIZEBOX.0, 0);
        assert_ne!(style & WS_SYSMENU.0, 0);
        assert_ne!(ex_style & WS_EX_APPWINDOW.0, 0);
        assert_ne!(ex_style & WS_EX_NOREDIRECTIONBITMAP.0, 0);

        let send = |msg: u32, wp: usize, lp: isize| {
            // SAFETY: Sending standard Win32 input & paint messages to our hidden live test HWND.
            unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wp)), Some(LPARAM(lp))) }
        };
        let send_char = |ch: char| {
            let mut units = [0_u16; 2];
            for u in ch.encode_utf16(&mut units) {
                let _ = send(WM_CHAR, usize::from(*u), 0);
            }
        };
        // 1. Windows Telex IME cancel via WM_IME_COMPOSITION(lParam == 0)
        let _ = send(WM_IME_COMPOSITION, 0, 0);
        // 2. Unikey Telex burst: "t", "i", "e", VK_BACK, "ế", "n", "g", " ", "V", "i", "e", VK_BACK, "ệ", "t"
        for ch in ['t', 'i', 'e'] {
            send_char(ch);
        }
        let _ = send(WM_KEYDOWN, usize::from(VK_BACK.0), 0);
        let _ = send(WM_CHAR, 0x08, 0); // control char ignored
        for ch in ['ế', 'n', 'g', ' ', 'V', 'i', 'e'] {
            send_char(ch);
        }
        let _ = send(WM_KEYDOWN, usize::from(VK_BACK.0), 0);
        send_char('ệ');
        send_char('t');
        // 3. Unikey WM_UNICHAR capability probe (UNICODE_NOCHAR -> TRUE) + UTF-32 codepoints
        let probe = send(WM_UNICHAR, 0xFFFF, 0);
        assert_eq!(probe.0, 1);
        let _ = send(WM_UNICHAR, ' ' as usize, 0);
        let _ = send(WM_UNICHAR, 'ư' as usize, 0);
        let _ = send(WM_UNICHAR, '🔥' as usize, 0);
        // 4. UTF-16 surrogate pair via WM_CHAR ("🚀")
        send_char('🚀');
        // 5. Native Windows 11 Snap Layouts `HTMAXBUTTON` hit-test + NC hover/click bridge
        let mut max_pt = POINT { x: 770, y: 17 };
        // SAFETY: Converting client point inside mock maximize button to screen coordinates.
        let _ = unsafe { ClientToScreen(hwnd, &raw mut max_pt) };
        let packed_xy = ((isize::try_from(max_pt.y).unwrap_or(0) & 0xFFFF) << 16)
            | (isize::try_from(max_pt.x).unwrap_or(0) & 0xFFFF);
        let ht = send(WM_NCHITTEST, 0, packed_xy);
        assert_eq!(ht.0, isize::try_from(HTMAXBUTTON).unwrap_or(9));
        let ht_max = usize::try_from(HTMAXBUTTON).unwrap_or(9);
        assert_eq!(send(WM_NCMOUSEMOVE, ht_max, packed_xy).0, 0);
        assert_eq!(send(WM_NCLBUTTONDOWN, ht_max, packed_xy).0, 0);
        assert_eq!(send(WM_NCLBUTTONUP, ht_max, packed_xy).0, 0);
        // 6. Real Direct2D + DirectComposition paint & WM_CLOSE callback
        let _ = send(WM_PAINT, 0, 0);
        let _ = send(WM_CLOSE, 0, 0);
    })?;

    assert!(finished.buf.composition().is_none());
    assert_eq!(finished.ime_ends, 1);
    assert!(finished.nc_moves >= 1);
    assert_eq!(finished.nc_downs, 1);
    assert_eq!(finished.nc_ups, 1);
    assert_eq!(finished.buf.text(), "tiếng Việt ư🔥🚀");
    assert!(finished.paints >= 1);
    assert!(finished.close_requested);
    Ok(())
}

#[cfg(target_os = "windows")]
#[test]
fn wallpaper_blur_smooths_edges_without_dark_borders_and_cover_crop_handles_multimonitor() {
    use crate::backend::wallpaper_blur::{blur_rgba_to_pbgra, compute_cover_crop};

    // 1. Uniform bright cyan image must remain uniform bright cyan (zero dark vignette borders)
    let w = 16_u32;
    let h = 16_u32;
    let uniform: Vec<u8> = [40_u8, 180, 220, 255].repeat((w * h) as usize);
    let blurred = blur_rgba_to_pbgra(&uniform, w, h, 4);
    assert_eq!(blurred.len(), (w * h * 4) as usize);
    // Corner pixel (0,0) in BGRA must stay bright & opaque (alpha == 255, B > 200)
    assert_eq!(blurred[3], 255);
    assert!(blurred[0] > 200 && blurred[1] > 160);

    // 2. Sharp vertical half split must produce smooth intermediate transition at boundary
    let mut split = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let v = if x < w / 2 { 20 } else { 240 };
            split[idx..idx + 4].copy_from_slice(&[v, v, v, 255]);
        }
    }
    let smooth = blur_rgba_to_pbgra(&split, w, h, 3);
    let mid_r = smooth[((8 * w + 8) * 4 + 2) as usize];
    assert!(
        (80..=190).contains(&mid_r),
        "Expected smooth boundary value, got {mid_r}"
    );

    // 3. Cover-crop on square 5K wallpaper mapped onto secondary negative-X 16:9 monitor
    let mon = Rect::new(-1920.0, 0.0, 1920.0, 1080.0);
    let win = Rect::new(-1440.0, 135.0, 960.0, 540.0); // centered half-size window
    let crop = compute_cover_crop(384.0, 384.0, mon, win);
    assert!(crop.x >= 0.0 && crop.y >= 0.0);
    assert!(crop.right() <= 384.01 && crop.bottom() <= 384.01);
    // Centered half-width on 384px wide square wallpaper -> crop.w == 192px, crop.x == 96px
    assert!((crop.x - 96.0).abs() < 1.0);
    assert!((crop.w - 192.0).abs() < 1.0);
    // Vertical cover crop on 16:9 inside 384x384 => visible height = 216px, half = 108px
    assert!((crop.h - 108.0).abs() < 1.0);
}

#[test]
fn focused_text_input_does_not_hold_60hz_animation_loop_and_blinks_on_dedicated_tick() {
    let mut ui_state = UiState::default();
    ui_state.focused_id = Some(widget_id("search_input"));
    ui_state.caret_blink_visible = true;

    // Focused input with settled springs and no active hover dwell MUST NOT request 60Hz ticks.
    assert!(
        !ui_state.needs_animation(),
        "Static focused caret must not hold 60 FPS animation timer"
    );
    assert!(
        !ui_state.tick(0.016, MotionMode::Springy, true),
        "60Hz UiState::tick must return false when only caret is focused"
    );

    // Dedicated 530ms caret tick toggles visibility cleanly.
    assert!(ui_state.blink_caret());
    assert!(!ui_state.caret_blink_visible);
    assert!(ui_state.blink_caret());
    assert!(ui_state.caret_blink_visible);

    // Clearing focus resets caret visible and stops repainting.
    ui_state.caret_blink_visible = false;
    ui_state.focused_id = None;
    assert!(ui_state.blink_caret());
    assert!(ui_state.caret_blink_visible);
    assert!(!ui_state.blink_caret());
}
