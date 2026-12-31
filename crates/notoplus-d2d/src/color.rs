//! Wallpaper accent extraction, sRGB color math, and WCAG-verified frosted-glass palettes.

use notoplus_domain::models::{
    AccentPreset, DarkShade, GLASS_TINT_DEFAULT, GLASS_TINT_MAX, GLASS_TINT_MIN, GlassMode,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl Color {
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    #[must_use]
    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            r: clamp01(r),
            g: clamp01(g),
            b: clamp01(b),
            a: clamp01(a),
        }
    }

    #[must_use]
    pub fn rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            1.0,
        )
    }

    #[must_use]
    pub fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self::rgba(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        )
    }

    /// Parses `#RRGGBB` or `#RRGGBBAA` safely (returns `None` on malformed or non-ASCII input).
    #[must_use]
    pub fn from_hex(hex: &str) -> Option<Self> {
        let trimmed = hex.trim().strip_prefix('#').unwrap_or_else(|| hex.trim());
        if !trimmed.is_ascii() {
            return None;
        }
        match trimmed.len() {
            6 => {
                let red = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
                let green = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
                let blue = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
                Some(Self::rgb_u8(red, green, blue))
            }
            8 => {
                let red = u8::from_str_radix(&trimmed[0..2], 16).ok()?;
                let green = u8::from_str_radix(&trimmed[2..4], 16).ok()?;
                let blue = u8::from_str_radix(&trimmed[4..6], 16).ok()?;
                let alpha = u8::from_str_radix(&trimmed[6..8], 16).ok()?;
                Some(Self::rgba_u8(red, green, blue, alpha))
            }
            _ => None,
        }
    }

    #[must_use]
    pub fn alpha(self, a: f32) -> Self {
        Self {
            a: clamp01(a),
            ..self
        }
    }

    #[must_use]
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = clamp01(t);
        let inv = 1.0 - t;
        Self::rgba(
            self.r * inv + other.r * t,
            self.g * inv + other.g * t,
            self.b * inv + other.b * t,
            self.a * inv + other.a * t,
        )
    }

    /// Alpha-composites `self` (foreground) over `bg` (assumed opaque background).
    #[must_use]
    pub fn over(self, bg: Self) -> Self {
        let a = clamp01(self.a);
        let inv = 1.0 - a;
        Self::rgba(
            self.r * a + bg.r * inv,
            self.g * a + bg.g * inv,
            self.b * a + bg.b * inv,
            1.0,
        )
    }

    /// Converts sRGB to `(hue_deg [0..360), saturation [0..1], lightness [0..1])`.
    #[must_use]
    pub fn to_hsl(self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let l = f32::midpoint(max, min);
        let d = max - min;
        if d <= 1e-5 {
            return (0.0, 0.0, l);
        }
        let s = if l > 0.5 {
            d / (2.0 - max - min).max(1e-5)
        } else {
            d / (max + min).max(1e-5)
        };
        let mut h = if (max - self.r).abs() <= 1e-5 {
            (self.g - self.b) / d + if self.g < self.b { 6.0 } else { 0.0 }
        } else if (max - self.g).abs() <= 1e-5 {
            (self.b - self.r) / d + 2.0
        } else {
            (self.r - self.g) / d + 4.0
        };
        h = (h * 60.0).rem_euclid(360.0);
        (h, clamp01(s), clamp01(l))
    }

    /// Converts `(hue_deg, saturation, lightness)` into opaque sRGB.
    #[must_use]
    pub fn from_hsl(h_deg: f32, sat: f32, luma: f32) -> Self {
        let hue = if h_deg.is_finite() {
            h_deg.rem_euclid(360.0)
        } else {
            0.0
        };
        let sat = clamp01(sat);
        let luma = clamp01(luma);
        if sat <= 1e-5 {
            return Self::rgba(luma, luma, luma, 1.0);
        }
        let hi = if luma < 0.5 {
            luma * (1.0 + sat)
        } else {
            luma + sat - luma * sat
        };
        let lo = 2.0 * luma - hi;
        let hk = hue / 360.0;
        let red = hue_to_rgb(lo, hi, hk + 1.0 / 3.0);
        let green = hue_to_rgb(lo, hi, hk);
        let blue = hue_to_rgb(lo, hi, hk - 1.0 / 3.0);
        Self::rgba(red, green, blue, 1.0)
    }

    /// WCAG 2.1 relative luminance (`[0.0, 1.0]`).
    #[must_use]
    pub fn relative_luminance(self) -> f32 {
        let lin = |c: f32| {
            let c = clamp01(c);
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG 2.1 contrast ratio (`[1.0, 21.0]`).
    #[must_use]
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
}

fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        p + (q - p) * 6.0 * t
    } else if t < 0.5 {
        q
    } else if t < 2.0 / 3.0 {
        p + (q - p) * (2.0 / 3.0 - t) * 6.0
    } else {
        p
    }
}

