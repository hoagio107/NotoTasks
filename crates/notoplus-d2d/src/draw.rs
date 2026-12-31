//! Backend-agnostic batched 2D draw list and text measurement trait.

use crate::color::Color;
use crate::geom::{Point, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontWeight {
    #[default]
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl FontWeight {
    #[must_use]
    pub const fn to_dwrite_u32(self) -> u32 {
        match self {
            Self::Regular => 400,
            Self::Medium => 500,
            Self::SemiBold => 600,
            Self::Bold => 700,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub size: f32,
    pub weight: FontWeight,
    pub color: Color,
    pub align: TextAlign,
    pub tabular: bool,
    pub wrap: bool,
    pub strikethrough: bool,
}

impl TextStyle {
    #[must_use]
    pub const fn new(size: f32, weight: FontWeight, color: Color) -> Self {
        Self {
            size,
            weight,
            color,
            align: TextAlign::Left,
            tabular: false,
            wrap: false,
            strikethrough: false,
        }
    }

    #[must_use]
    pub const fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    #[must_use]
    pub const fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }

    #[must_use]
    pub const fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    #[must_use]
    pub const fn strike(mut self, on: bool) -> Self {
        self.strikethrough = on;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DrawCmd {
    FillRect {
        rect: Rect,
        radius: f32,
        color: Color,
    },
    StrokeRect {
        rect: Rect,
        radius: f32,
        width: f32,
        color: Color,
    },
    FillLinearGradient {
        rect: Rect,
        radius: f32,
        top: Color,
        bottom: Color,
    },
    StrokeLinearGradient {
        rect: Rect,
        radius: f32,
        width: f32,
        top: Color,
        bottom: Color,
    },
    Shadow {
        rect: Rect,
        radius: f32,
        spread: f32,
        offset_y: f32,
        color: Color,
    },
    Line {
        a: Point,
        b: Point,
        width: f32,
        color: Color,
    },
    Circle {
        center: Point,
        radius: f32,
        fill: Option<Color>,
        stroke: Option<(f32, Color)>,
    },
    Ellipse {
        center: Point,
        rx: f32,
        ry: f32,
        angle_deg: f32,
        fill: Color,
    },
    WallpaperBackdrop {
        rect: Rect,
        radius: f32,
    },
    RingArc {
        center: Point,
        radius: f32,
        stroke: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Color,
        track: Option<Color>,
        track_sweep_deg: f32,
    },
    Text {
        rect: Rect,
        text: String,
        style: TextStyle,
    },
    Icon {
        rect: Rect,
        glyph: String,
        size: f32,
        color: Color,
    },
    ImageFile {
        rect: Rect,
        radius: f32,
        path: String,
    },
    PushClip {
        rect: Rect,
        radius: f32,
    },
    PopClip,
}

#[derive(Debug, Default, Clone)]
pub struct DrawList {
    cmds: Vec<DrawCmd>,
}

impl DrawList {
    #[must_use]
    pub const fn new() -> Self {
        Self { cmds: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.cmds.clear();
    }

    #[must_use]
    pub fn commands(&self) -> &[DrawCmd] {
        &self.cmds
    }

    pub fn fill_rect(&mut self, rect: Rect, radius: f32, color: Color) {
        if !rect.is_empty() && color.a > 0.001 {
            self.cmds.push(DrawCmd::FillRect {
                rect,
                radius: radius.max(0.0),
                color,
            });
        }
    }

    pub fn stroke_rect(&mut self, rect: Rect, radius: f32, width: f32, color: Color) {
        if !rect.is_empty() && width > 0.0 && color.a > 0.001 {
            self.cmds.push(DrawCmd::StrokeRect {
                rect,
                radius: radius.max(0.0),
                width,
                color,
            });
        }
    }

    pub fn fill_gradient(&mut self, rect: Rect, radius: f32, top: Color, bottom: Color) {
        if !rect.is_empty() {
            self.cmds.push(DrawCmd::FillLinearGradient {
                rect,
                radius: radius.max(0.0),
                top,
                bottom,
            });
        }
    }

    pub fn stroke_gradient(
        &mut self,
        rect: Rect,
        radius: f32,
        width: f32,
        top: Color,
        bottom: Color,
    ) {
        if !rect.is_empty() && width > 0.0 && (top.a > 0.001 || bottom.a > 0.001) {
            self.cmds.push(DrawCmd::StrokeLinearGradient {
                rect,
                radius: radius.max(0.0),
                width,
                top,
                bottom,
            });
        }
    }

    pub fn shadow(&mut self, rect: Rect, radius: f32, spread: f32, offset_y: f32, color: Color) {
        if !rect.is_empty() && color.a > 0.001 {
            self.cmds.push(DrawCmd::Shadow {
                rect,
                radius: radius.max(0.0),
                spread: spread.max(0.0),
                offset_y,
                color,
            });
        }
    }

    pub fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        if width > 0.0 && color.a > 0.001 {
            self.cmds.push(DrawCmd::Line { a, b, width, color });
        }
    }

    pub fn circle(
        &mut self,
        center: Point,
        radius: f32,
        fill: Option<Color>,
        stroke: Option<(f32, Color)>,
    ) {
        if radius > 0.0 {
            self.cmds.push(DrawCmd::Circle {
                center,
                radius,
                fill,
                stroke,
            });
        }
    }

    pub fn ellipse(&mut self, center: Point, rx: f32, ry: f32, angle_deg: f32, fill: Color) {
        if rx > 0.0 && ry > 0.0 && fill.a > 0.001 {
            self.cmds.push(DrawCmd::Ellipse {
                center,
                rx,
                ry,
                angle_deg,
                fill,
            });
        }
    }

    pub fn wallpaper_backdrop(&mut self, rect: Rect, radius: f32) {
        if !rect.is_empty() {
            self.cmds.push(DrawCmd::WallpaperBackdrop {
                rect,
                radius: radius.max(0.0),
            });
        }
    }

    pub fn ring_arc(
        &mut self,
        center: Point,
        radius: f32,
        stroke: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Color,
        track: Option<Color>,
    ) {
        self.ring_arc_with_track_sweep(
            center, radius, stroke, start_deg, sweep_deg, color, track, 359.5,
        );
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Circular arc primitive specifies geometry, angles, foreground color, and track arc"
    )]
    pub fn ring_arc_with_track_sweep(
        &mut self,
        center: Point,
        radius: f32,
        stroke: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Color,
        track: Option<Color>,
        track_sweep_deg: f32,
    ) {
        if radius > 0.0 && stroke > 0.0 {
            self.cmds.push(DrawCmd::RingArc {
                center,
                radius,
                stroke,
                start_deg,
                sweep_deg,
                color,
                track,
                track_sweep_deg,
            });
        }
    }

    pub fn text(&mut self, rect: Rect, text: impl Into<String>, style: TextStyle) {
        let text = text.into();
        if !rect.is_empty() && !text.is_empty() && style.color.a > 0.001 {
            self.cmds.push(DrawCmd::Text { rect, text, style });
        }
    }

    pub fn icon(&mut self, rect: Rect, glyph: &str, size: f32, color: Color) {
        if !rect.is_empty() && !glyph.is_empty() && color.a > 0.001 {
            self.cmds.push(DrawCmd::Icon {
                rect,
                glyph: glyph.to_string(),
                size,
                color,
            });
        }
    }

    pub fn image_file(&mut self, rect: Rect, radius: f32, path: impl Into<String>) {
        let path = path.into();
        if !rect.is_empty() && !path.is_empty() {
            self.cmds.push(DrawCmd::ImageFile {
                rect,
                radius: radius.max(0.0),
                path,
            });
        }
    }

    pub fn push_clip(&mut self, rect: Rect, radius: f32) {
        self.cmds.push(DrawCmd::PushClip {
            rect,
            radius: radius.max(0.0),
        });
    }

    pub fn pop_clip(&mut self) {
        self.cmds.push(DrawCmd::PopClip);
    }
}

/// Abstracts DirectWrite text measurement so pure layout and widget code is 100% unit-testable.
pub trait TextMeasurer {
    fn measure_width(&self, text: &str, size: f32, weight: FontWeight, tabular: bool) -> f32;
}

/// Deterministic approximate text measurer used in pure unit tests and headless checks.
#[derive(Debug, Default, Clone, Copy)]
pub struct ApproxTextMeasurer;

impl TextMeasurer for ApproxTextMeasurer {
    fn measure_width(&self, text: &str, size: f32, weight: FontWeight, _tabular: bool) -> f32 {
        let factor = match weight {
            FontWeight::Regular => 0.54,
            FontWeight::Medium => 0.56,
            FontWeight::SemiBold => 0.58,
            FontWeight::Bold => 0.60,
        };
        let chars = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        #[expect(
            clippy::cast_precision_loss,
            reason = "Text character counts in UI labels are well below 2^24"
        )]
        {
            (chars as f32) * size * factor
        }
    }
}
