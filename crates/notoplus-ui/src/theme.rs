use gpui::{App, BoxShadow, Hsla, Pixels, Window, point, px, rgb, rgba};
use gpui_component::{Theme, ThemeMode};
use notoplus_domain::models::{Priority, UI_ZOOM_DEFAULT, UI_ZOOM_MAX, UI_ZOOM_MIN};
use std::sync::atomic::{AtomicU32, Ordering};

static ACTIVE_UI_ZOOM_BITS: AtomicU32 = AtomicU32::new(UI_ZOOM_DEFAULT.to_bits());

/// Returns the active desktop UI zoom factor in `[0.5, 2.0]` (default `1.0`).
#[inline]
#[must_use]
pub fn current_ui_zoom() -> f32 {
    let raw = f32::from_bits(ACTIVE_UI_ZOOM_BITS.load(Ordering::Relaxed));
    if raw.is_finite() {
        raw.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX)
    } else {
        UI_ZOOM_DEFAULT
    }
}

/// Updates the active desktop UI zoom factor clamped to `[0.5, 2.0]` and returns the applied value.
pub fn set_ui_zoom(zoom: f32) -> f32 {
    let clamped = if zoom.is_finite() {
        zoom.clamp(UI_ZOOM_MIN, UI_ZOOM_MAX)
    } else {
        UI_ZOOM_DEFAULT
    };
    ACTIVE_UI_ZOOM_BITS.store(clamped.to_bits(), Ordering::Relaxed);
    clamped
}

/// Converts a design-space pixel value into zoom-scaled GPUI `Pixels`.
#[inline]
#[must_use]
pub fn ui_px(value: f32) -> Pixels {
    px(value * current_ui_zoom())
}

pub const FS_XS: f32 = 12.0;
pub const FS_SM: f32 = 14.0;
pub const FS_MD: f32 = 16.0;
pub const FS_LG: f32 = 18.0;
pub const FS_XL: f32 = 20.0;
pub const FS_DISPLAY_XS: f32 = 24.0;
pub const FS_TITLE: f32 = 34.0;

pub const FONT_UI: &str = "Segoe UI";
pub const FONT_SERIF: &str = "Georgia";
pub const FONT_MONO: &str = "Cascadia Mono";

#[derive(Clone, Copy)]
pub struct NotoPalette {
    pub is_dark: bool,
    pub bg: Hsla,
    pub secondary_bg: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub popover: Hsla,
    pub primary: Hsla,
    pub primary_fg: Hsla,
    pub muted: Hsla,
    pub muted_fg: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub ring: Hsla,
    pub title_bar: Hsla,
    pub destructive: Hsla,
}

impl NotoPalette {
    #[must_use]
    pub fn sidebar_bg(self) -> Hsla {
        if self.is_dark {
            rgb(0x0018_181B).into()
        } else {
            self.secondary_bg
        }
    }

    #[must_use]
    pub fn sidebar_fg(self) -> Hsla {
        if self.is_dark {
            rgb(0x00F4_F4F5).into()
        } else {
            rgb(0x003F_3F46).into()
        }
    }

    #[must_use]
    pub fn destructive_fg() -> Hsla {
        rgb(0x00FF_FFFF).into()
    }

    #[must_use]
    pub fn success(self) -> Hsla {
        if self.is_dark {
            rgb(0x0034_D399).into()
        } else {
            rgb(0x0010_B981).into()
        }
    }

    #[must_use]
    pub fn warning(self) -> Hsla {
        if self.is_dark {
            rgb(0x00FA_CC15).into()
        } else {
            rgb(0x00D9_7706).into()
        }
    }

    #[must_use]
    pub fn info(self) -> Hsla {
        if self.is_dark {
            rgb(0x0060_A5FA).into()
        } else {
            rgb(0x0025_63EB).into()
        }
    }

    #[must_use]
    pub fn purple(self) -> Hsla {
        if self.is_dark {
            rgb(0x00A7_8BFA).into()
        } else {
            rgb(0x007C_3AED).into()
        }
    }

    #[must_use]
    pub fn today_bg(self) -> Hsla {
        if self.is_dark {
            rgba(0x3B82_F628).into()
        } else {
            self.selected
        }
    }

    #[must_use]
    pub fn today_fg(self) -> Hsla {
        if self.is_dark {
            rgb(0x0093_C5FD).into()
        } else {
            self.foreground
        }
    }
}