/// Maps existing `AccentPreset` values to canonical brand sRGB seeds.
#[must_use]
pub fn accent_for_preset(preset: AccentPreset) -> Color {
    match preset {
        AccentPreset::Blue => Color::rgb_u8(71, 114, 250),
        AccentPreset::Orange => Color::rgb_u8(234, 88, 12),
        AccentPreset::Indigo => Color::rgb_u8(99, 102, 241),
        AccentPreset::Purple => Color::rgb_u8(147, 51, 234),
        AccentPreset::Pink => Color::rgb_u8(219, 39, 119),
        AccentPreset::Red => Color::rgb_u8(220, 38, 38),
        AccentPreset::Amber => Color::rgb_u8(217, 119, 6),
        AccentPreset::Green => Color::rgb_u8(22, 163, 74),
        AccentPreset::Teal => Color::rgb_u8(13, 148, 136),
        AccentPreset::Graphite => Color::rgb_u8(100, 116, 139),
    }
}

/// Extracts a vibrant dominant accent color from an RGBA8 wallpaper sample via 36-bin hue
/// quantization weighted by chroma & mid-luminance. Returns `None` on empty/achromatic images.
#[must_use]
pub fn extract_wallpaper_accent(rgba: &[u8]) -> Option<Color> {
    const BINS: usize = 36;
    if rgba.len() < 4 {
        return None;
    }
    let mut weights = [0.0_f64; BINS];
    let mut sum_sin = [0.0_f64; BINS];
    let mut sum_cos = [0.0_f64; BINS];
    let mut sum_sat = [0.0_f64; BINS];

    for px in rgba.as_chunks::<4>().0 {
        if px[3] < 32 {
            continue;
        }
        let col = Color::rgb_u8(px[0], px[1], px[2]);
        let (h, s, l) = col.to_hsl();
        if s < 0.16 || !(0.12..=0.88).contains(&l) {
            continue;
        }
        let mid_luma_bonus = 1.0 - ((l - 0.5).abs() * 1.4).min(0.8);
        let w = f64::from(s * s * mid_luma_bonus);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Hue in [0, 360) divided by 10 maps strictly into 0..36"
        )]
        let bin = ((h / 10.0).floor() as usize).min(BINS - 1);
        let rad = f64::from(h).to_radians();
        weights[bin] += w;
        sum_sin[bin] += rad.sin() * w;
        sum_cos[bin] += rad.cos() * w;
        sum_sat[bin] += f64::from(s) * w;
    }

    let (best_bin, &best_w) = weights
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))?;
    if best_w <= 1e-4 {
        return None;
    }
    let avg_rad = sum_sin[best_bin].atan2(sum_cos[best_bin]);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Hue angle in degrees fits cleanly in f32"
    )]
    let hue = (avg_rad.to_degrees() as f32).rem_euclid(360.0);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Average saturation in [0, 1] fits cleanly in f32"
    )]
    let sat = ((sum_sat[best_bin] / best_w) as f32).clamp(0.42, 0.78);
    Some(Color::from_hsl(hue, sat, 0.54))
}

