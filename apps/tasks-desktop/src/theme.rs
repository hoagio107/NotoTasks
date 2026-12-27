use gpui::{
    App, BoxShadow, FontFeatures, Hsla, SharedString, Styled, Window, WindowBackgroundAppearance,
    point, px as raw_px, rgb, rgba,
};
use gpui_component::{Theme, ThemeMode as ComponentThemeMode};
use notoplus_domain::models::{
    AccentPreset, DarkShade, LocaleMode, Priority, ThemeMode, WindowMaterial,
};
use notoplus_platform::{find_tasks_window_handle, set_window_theme};
use std::sync::{Arc, OnceLock};

pub(crate) use notoplus_ui::{current_ui_zoom, set_ui_zoom, ui_px as px};

pub(crate) const FS_XS: f32 = 13.0;
pub(crate) const FS_SM: f32 = 14.0;
pub(crate) const FS_15: f32 = 15.0;
pub(crate) const FS_LG: f32 = 18.0;
pub(crate) const FS_DISPLAY_XS: f32 = 24.0;

pub(crate) const FONT_UI: &str = "Segoe UI Variable Text";
pub(crate) const FONT_MONO: &str = "Cascadia Mono";

fn tabular_font_features() -> FontFeatures {
    static FEATURES: OnceLock<FontFeatures> = OnceLock::new();
    FEATURES
        .get_or_init(|| FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])))
        .clone()
}

/// Applies the Windows 11 native UI font (`Segoe UI Variable Text`) with OpenType `tnum`
/// tabular figures so dates, times, badges, and counters align cleanly across rows.
pub(crate) trait ArkeFont: Styled + Sized {
    #[must_use]
    fn arke_font(mut self) -> Self {
        let style = self.text_style();
        style.font_family = Some(SharedString::from(FONT_UI));
        style.font_features = Some(tabular_font_features());
        self
    }
}

impl<T: Styled> ArkeFont for T {}

/// Pure neutral Arke surface ladder (`Light`, `DarkGray`, `Dark`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ArkeSurface {
    Light,
    DarkGray,
    Dark,
}

impl ArkeSurface {
    #[must_use]
    pub(crate) const fn resolve(mode: ThemeMode, dark_shade: DarkShade, system_dark: bool) -> Self {
        let use_dark = match mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::System => system_dark,
        };
        if !use_dark {
            Self::Light
        } else if matches!(dark_shade, DarkShade::Gray) {
            Self::DarkGray
        } else {
            Self::Dark
        }
    }

    #[must_use]
    pub(crate) const fn is_dark(self) -> bool {
        !matches!(self, Self::Light)
    }
}

#[derive(Clone, Copy)]
struct ArkeSurfaceSpec {
    rail_bg: u32,
    lists_bg: u32,
    canvas_bg: u32,
    elevated_bg: u32,
    popover_bg: u32,
    heading_fg: u32,
    foreground: u32,
    muted_fg: u32,
    rail_icon_muted: u32,
}