#[must_use]
pub fn palette(is_dark: bool) -> NotoPalette {
    if is_dark {
        NotoPalette {
            is_dark: true,
            bg: rgb(0x000A_0A0A).into(),
            secondary_bg: rgb(0x0018_181B).into(),
            foreground: rgb(0x00FA_FAFA).into(),
            card: rgb(0x000F_0F11).into(),
            popover: rgb(0x001B_1B1E).into(),
            primary: rgb(0x00FA_FAFA).into(),
            primary_fg: rgb(0x000A_0A0A).into(),
            muted: rgb(0x0017_1717).into(),
            muted_fg: rgb(0x00A3_A3A3).into(),
            hover: rgb(0x0027_272A).into(),
            selected: rgb(0x0027_272A).into(),
            border: rgb(0x0027_272A).into(),
            ring: rgb(0x0040_4040).into(),
            title_bar: rgb(0x0026_2626).into(),
            destructive: rgb(0x00EF_4444).into(),
        }
    } else {
        NotoPalette {
            is_dark: false,
            bg: rgb(0x00FF_FFFF).into(),
            secondary_bg: rgb(0x00FA_FAFA).into(),
            foreground: rgb(0x0017_1717).into(),
            card: rgb(0x00FF_FFFF).into(),
            popover: rgb(0x00FF_FFFF).into(),
            primary: rgb(0x000A_0A0A).into(),
            primary_fg: rgb(0x00FF_FFFF).into(),
            muted: rgb(0x00F5_F5F5).into(),
            muted_fg: rgb(0x0073_7373).into(),
            hover: rgb(0x00F4_F4F5).into(),
            selected: rgb(0x00F4_F4F5).into(),
            border: rgb(0x00E5_E7EB).into(),
            ring: rgb(0x00D4_D4D4).into(),
            title_bar: rgb(0x00E5_E5E5).into(),
            destructive: rgb(0x00EF_4444).into(),
        }
    }
}

#[must_use]
pub fn hsla_from_hex(hex: &str) -> Hsla {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6
        && let Ok(val) = u32::from_str_radix(clean, 16)
    {
        return rgb(val).into();
    }
    rgb(0x00F9_7316).into()
}

#[must_use]
pub fn priority_color(priority: Priority, p: NotoPalette) -> Hsla {
    match priority {
        Priority::Urgent => p.purple(),
        Priority::High => p.destructive,
        Priority::Medium => p.warning(),
        Priority::Low => p.success(),
        Priority::None => p.muted_fg,
    }
}

#[must_use]
pub fn shadow_sm(is_dark: bool) -> Vec<BoxShadow> {
    let color: Hsla = if is_dark {
        rgba(0x0000_0048).into()
    } else {
        rgba(0x0000_0012).into()
    };
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(1.)),
        blur_radius: px(3.),
        spread_radius: px(0.),
        inset: false,
    }]
}

#[must_use]
pub fn shadow_md(is_dark: bool) -> Vec<BoxShadow> {
    let color: Hsla = if is_dark {
        rgba(0x0000_0066).into()
    } else {
        rgba(0x0000_001C).into()
    };
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(4.)),
        blur_radius: px(10.),
        spread_radius: px(-1.),
        inset: false,
    }]
}

#[must_use]
pub fn shadow_lg(is_dark: bool) -> Vec<BoxShadow> {
    let color: Hsla = if is_dark {
        rgba(0x0000_0088).into()
    } else {
        rgba(0x0000_0024).into()
    };
    vec![BoxShadow {
        color,
        offset: point(px(0.), px(10.)),
        blur_radius: px(24.),
        spread_radius: px(-4.),
        inset: false,
    }]
}

pub fn apply_notoplus_theme(is_dark: bool, window: Option<&mut Window>, cx: &mut App) {
    let mode = if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, window, cx);

    let p = palette(is_dark);
    let theme = Theme::global_mut(cx);
    theme.font_family = FONT_UI.into();
    theme.mono_font_family = FONT_MONO.into();
    theme.font_size = px(FS_SM);
    theme.colors.background = p.bg;
    theme.colors.foreground = p.foreground;
    theme.colors.muted = p.muted;
    theme.colors.muted_foreground = p.muted_fg;
    theme.colors.popover = p.popover;
    theme.colors.popover_foreground = p.foreground;
    theme.colors.border = p.border;
    theme.colors.input = p.border;
    theme.colors.ring = p.ring;
    theme.colors.primary = p.primary;
    theme.colors.primary_foreground = p.primary_fg;
    theme.colors.sidebar = p.sidebar_bg();
    theme.colors.sidebar_foreground = p.sidebar_fg();
    theme.colors.sidebar_border = p.border;
    theme.colors.sidebar_accent = p.selected;
    theme.colors.sidebar_accent_foreground = p.foreground;
    theme.colors.title_bar = p.title_bar;
    theme.colors.title_bar_border = p.title_bar;
    theme.colors.tab_bar = p.title_bar;
    theme.colors.tab = p.title_bar;
    theme.colors.tab_active = p.secondary_bg;
    theme.colors.tab_active_foreground = p.foreground;
    theme.colors.tab_foreground = p.muted_fg;
}