/// Complete Smooth-aligned 4-tier frosted-glass color token set with guaranteed WCAG AA contrast,
/// including dedicated Fern 4-column surface tokens (`rail_bg`, `lists_bg`, `detail_bg`, `hairline`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassPalette {
    pub is_dark: bool,
    pub solid: Color,
    pub tint_top: Color,
    pub tint_bottom: Color,
    pub sidebar_tint: Color,
    pub rail_bg: Color,
    pub rail_icon: Color,
    pub rail_icon_muted: Color,
    pub rail_active_bg: Color,
    pub lists_bg: Color,
    pub lists_active_bg: Color,
    pub detail_bg: Color,
    pub hairline: Color,
    pub card: Color,
    pub card_hover: Color,
    pub track: Color,
    pub well: Color,
    pub raised: Color,
    pub popover: Color,
    pub popover_uses_wallpaper: bool,
    pub glow: Color,
    pub line: Color,
    pub rim: Color,
    pub rim_bottom: Color,
    pub text: Color,
    pub dim: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub on_accent: Color,
    pub urgent: Color,
    pub high: Color,
    pub medium: Color,
    pub low: Color,
    pub none_prio: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub info: Color,
}

fn pick_on_accent(accent: Color) -> (Color, Color) {
    let light_ink = Color::rgb_u8(250, 251, 255);
    let dark_ink = Color::rgb_u8(12, 14, 20);
    let c_light = accent.contrast_ratio(light_ink);
    let c_dark = accent.contrast_ratio(dark_ink);
    if c_light >= 4.5 && c_light >= c_dark {
        return (accent, light_ink);
    }
    if c_dark >= 4.5 {
        return (accent, dark_ink);
    }
    // Mid-luminance accent where neither ink clears 4.5:1: nudge lightness slightly so ink clears >= 4.5:1.
    let (h, s, mut l) = accent.to_hsl();
    let target_dark = c_dark > c_light;
    let ink = if target_dark { dark_ink } else { light_ink };
    for _ in 0..24 {
        let candidate = Color::from_hsl(h, s, l);
        if candidate.contrast_ratio(ink) >= 4.7 {
            return (candidate, ink);
        }
        l = if target_dark {
            (l + 0.03).min(0.92)
        } else {
            (l - 0.03).max(0.16)
        };
    }
    (Color::from_hsl(h, s, l), ink)
}

fn ensure_badge_contrast(fg: Color, card_bg: Color, min_ratio: f32, is_dark_bg: bool) -> Color {
    let meets = |c: Color| {
        let chip_bg = c.alpha(0.16).over(card_bg);
        c.contrast_ratio(card_bg) >= min_ratio && c.contrast_ratio(chip_bg) >= 4.5
    };
    if meets(fg) {
        return fg;
    }
    let (h, s, mut l) = fg.to_hsl();
    for _ in 0..32 {
        let cand = Color::from_hsl(h, s, l);
        if meets(cand) {
            return cand;
        }
        l = if is_dark_bg {
            (l + 0.025).min(0.96)
        } else {
            (l - 0.025).max(0.06)
        };
    }
    Color::from_hsl(h, s, l)
}

fn ensure_contrast_against(fg: Color, bg: Color, min_ratio: f32, is_dark_bg: bool) -> Color {
    if fg.contrast_ratio(bg) >= min_ratio {
        return fg;
    }
    let (h, s, mut l) = fg.to_hsl();
    for _ in 0..28 {
        let cand = Color::from_hsl(h, s, l);
        if cand.contrast_ratio(bg) >= min_ratio {
            return cand;
        }
        l = if is_dark_bg {
            (l + 0.03).min(0.95)
        } else {
            (l - 0.03).max(0.08)
        };
    }
    Color::from_hsl(h, s, l)
}

impl GlassPalette {
    /// Adjusts an arbitrary user-supplied color (project, tag, habit hex) so it meets
    /// `>= 4.5:1` WCAG AA contrast inside a tinted `badge_chip` in both Light and Dark themes.
    #[must_use]
    pub fn badge_tint(&self, raw: Color) -> Color {
        let card_eff = self.card.over(self.solid);
        ensure_badge_contrast(raw, card_eff, 4.8, self.is_dark)
    }

    #[must_use]
    pub fn build(is_dark: bool, seed_accent: Color, glass_tint: f32) -> Self {
        Self::build_with_shade(is_dark, seed_accent, glass_tint, DarkShade::Gray)
    }