#[must_use]
const fn surface_spec(surface: ArkeSurface) -> ArkeSurfaceSpec {
    match surface {
        // Arke Light ("Crisp Paper"): classic colored rail + crisp mist sidebar + pure white canvas & cards
        ArkeSurface::Light => ArkeSurfaceSpec {
            rail_bg: 0x004B_7BF5,
            lists_bg: 0x00F4_F6FA,
            canvas_bg: 0x00FF_FFFF,
            elevated_bg: 0x00FF_FFFF,
            popover_bg: 0x00FF_FFFF,
            heading_fg: 0x000F_172A,
            foreground: 0x001E_293B,
            muted_fg: 0x0064_748B,
            rail_icon_muted: 0x00D8_E4FF,
        },
        // Arke Dark Gray ("Soft Graphite"): classic deep rail + airy modern dark-gray canvas
        ArkeSurface::DarkGray => ArkeSurfaceSpec {
            rail_bg: 0x001B_1E24,
            lists_bg: 0x0024_2830,
            canvas_bg: 0x002B_303A,
            elevated_bg: 0x0033_3945,
            popover_bg: 0x0038_3F4D,
            heading_fg: 0x00F8_FAFC,
            foreground: 0x00F1_F5F9,
            muted_fg: 0x009B_A5B8,
            rail_icon_muted: 0x008A_94A6,
        },
        // Arke Dark ("Crisp Obsidian"): classic dark rail + clean slate-dark canvas
        ArkeSurface::Dark => ArkeSurfaceSpec {
            rail_bg: 0x0016_1618,
            lists_bg: 0x001C_1F27,
            canvas_bg: 0x0020_2530,
            elevated_bg: 0x0028_2E3B,
            popover_bg: 0x002E_3544,
            heading_fg: 0x00F8_FAFC,
            foreground: 0x00EE_F2F7,
            muted_fg: 0x0090_9BB0,
            rail_icon_muted: 0x0086_8C98,
        },
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AccentSpec {
    pub(crate) light: u32,
    pub(crate) on_light: u32,
    pub(crate) dark: u32,
    pub(crate) on_dark: u32,
    pub(crate) swatch: u32,
    pub(crate) rail_bg: u32,
    pub(crate) rail_icon_muted: u32,
}

/// Curated 10-accent Arke palette paired with classic colored Light Icon Rail hues.
#[must_use]
pub(crate) const fn accent_spec(accent: AccentPreset) -> AccentSpec {
    match accent {
        AccentPreset::Blue => AccentSpec {
            light: 0x0025_63EB,
            on_light: 0x00FF_FFFF,
            dark: 0x0060_A5FA,
            on_dark: 0x000B_1528,
            swatch: 0x003B_82F6,
            rail_bg: 0x004B_7BF5,
            rail_icon_muted: 0x00D8_E4FF,
        },
        AccentPreset::Indigo => AccentSpec {
            light: 0x004F_46E5,
            on_light: 0x00FF_FFFF,
            dark: 0x0081_8CF8,
            on_dark: 0x000F_1230,
            swatch: 0x0063_66F1,
            rail_bg: 0x005B_5CE6,
            rail_icon_muted: 0x00DC_E0FF,
        },
        AccentPreset::Purple => AccentSpec {
            light: 0x007C_3AED,
            on_light: 0x00FF_FFFF,
            dark: 0x00A7_8BFA,
            on_dark: 0x0016_0D2E,
            swatch: 0x008B_5CF6,
            rail_bg: 0x0095_85DE,
            rail_icon_muted: 0x00E9_E5FC,
        },
        AccentPreset::Pink => AccentSpec {
            light: 0x00DB_2777,
            on_light: 0x00FF_FFFF,
            dark: 0x00F4_72B6,
            on_dark: 0x0029_0A19,
            swatch: 0x00EC_4899,
            rail_bg: 0x00E6_6B8B,
            rail_icon_muted: 0x00FF_E0EA,
        },
        AccentPreset::Red => AccentSpec {
            light: 0x00DC_2626,
            on_light: 0x00FF_FFFF,
            dark: 0x00F8_7171,
            on_dark: 0x0029_0B0B,
            swatch: 0x00EF_4444,
            rail_bg: 0x00E9_7C82,
            rail_icon_muted: 0x00FF_E3E5,
        },
        AccentPreset::Orange => AccentSpec {
            light: 0x00C2_410C,
            on_light: 0x00FF_FFFF,
            dark: 0x00FB_923C,
            on_dark: 0x0026_1104,
            swatch: 0x00F9_7316,
            rail_bg: 0x00E8_823A,
            rail_icon_muted: 0x00FF_E8D6,
        },
        AccentPreset::Amber => AccentSpec {
            light: 0x00B4_5309,
            on_light: 0x00FF_FFFF,
            dark: 0x00FB_BF24,
            on_dark: 0x0024_1403,
            swatch: 0x00F5_9E0B,
            rail_bg: 0x00E9_AB45,
            rail_icon_muted: 0x00FF_F3DA,
        },
        AccentPreset::Green => AccentSpec {
            light: 0x0015_803D,
            on_light: 0x00FF_FFFF,
            dark: 0x004A_DE80,
            on_dark: 0x0007_1F10,
            swatch: 0x0022_C55E,
            rail_bg: 0x0080_A87C,
            rail_icon_muted: 0x00E4_F1E2,
        },
        AccentPreset::Teal => AccentSpec {
            light: 0x000F_766E,
            on_light: 0x00FF_FFFF,
            dark: 0x002D_D4BF,
            on_dark: 0x0006_1E1C,
            swatch: 0x0014_B8A6,
            rail_bg: 0x002B_C4B3,
            rail_icon_muted: 0x00D5_F7F2,
        },
        AccentPreset::Graphite => AccentSpec {
            light: 0x0033_4155,
            on_light: 0x00FF_FFFF,
            dark: 0x00CB_D5E1,
            on_dark: 0x000F_172A,
            swatch: 0x0064_748B,
            rail_bg: 0x003B_3F46,
            rail_icon_muted: 0x00C0_C5CE,
        },
    }
}

#[must_use]
pub(crate) const fn accent_label(accent: AccentPreset, locale: LocaleMode) -> &'static str {
    match (accent, locale) {
        (AccentPreset::Blue, LocaleMode::Vi) => "Xanh dương",
        (AccentPreset::Blue, LocaleMode::En) => "Blue",
        (AccentPreset::Indigo, LocaleMode::Vi) => "Chàm",
        (AccentPreset::Indigo, LocaleMode::En) => "Indigo",
        (AccentPreset::Purple, LocaleMode::Vi) => "Tím",
        (AccentPreset::Purple, LocaleMode::En) => "Purple",
        (AccentPreset::Pink, LocaleMode::Vi) => "Hồng",
        (AccentPreset::Pink, LocaleMode::En) => "Pink",
        (AccentPreset::Red, LocaleMode::Vi) => "Đỏ",
        (AccentPreset::Red, LocaleMode::En) => "Red",
        (AccentPreset::Orange, LocaleMode::Vi) => "Cam",
        (AccentPreset::Orange, LocaleMode::En) => "Orange",
        (AccentPreset::Amber, LocaleMode::Vi) => "Hổ phách",
        (AccentPreset::Amber, LocaleMode::En) => "Amber",
        (AccentPreset::Green, LocaleMode::Vi) => "Xanh lá",
        (AccentPreset::Green, LocaleMode::En) => "Green",
        (AccentPreset::Teal, LocaleMode::Vi) => "Ngọc lam",
        (AccentPreset::Teal, LocaleMode::En) => "Teal",
        (AccentPreset::Graphite, LocaleMode::Vi) => "Than chì",
        (AccentPreset::Graphite, LocaleMode::En) => "Graphite",
    }
}

fn srgb_channel_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[must_use]
pub(crate) fn relative_luminance(color: Hsla) -> f32 {
    let rgba = color.to_rgb();
    let r = srgb_channel_to_linear(rgba.r);
    let g = srgb_channel_to_linear(rgba.g);
    let b = srgb_channel_to_linear(rgba.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[must_use]
pub(crate) fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Automatically shifts lightness of `accent` until WCAG contrast against `surface` reaches >= 4.5:1.
#[must_use]
pub(crate) fn calibrate_readable_accent(accent: Hsla, surface: Hsla, is_dark: bool) -> Hsla {
    if contrast_ratio(accent, surface) >= 4.5 {
        return accent;
    }
    let mut candidate = accent;
    for _ in 0..24 {
        candidate.l = if is_dark {
            (candidate.l + 0.03).min(0.92)
        } else {
            (candidate.l - 0.03).max(0.18)
        };
        if contrast_ratio(candidate, surface) >= 4.5 {
            break;
        }
    }
    candidate
}

fn shift_lightness(color: Hsla, delta: f32) -> Hsla {
    Hsla {
        l: (color.l + delta).clamp(0.05, 0.96),
        ..color
    }
}

/// Arke-inspired 4-tier neutral surface + independent accent palette for `apps/tasks-desktop`.
/// Kept strictly `<= 256` bytes so passing by value stays cheap and clippy-clean.
#[derive(Clone, Copy)]
pub(crate) struct NotoPalette {
    pub(crate) is_dark: bool,
    pub(crate) surface: ArkeSurface,
    pub(crate) accent: AccentPreset,
    /// Column 3: primary workspace canvas surface.
    pub(crate) bg: Hsla,
    /// Primary body text ink.
    pub(crate) foreground: Hsla,
    /// Opaque floating popover/modal surface.
    pub(crate) popover: Hsla,
    /// Primary interactive accent color.
    pub(crate) primary: Hsla,
    /// WCAG >= 4.5:1 calibrated accent color for text & date badges on `bg`.
    pub(crate) readable_accent: Hsla,
    /// High-contrast ink painted on top of `primary`.
    pub(crate) primary_fg: Hsla,
    /// Subtle recessed surface fill.
    pub(crate) muted: Hsla,
    /// Muted secondary ink.
    pub(crate) muted_fg: Hsla,
    /// Pointer hover wash.
    pub(crate) hover: Hsla,
    /// Selected row wash.
    pub(crate) selected: Hsla,
    /// Standard 1px divider border.
    pub(crate) border: Hsla,
    /// Ultra-crisp hairline border between rows.
    pub(crate) hairline: Hsla,
    /// Focused ring outline.
    pub(crate) ring: Hsla,
    /// Destructive / Overdue / Urgent red.
    pub(crate) destructive: Hsla,
}

impl NotoPalette {
    /// Column 1: classic colored Light Icon Rail / deep Dark Icon Rail.
    #[must_use]
    pub(crate) fn rail_bg(self) -> Hsla {
        if self.is_dark {
            rgb(surface_spec(self.surface).rail_bg).into()
        } else {
            rgb(accent_spec(self.accent).rail_bg).into()
        }
    }

    #[must_use]
    pub(crate) fn rail_icon(self) -> Hsla {
        if self.is_dark {
            rgb(0x00E8_ECF4).into()
        } else {
            rgb(0x00FF_FFFF).into()
        }
    }

    #[must_use]
    pub(crate) fn rail_icon_muted(self) -> Hsla {
        if self.is_dark {
            rgb(surface_spec(self.surface).rail_icon_muted).into()
        } else {
            rgb(accent_spec(self.accent).rail_icon_muted).into()
        }
    }

    #[must_use]
    pub(crate) fn rail_border(self) -> Hsla {
        if self.is_dark {
            Hsla::from(rgb(0x00FF_FFFF)).opacity(0.06)
        } else {
            Hsla::from(rgb(0x0000_0000)).opacity(0.08)
        }
    }

    #[must_use]
    pub(crate) fn rail_active_bg(self) -> Hsla {
        self.rail_icon()
            .opacity(if self.is_dark { 0.12 } else { 0.20 })
    }

    /// Column 2: neutral collapsible sidebar & Kanban column surface.
    #[must_use]
    pub(crate) fn lists_bg(self) -> Hsla {
        rgb(surface_spec(self.surface).lists_bg).into()
    }

    #[must_use]
    pub(crate) const fn lists_active_bg(self) -> Hsla {
        self.selected
    }

    /// Solid opaque workspace canvas fill.
    #[must_use]
    pub(crate) fn canvas_solid(self) -> Hsla {
        rgb(surface_spec(self.surface).canvas_bg).into()
    }

    /// Crisp elevated surface for Kanban cards and Focus/Stats KPI tiles.
    #[must_use]
    pub(crate) fn elevated_bg(self) -> Hsla {
        rgb(surface_spec(self.surface).elevated_bg).into()
    }

    /// Secondary backdrop / frame fill.
    #[must_use]
    pub(crate) fn secondary_bg(self) -> Hsla {
        self.lists_bg()
    }

    #[must_use]
    pub(crate) const fn paper(self) -> Hsla {
        self.bg
    }

    #[must_use]
    pub(crate) fn paper_solid(self) -> Hsla {
        self.canvas_solid()
    }

    #[must_use]
    pub(crate) fn heading_fg(self) -> Hsla {
        rgb(surface_spec(self.surface).heading_fg).into()
    }

    #[must_use]
    pub(crate) fn body_fg(self) -> Hsla {
        self.foreground
            .opacity(if self.is_dark { 0.90 } else { 0.88 })
    }

    #[must_use]
    pub(crate) fn line_strong(self) -> Hsla {
        self.foreground
            .opacity(if self.is_dark { 0.19 } else { 0.16 })
    }

    #[must_use]
    pub(crate) const fn wash(self) -> Hsla {
        self.hover
    }

    #[must_use]
    pub(crate) fn wash_strong(self) -> Hsla {
        self.foreground
            .opacity(if self.is_dark { 0.11 } else { 0.075 })
    }

    #[must_use]
    pub(crate) fn column_bg(self) -> Hsla {
        self.lists_bg()
    }

    #[must_use]
    pub(crate) fn segment_track(self) -> Hsla {
        if self.is_dark {
            Hsla::from(rgb(0x0000_0000)).opacity(0.22)
        } else {
            self.foreground.opacity(0.05)
        }
    }

    #[must_use]
    pub(crate) fn segment_thumb(self) -> Hsla {
        if self.is_dark {
            self.elevated_bg()
        } else {
            rgb(0x00FF_FFFF).into()
        }
    }

    #[must_use]
    pub(crate) fn veil(self) -> Hsla {
        if self.is_dark {
            rgba(0x0000_0052).into()
        } else {
            rgba(0x0F17_2A20).into()
        }
    }

    #[must_use]
    pub(crate) const fn border_subtle(self) -> Hsla {
        self.hairline
    }

    #[must_use]
    pub(crate) fn primary_hover(self) -> Hsla {
        shift_lightness(self.primary, if self.is_dark { 0.04 } else { -0.05 })
    }

    #[must_use]
    pub(crate) fn primary_pressed(self) -> Hsla {
        shift_lightness(self.primary, if self.is_dark { -0.06 } else { -0.10 })
    }

    #[must_use]
    pub(crate) const fn primary_soft(self) -> Hsla {
        self.selected
    }

    #[must_use]
    pub(crate) const fn primary_ring(self) -> Hsla {
        self.ring
    }

    #[must_use]
    pub(crate) fn teal(self) -> Hsla {
        if self.is_dark {
            rgb(0x002D_D4BF).into()
        } else {
            rgb(0x000D_9488).into()
        }
    }

    #[must_use]
    pub(crate) fn destructive_fg() -> Hsla {
        rgb(0x00FF_FFFF).into()
    }

    #[must_use]
    pub(crate) fn destructive_hover(self) -> Hsla {
        if self.is_dark {
            rgb(0x00EF_4444).into()
        } else {
            rgb(0x00B9_1C1C).into()
        }
    }

    #[must_use]
    pub(crate) fn destructive_soft(self) -> Hsla {
        self.destructive
            .opacity(if self.is_dark { 0.17 } else { 0.10 })
    }

    #[must_use]
    pub(crate) const fn destructive_text(self) -> Hsla {
        self.destructive
    }

    #[must_use]
    pub(crate) fn success(self) -> Hsla {
        if self.is_dark {
            rgb(0x004A_DE80).into()
        } else {
            rgb(0x0015_803D).into()
        }
    }

    #[must_use]
    pub(crate) fn success_soft(self) -> Hsla {
        self.success()
            .opacity(if self.is_dark { 0.17 } else { 0.10 })
    }

    #[must_use]
    pub(crate) fn orange(self) -> Hsla {
        if self.is_dark {
            rgb(0x00FB_923C).into()
        } else {
            rgb(0x00C2_410C).into()
        }
    }

    #[must_use]
    pub(crate) fn orange_soft(self) -> Hsla {
        self.orange()
            .opacity(if self.is_dark { 0.17 } else { 0.11 })
    }

    #[must_use]
    pub(crate) fn warning(self) -> Hsla {
        if self.is_dark {
            rgb(0x00FB_BF24).into()
        } else {
            rgb(0x00B4_5309).into()
        }
    }

    #[must_use]
    pub(crate) fn warning_soft(self) -> Hsla {
        self.warning()
            .opacity(if self.is_dark { 0.17 } else { 0.11 })
    }

    #[must_use]
    pub(crate) fn warning_text(self) -> Hsla {
        self.warning()
    }

    #[must_use]
    pub(crate) fn info(self) -> Hsla {
        if self.is_dark {
            rgb(0x0060_A5FA).into()
        } else {
            rgb(0x0025_63EB).into()
        }
    }

    #[must_use]
    pub(crate) fn info_soft(self) -> Hsla {
        self.info().opacity(if self.is_dark { 0.17 } else { 0.10 })
    }
}

#[must_use]
pub(crate) fn palette_for_arke(
    surface: ArkeSurface,
    accent: AccentPreset,
    material: WindowMaterial,
) -> NotoPalette {
    let spec = surface_spec(surface);
    let ac = accent_spec(accent);
    let is_dark = surface.is_dark();
    let is_mica = material == WindowMaterial::Mica;

    let canvas_solid: Hsla = rgb(spec.canvas_bg).into();
    let bg = if is_mica {
        canvas_solid.opacity(if is_dark { 0.94 } else { 0.96 })
    } else {
        canvas_solid
    };
    let ink: Hsla = rgb(spec.foreground).into();
    let primary: Hsla = rgb(if is_dark { ac.dark } else { ac.light }).into();
    let primary_fg: Hsla = rgb(if is_dark { ac.on_dark } else { ac.on_light }).into();
    let readable_accent = calibrate_readable_accent(primary, canvas_solid, is_dark);

    NotoPalette {
        is_dark,
        surface,
        accent,
        bg,
        foreground: ink,
        popover: rgb(spec.popover_bg).into(),
        primary,
        readable_accent,
        primary_fg,
        muted: ink.opacity(if is_dark { 0.055 } else { 0.038 }),
        muted_fg: rgb(spec.muted_fg).into(),
        hover: ink.opacity(if is_dark { 0.06 } else { 0.04 }),
        selected: primary.opacity(if is_dark { 0.18 } else { 0.10 }),
        border: ink.opacity(if is_dark { 0.10 } else { 0.085 }),
        hairline: ink.opacity(if is_dark { 0.065 } else { 0.055 }),
        ring: primary.opacity(if is_dark { 0.65 } else { 0.55 }),
        destructive: rgb(if is_dark { 0x00F8_7171 } else { 0x00DC_2626 }).into(),
    }
}

#[must_use]
pub(crate) fn hsla_from_hex(hex: &str) -> Hsla {
    notoplus_ui::hsla_from_hex(hex)
}

#[must_use]
pub(crate) fn priority_color(priority: Priority, p: NotoPalette) -> Hsla {
    match priority {
        Priority::Urgent => p.destructive,
        Priority::High => p.orange(),
        Priority::Medium => p.warning(),
        Priority::Low => p.info(),
        Priority::None => p.muted_fg,
    }
}

#[must_use]
pub(crate) fn priority_pill_colors(priority: Priority, p: NotoPalette) -> (Hsla, Hsla) {
    match priority {
        Priority::Urgent => (p.destructive_text(), p.destructive_soft()),
        Priority::High => (p.orange(), p.orange_soft()),
        Priority::Medium => (p.warning_text(), p.warning_soft()),
        Priority::Low => (p.info(), p.info_soft()),
        Priority::None => (p.muted_fg, p.muted),
    }
}

fn hairline_shadow(color: Hsla, inset: bool) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(raw_px(0.), raw_px(0.)),
        blur_radius: raw_px(0.),
        spread_radius: raw_px(1.),
        inset,
    }
}

fn drop_shadow(color: Hsla, y: f32, sigma: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(raw_px(0.), raw_px(y)),
        blur_radius: raw_px(sigma),
        spread_radius: raw_px(0.),
        inset: false,
    }
}

