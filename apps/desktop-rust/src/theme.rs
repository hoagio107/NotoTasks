use gpui::{App, Hsla, Window, px, rgb};
use gpui_component::{Theme, ThemeMode};

pub(crate) const FS_XS: f32 = 12.0;
pub(crate) const FS_SM: f32 = 14.0;
pub(crate) const FS_MD: f32 = 16.0;
pub(crate) const FS_LG: f32 = 18.0;

#[derive(Clone, Copy)]
pub(crate) struct NotoPalette {
    pub(crate) bg: Hsla,
    pub(crate) foreground: Hsla,
    pub(crate) card: Hsla,
    pub(crate) popover: Hsla,
    pub(crate) primary: Hsla,
    pub(crate) primary_fg: Hsla,
    pub(crate) muted: Hsla,
    pub(crate) muted_fg: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) selected: Hsla,
    pub(crate) border: Hsla,
    pub(crate) ring: Hsla,
    pub(crate) title_bar: Hsla,
}

#[must_use]
pub(crate) fn palette(is_dark: bool) -> NotoPalette {
    if is_dark {
        NotoPalette {
            bg: rgb(0x000A_0A0A).into(),
            foreground: rgb(0x00FA_FAFA).into(),
            card: rgb(0x0011_1113).into(),
            popover: rgb(0x001B_1B1E).into(),
            primary: rgb(0x00FA_FAFA).into(),
            primary_fg: rgb(0x000A_0A0A).into(),
            muted: rgb(0x0017_1717).into(),
            muted_fg: rgb(0x00A3_A3A3).into(),
            hover: rgb(0x0022_2225).into(),
            selected: rgb(0x0026_2626).into(),
            border: rgb(0x0026_2626).into(),
            ring: rgb(0x0040_4040).into(),
            title_bar: rgb(0x0014_1416).into(),
        }
    } else {
        NotoPalette {
            bg: rgb(0x00FF_FFFF).into(),
            foreground: rgb(0x0017_1717).into(),
            card: rgb(0x00FF_FFFF).into(),
            popover: rgb(0x00FF_FFFF).into(),
            primary: rgb(0x000A_0A0A).into(),
            primary_fg: rgb(0x00FF_FFFF).into(),
            muted: rgb(0x00F5_F5F5).into(),
            muted_fg: rgb(0x0073_7373).into(),
            hover: rgb(0x00F0_F0F0).into(),
            selected: rgb(0x00EB_EBEB).into(),
            border: rgb(0x00E5_E5E5).into(),
            ring: rgb(0x00D4_D4D4).into(),
            title_bar: rgb(0x00E5_E5E5).into(),
        }
    }
}

pub(crate) fn apply_notoplus_theme(is_dark: bool, window: Option<&mut Window>, cx: &mut App) {
    let mode = if is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, window, cx);

    let p = palette(is_dark);
    let theme = Theme::global_mut(cx);
    theme.font_family = "Segoe UI".into();
    theme.mono_font_family = "Consolas".into();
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
    theme.colors.sidebar = p.muted;
    theme.colors.sidebar_foreground = p.foreground;
    theme.colors.sidebar_border = p.border;
    theme.colors.sidebar_accent = p.selected;
    theme.colors.sidebar_accent_foreground = p.foreground;
    theme.colors.title_bar = p.title_bar;
    theme.colors.title_bar_border = p.border;
    theme.colors.tab_bar = p.title_bar;
    theme.colors.tab = p.title_bar;
    theme.colors.tab_active = p.bg;
    theme.colors.tab_active_foreground = p.foreground;
    theme.colors.tab_foreground = p.muted_fg;
}