    #[must_use]
    pub fn build_with_shade(
        is_dark: bool,
        seed_accent: Color,
        glass_tint: f32,
        dark_shade: DarkShade,
    ) -> Self {
        Self::build_with_mode(
            is_dark,
            seed_accent,
            glass_tint,
            dark_shade,
            GlassMode::Live,
            false,
        )
    }

    /// Builds a frosted-glass palette whose elevated `popover` surfaces strictly follow the
    /// active `glass_mode` (`Solid` = 100% opaque elevated, `Wallpaper` / wallpaper-fallback =
    /// translucent frosted tint over screen-aligned blurred wallpaper, `Live` = harmonized glass).
    #[must_use]
    pub fn build_with_mode(
        is_dark: bool,
        seed_accent: Color,
        glass_tint: f32,
        dark_shade: DarkShade,
        glass_mode: GlassMode,
        uses_wallpaper_backdrop: bool,
    ) -> Self {
        let tint_alpha = if glass_tint.is_finite() {
            glass_tint.clamp(GLASS_TINT_MIN, GLASS_TINT_MAX)
        } else {
            GLASS_TINT_DEFAULT
        };
        let (h, s, _) = seed_accent.to_hsl();
        let tuned_sat = if s < 0.08 {
            0.08
        } else if is_dark {
            s.clamp(0.45, 0.82)
        } else {
            s.clamp(0.48, 0.85)
        };
        let tuned_accent = if is_dark {
            Color::from_hsl(h, tuned_sat, 0.68)
        } else {
            Color::from_hsl(h, tuned_sat, 0.44)
        };
        let (accent, on_accent) = pick_on_accent(tuned_accent);
        if is_dark {
            Self::build_dark(
                h,
                tuned_sat,
                tint_alpha,
                accent,
                on_accent,
                dark_shade,
                glass_mode,
                uses_wallpaper_backdrop,
            )
        } else {
            Self::build_light(
                h,
                tuned_sat,
                tint_alpha,
                accent,
                on_accent,
                glass_mode,
                uses_wallpaper_backdrop,
            )
        }
    }