#[must_use]
pub(crate) fn elev_thumb(p: NotoPalette) -> Vec<BoxShadow> {
    let veil = if p.is_dark {
        Hsla::from(rgb(0x0000_0000)).opacity(0.24)
    } else {
        Hsla::from(rgb(0x000F_172A)).opacity(0.06)
    };
    vec![
        hairline_shadow(p.border, false),
        drop_shadow(veil, 1.0, 1.5),
    ]
}

#[must_use]
pub(crate) fn elev_menu(p: NotoPalette) -> Vec<BoxShadow> {
    if p.is_dark {
        let veil = Hsla::from(rgb(0x0000_0000));
        vec![
            drop_shadow(veil.opacity(0.24), 1.0, 2.0),
            drop_shadow(veil.opacity(0.28), 5.0, 10.0),
            hairline_shadow(p.foreground.opacity(0.11), true),
        ]
    } else {
        let veil = Hsla::from(rgb(0x000F_172A));
        vec![
            hairline_shadow(p.foreground.opacity(0.08), false),
            drop_shadow(veil.opacity(0.06), 0.0, 1.5),
            drop_shadow(veil.opacity(0.08), 4.0, 8.0),
        ]
    }
}

#[must_use]
pub(crate) fn elev_dialog(p: NotoPalette) -> Vec<BoxShadow> {
    if p.is_dark {
        let veil = Hsla::from(rgb(0x0000_0000));
        vec![
            drop_shadow(veil.opacity(0.32), 1.0, 3.0),
            drop_shadow(veil.opacity(0.38), 6.0, 12.0),
            hairline_shadow(p.foreground.opacity(0.13), true),
        ]
    } else {
        let veil = Hsla::from(rgb(0x000F_172A));
        vec![
            hairline_shadow(p.foreground.opacity(0.08), false),
            drop_shadow(veil.opacity(0.08), 0.0, 2.0),
            drop_shadow(veil.opacity(0.10), 5.0, 10.0),
        ]
    }
}

