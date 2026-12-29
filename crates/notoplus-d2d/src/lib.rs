//! Clean-room MIT Direct2D + `DirectComposition` + DirectWrite frosted-glass UI engine.

pub mod attachment_badge;
pub mod clock_dial;
pub mod color;
pub mod draw;
pub mod error;
pub mod geom;
pub mod icons;
pub mod spring;
pub mod text_edit;
pub mod ui;
pub mod widgets;

#[cfg(target_os = "windows")]
pub mod backend;

#[cfg(test)]
mod unit_tests;

pub use color::{Color, GlassPalette, accent_for_preset, extract_wallpaper_accent};
pub use draw::{
    ApproxTextMeasurer, DrawCmd, DrawList, FontWeight, TextAlign, TextMeasurer, TextStyle,
};
pub use error::{D2dError, D2dResult};
pub use geom::{Point, Rect, Size};
pub use spring::{Animated, Spring};
pub use text_edit::{ImeComposition, TextBuffer};
pub use ui::{
    CursorKind, Event, FrameOutput, HitSpot, Key, Modifiers, MouseButton, ScrollRegion,
    TextInputGeometry, Ui, UiState, widget_id,
};