    fn build_dark(
        h: f32,
        tuned_sat: f32,
        tint_alpha: f32,
        accent: Color,
        on_accent: Color,
        dark_shade: DarkShade,
        glass_mode: GlassMode,
        uses_wallpaper_backdrop: bool,
    ) -> Self {
        let is_obsidian = dark_shade == DarkShade::Dark;
        let base_l = if is_obsidian { 0.045 } else { 0.095 };
        let sat_mul = if is_obsidian { 0.14 } else { 0.22 };
        let base_dark = Color::from_hsl(h, (tuned_sat * sat_mul).min(0.18), base_l);
        let solid = base_dark;
        let tint_top = base_dark.mix(accent, 0.06).alpha(tint_alpha);
        let tint_bottom = Color::from_hsl(
            h,
            (tuned_sat * 0.14).min(0.14),
            if is_obsidian { 0.032 } else { 0.072 },
        )
        .alpha((tint_alpha + 0.06).min(0.92));
        let sidebar_tint = Color::from_hsl(
            h,
            (tuned_sat * 0.14).min(0.12),
            if is_obsidian { 0.028 } else { 0.062 },
        )
        .alpha(0.32);
        // Column surface tints sit over the root glass canvas without double-stacking opacity.
        let rail_solid = Color::from_hsl(
            h,
            (tuned_sat * 0.20).min(0.20),
            if is_obsidian { 0.022 } else { 0.054 },
        );
        let rail_bg = rail_solid.alpha(0.38);
        let lists_bg = Color::from_hsl(
            h,
            (tuned_sat * 0.16).min(0.14),
            if is_obsidian { 0.036 } else { 0.076 },
        )
        .alpha(0.24);
        let detail_bg = Color::from_hsl(
            h,
            (tuned_sat * 0.15).min(0.13),
            if is_obsidian { 0.040 } else { 0.082 },
        )
        .alpha(0.28);
        let card = Color::rgba(1.0, 1.0, 1.0, 0.065);
        let card_eff = card.over(solid);
        Self {
            is_dark: true,
            solid,
            tint_top,
            tint_bottom,
            sidebar_tint,
            rail_bg,
            rail_icon: ensure_contrast_against(Color::rgb_u8(244, 246, 252), rail_solid, 7.0, true),
            rail_icon_muted: ensure_contrast_against(
                Color::rgb_u8(152, 160, 178),
                rail_solid,
                4.6,
                true,
            ),
            rail_active_bg: accent.alpha(0.24),
            lists_bg,
            lists_active_bg: accent.alpha(0.20),
            detail_bg,
            hairline: Color::rgba(1.0, 1.0, 1.0, 0.085),
            card,
            card_hover: Color::rgba(1.0, 1.0, 1.0, 0.105),
            track: Color::rgba(1.0, 1.0, 1.0, 0.11),
            well: Color::rgba(0.0, 0.0, 0.0, 0.28),
            raised: Color::rgba(1.0, 1.0, 1.0, 0.14),
            popover: match glass_mode {
                GlassMode::Solid => base_dark.mix(Color::WHITE, 0.065).alpha(1.0),
                GlassMode::Wallpaper => {
                    let pop_a = (tint_alpha * 0.86).clamp(0.48, 0.84);
                    base_dark
                        .mix(accent, 0.10)
                        .mix(Color::WHITE, 0.055)
                        .alpha(pop_a)
                }
                GlassMode::Live => {
                    let pop_a = if uses_wallpaper_backdrop {
                        (tint_alpha * 0.86).clamp(0.48, 0.84)
                    } else {
                        (tint_alpha + 0.14).clamp(0.74, 0.90)
                    };
                    base_dark
                        .mix(accent, 0.09)
                        .mix(Color::WHITE, 0.055)
                        .alpha(pop_a)
                }
            },
            popover_uses_wallpaper: uses_wallpaper_backdrop && glass_mode != GlassMode::Solid,
            glow: Color::rgba(1.0, 1.0, 1.0, 0.09),
            line: Color::rgba(1.0, 1.0, 1.0, 0.10),
            rim: Color::rgba(1.0, 1.0, 1.0, 0.16),
            rim_bottom: Color::rgba(1.0, 1.0, 1.0, 0.048),
            text: ensure_contrast_against(Color::rgb_u8(244, 245, 250), solid, 7.0, true),
            dim: ensure_contrast_against(Color::rgb_u8(174, 179, 194), solid, 4.8, true),
            muted: ensure_contrast_against(Color::rgb_u8(146, 152, 168), solid, 4.5, true),
            accent,
            accent_soft: accent.alpha(0.20),
            on_accent,
            urgent: ensure_badge_contrast(Color::rgb_u8(248, 113, 113), card_eff, 4.8, true),
            high: ensure_badge_contrast(Color::rgb_u8(251, 146, 60), card_eff, 4.8, true),
            medium: ensure_badge_contrast(Color::rgb_u8(251, 191, 36), card_eff, 4.8, true),
            low: ensure_badge_contrast(Color::rgb_u8(96, 165, 250), card_eff, 4.8, true),
            none_prio: ensure_badge_contrast(Color::rgb_u8(156, 163, 175), card_eff, 4.6, true),
            success: ensure_badge_contrast(Color::rgb_u8(52, 211, 153), card_eff, 4.8, true),
            warning: ensure_badge_contrast(Color::rgb_u8(251, 191, 36), card_eff, 4.8, true),
            danger: ensure_badge_contrast(Color::rgb_u8(248, 113, 113), card_eff, 4.8, true),
            info: ensure_badge_contrast(Color::rgb_u8(96, 165, 250), card_eff, 4.8, true),
        }
    }