#[must_use]
pub(crate) const fn window_background_for(material: WindowMaterial) -> WindowBackgroundAppearance {
    match material {
        WindowMaterial::Mica => WindowBackgroundAppearance::MicaBackdrop,
        WindowMaterial::Solid => WindowBackgroundAppearance::Opaque,
    }
}

/// Synchronizes `gpui_component::Theme`, Windows 11 DWM backdrop, and the Arke surface+accent tokens.
pub(crate) fn apply_arke_theme(
    surface: ArkeSurface,
    accent: AccentPreset,
    material: WindowMaterial,
    window: Option<&mut Window>,
    cx: &mut App,
) {
    let p = palette_for_arke(surface, accent, material);
    let mode = if p.is_dark {
        ComponentThemeMode::Dark
    } else {
        ComponentThemeMode::Light
    };
    let bg_appearance = window_background_for(material);

    let rem_px = px(16.0);
    if let Some(win) = window {
        Theme::change(mode, Some(win), cx);
        win.set_background_appearance(bg_appearance);
        win.set_rem_size(rem_px);
    } else {
        Theme::change(mode, None, cx);
    }

    if let Some(hwnd) = find_tasks_window_handle() {
        set_window_theme(hwnd, p.is_dark);
    }

    let theme = Theme::global_mut(cx);
    theme.font_family = FONT_UI.into();
    theme.mono_font_family = FONT_MONO.into();
    // gpui-component maps `Theme::font_size` to CSS `1rem` (`Root` calls `window.set_rem_size`),
    // so `16px * ui_zoom` scales standard `gpui-component` controls in lockstep with `theme::px`.
    theme.font_size = rem_px;
    theme.mono_font_size = px(FS_SM);
    theme.radius = px(8.);
    theme.radius_lg = px(12.);
    theme.colors.background = p.paper_solid();
    theme.colors.foreground = p.foreground;
    theme.colors.secondary = p.muted;
    theme.colors.secondary_foreground = p.foreground;
    theme.colors.secondary_hover = p.wash_strong();
    theme.colors.muted = p.muted;
    theme.colors.muted_foreground = p.muted_fg;
    theme.colors.accent = p.wash();
    theme.colors.accent_foreground = p.foreground;
    theme.colors.primary = p.primary;
    theme.colors.primary_foreground = p.primary_fg;
    theme.colors.primary_hover = p.primary_hover();
    theme.colors.primary_active = p.primary_pressed();
    theme.colors.border = p.border;
    theme.colors.input = p.border;
    theme.colors.ring = p.ring;
    theme.colors.popover = p.popover;
    theme.colors.popover_foreground = p.foreground;
    theme.colors.sidebar = p.lists_bg();
    theme.colors.sidebar_foreground = p.foreground;
    theme.colors.sidebar_border = p.border;
    theme.colors.list = p.paper_solid();
    theme.colors.list_hover = p.wash();
    theme.colors.list_active = p.selected;
    theme.colors.list_active_border = p.ring;
    theme.colors.title_bar = p.canvas_solid();
    theme.colors.title_bar_border = gpui::transparent_black();
    theme.colors.danger = p.destructive;
    theme.colors.danger_foreground = NotoPalette::destructive_fg();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_arke_surfaces_and_accents_meet_wcag_aa_contrast() {
        assert!(
            std::mem::size_of::<NotoPalette>() <= 256,
            "NotoPalette size {} exceeded 256 bytes",
            std::mem::size_of::<NotoPalette>()
        );
        for surface in [ArkeSurface::Light, ArkeSurface::DarkGray, ArkeSurface::Dark] {
            for accent in AccentPreset::ALL {
                let p = palette_for_arke(surface, accent, WindowMaterial::Solid);
                let body_ratio = contrast_ratio(p.foreground, p.canvas_solid());
                let muted_ratio = contrast_ratio(p.muted_fg, p.canvas_solid());
                let accent_ratio = contrast_ratio(p.readable_accent, p.canvas_solid());
                let cta_ratio = contrast_ratio(p.primary_fg, p.primary);
                assert!(
                    body_ratio >= 7.0,
                    "{surface:?}/{accent:?} body contrast {body_ratio:.2} < 7.0"
                );
                assert!(
                    muted_ratio >= 4.5,
                    "{surface:?}/{accent:?} muted_fg contrast {muted_ratio:.2} < 4.5"
                );
                assert!(
                    accent_ratio >= 4.5,
                    "{surface:?}/{accent:?} readable_accent contrast {accent_ratio:.2} < 4.5"
                );
                assert!(
                    cta_ratio >= 4.5,
                    "{surface:?}/{accent:?} primary CTA contrast {cta_ratio:.2} < 4.5"
                );
            }
        }
    }
}