    fn build_light(
        h: f32,
        tuned_sat: f32,
        tint_alpha: f32,
        accent: Color,
        on_accent: Color,
        glass_mode: GlassMode,
        uses_wallpaper_backdrop: bool,
    ) -> Self {
        let base_light = Color::from_hsl(h, (tuned_sat * 0.20).min(0.16), 0.955);
        let solid = base_light;
        let tint_top = base_light.mix(accent, 0.04).alpha(tint_alpha);
        let tint_bottom = Color::from_hsl(h, (tuned_sat * 0.14).min(0.12), 0.935)
            .alpha((tint_alpha + 0.06).min(0.92));
        let sidebar_tint = Color::from_hsl(h, (tuned_sat * 0.16).min(0.14), 0.915).alpha(0.32);
        // Column surface tints sit over the root glass canvas without double-stacking opacity.
        let rail_solid = Color::from_hsl(h, (tuned_sat * 0.24).min(0.22), 0.895);
        let rail_bg = rail_solid.alpha(0.40);
        let lists_bg = Color::from_hsl(h, (tuned_sat * 0.16).min(0.14), 0.930).alpha(0.26);
        let detail_bg = Color::from_hsl(h, (tuned_sat * 0.12).min(0.10), 0.965).alpha(0.30);
        let card = Color::rgba(1.0, 1.0, 1.0, 0.72);
        let card_eff = card.over(solid);
        Self {
            is_dark: false,
            solid,
            tint_top,
            tint_bottom,
            sidebar_tint,
            rail_bg,
            rail_icon: ensure_contrast_against(accent, rail_solid, 4.5, false),
            rail_icon_muted: ensure_contrast_against(
                Color::rgb_u8(74, 83, 102),
                rail_solid,
                4.6,
                false,
            ),
            rail_active_bg: accent.alpha(0.16),
            lists_bg,
            lists_active_bg: accent.alpha(0.14),
            detail_bg,
            hairline: Color::rgba(0.05, 0.07, 0.14, 0.09),
            card,
            card_hover: Color::rgba(1.0, 1.0, 1.0, 0.90),
            track: Color::rgba(0.05, 0.07, 0.14, 0.10),
            well: Color::rgba(0.05, 0.07, 0.14, 0.065),
            raised: Color::rgba(1.0, 1.0, 1.0, 0.94),
            popover: match glass_mode {
                GlassMode::Solid => Color::rgba(0.992, 0.994, 1.0, 1.0),
                GlassMode::Wallpaper => {
                    let pop_a = (tint_alpha * 0.90 + 0.20).clamp(0.80, 0.93);
                    base_light.mix(Color::WHITE, 0.48).alpha(pop_a)
                }
                GlassMode::Live => {
                    let pop_a = if uses_wallpaper_backdrop {
                        (tint_alpha * 0.90 + 0.20).clamp(0.80, 0.93)
                    } else {
                        (tint_alpha + 0.18).clamp(0.84, 0.95)
                    };
                    base_light.mix(Color::WHITE, 0.46).alpha(pop_a)
                }
            },
            popover_uses_wallpaper: uses_wallpaper_backdrop && glass_mode != GlassMode::Solid,
            glow: Color::rgba(0.05, 0.07, 0.14, 0.06),
            line: Color::rgba(0.05, 0.07, 0.14, 0.11),
            rim: Color::rgba(1.0, 1.0, 1.0, 0.70),
            rim_bottom: Color::rgba(1.0, 1.0, 1.0, 0.21),
            text: ensure_contrast_against(Color::rgb_u8(19, 23, 34), solid, 7.0, false),
            dim: ensure_contrast_against(Color::rgb_u8(71, 80, 99), solid, 4.8, false),
            muted: ensure_contrast_against(Color::rgb_u8(88, 97, 116), solid, 4.5, false),
            accent,
            accent_soft: accent.alpha(0.14),
            on_accent,
            urgent: ensure_badge_contrast(Color::rgb_u8(185, 28, 28), card_eff, 4.8, false),
            high: ensure_badge_contrast(Color::rgb_u8(194, 65, 12), card_eff, 4.8, false),
            medium: ensure_badge_contrast(Color::rgb_u8(161, 98, 7), card_eff, 4.8, false),
            low: ensure_badge_contrast(Color::rgb_u8(29, 78, 216), card_eff, 4.8, false),
            none_prio: ensure_badge_contrast(Color::rgb_u8(71, 85, 105), card_eff, 4.6, false),
            success: ensure_badge_contrast(Color::rgb_u8(4, 120, 87), card_eff, 4.8, false),
            warning: ensure_badge_contrast(Color::rgb_u8(161, 98, 7), card_eff, 4.8, false),
            danger: ensure_badge_contrast(Color::rgb_u8(185, 28, 28), card_eff, 4.8, false),
            info: ensure_badge_contrast(Color::rgb_u8(29, 78, 216), card_eff, 4.8, false),
        }
    }
}
