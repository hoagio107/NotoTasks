//! Immediate-mode UI hit tree, interaction events, scroll persistence, and spring registry.

use crate::color::{Color, GlassPalette};
use crate::draw::{DrawList, FontWeight, TextMeasurer};
use crate::geom::{Point, Rect};
use crate::spring::{Animated, Spring};
use notoplus_domain::models::MotionMode;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Standard four keyboard modifier flags (ctrl, shift, alt, meta)"
)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Enter,
    Escape,
    Tab,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Space,
    Char(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorKind {
    #[default]
    Arrow,
    Hand,
    IBeam,
    ResizeEw,
    ResizeNs,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    PointerMove(Point),
    PointerDown {
        pos: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    PointerUp {
        pos: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    DoubleClick {
        pos: Point,
        button: MouseButton,
        modifiers: Modifiers,
    },
    PointerLeave,
    Wheel {
        pos: Point,
        delta_y: f32,
        modifiers: Modifiers,
    },
    KeyDown {
        key: Key,
        modifiers: Modifiers,
    },
    CharInput(String),
    ImeStart,
    ImeComposition {
        text: String,
        cursor_byte: usize,
    },
    ImeCommit(String),
    ImeEnd,
    Resize {
        width: f32,
        height: f32,
    },
    DpiChanged(f32),
    WindowActivated(bool),
    FocusLost,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HitSpot<A> {
    pub id: u64,
    pub rect: Rect,
    pub action: Option<A>,
    pub alt_action: Option<A>,
    pub hover_action: Option<A>,
    pub cursor: CursorKind,
    pub tooltip: Option<String>,
    pub is_text_input: bool,
    pub drag_source: Option<String>,
    pub drop_target: Option<String>,
    pub layer: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollRegion {
    pub id: u64,
    pub viewport: Rect,
    pub max_scroll: f32,
    pub layer: u8,
    pub horizontal: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextInputGeometry {
    pub inner: Rect,
    pub font_size: f32,
    pub weight: FontWeight,
    pub multiline: bool,
    pub scroll_x: f32,
}

/// Computes a deterministic 64-bit FNV-1a widget ID from any hashable key.
#[must_use]
pub fn widget_id<T: Hash>(key: T) -> u64 {
    let mut hasher = FnvHasher(0xcbf2_9ce4_8422_2325);
    key.hash(&mut hasher);
    hasher.finish()
}

struct FnvHasher(u64);

impl Hasher for FnvHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

/// Persistent UI interaction state carried across frames.
#[derive(Debug, Default)]
pub struct UiState {
    pub pointer: Point,
    pub pointer_inside: bool,
    pub hovered_id: Option<u64>,
    pub hover_elapsed: f32,
    pub pressed_id: Option<u64>,
    pub focused_id: Option<u64>,
    pub dragging_payload: Option<String>,
    pub drag_origin: Option<Point>,
    pub drag_active: bool,
    pub drag_ghost_label: Option<String>,
    pub text_selecting_id: Option<u64>,
    pub scroll_offsets: HashMap<u64, f32>,
    pub text_scroll_x: HashMap<u64, f32>,
    pub text_input_boxes: HashMap<u64, TextInputGeometry>,
    pub springs: HashMap<u64, Animated>,
    pub active_tooltip: Option<(String, Rect, Option<Color>)>,
    pub tooltip_delay_secs: f32,
    pub caret_blink_visible: bool,
    pub caret_blink_accum: f32,
    seen_spring_ids: HashSet<u64>,
    seen_scroll_ids: HashSet<u64>,
    evict_counter: u32,
}

impl UiState {
    #[must_use]
    pub fn scroll_of(&self, id: u64) -> f32 {
        self.scroll_offsets.get(&id).copied().unwrap_or(0.0)
    }

    pub fn set_scroll(&mut self, id: u64, offset: f32, max_scroll: f32) {
        let max_s = if max_scroll.is_finite() {
            max_scroll.max(0.0)
        } else {
            0.0
        };
        let clamped = if offset.is_finite() {
            offset.clamp(0.0, max_s)
        } else {
            0.0
        };
        self.seen_scroll_ids.insert(id);
        self.scroll_offsets.insert(id, clamped);
    }

    pub fn spring_value(&mut self, id: u64, target: f32) -> f32 {
        self.seen_spring_ids.insert(id);
        let anim = self
            .springs
            .entry(id)
            .or_insert_with(|| Animated::new(target));
        anim.set_target(target);
        anim.value
    }

    /// Updates hovered widget ID and resets tooltip dwell timer when the target changes.
    pub fn set_hovered_id(&mut self, next: Option<u64>) -> bool {
        if self.hovered_id == next {
            return false;
        }
        self.hovered_id = next;
        self.hover_elapsed = 0.0;
        self.active_tooltip = None;
        true
    }

    /// Periodically prunes unused dynamic spring/scroll entries to guarantee bounded memory.
    pub fn begin_frame(&mut self) {
        self.text_input_boxes.clear();
        self.evict_counter = self.evict_counter.wrapping_add(1);
        if self.evict_counter.is_multiple_of(120) {
            if self.springs.len() > 256 {
                let seen = &self.seen_spring_ids;
                self.springs.retain(|k, _| seen.contains(k));
            }
            if self.scroll_offsets.len() > 128 {
                let seen = &self.seen_scroll_ids;
                self.scroll_offsets.retain(|k, _| seen.contains(k));
            }
            self.seen_spring_ids.clear();
            self.seen_scroll_ids.clear();
        }
    }

    /// Advances active springs and tooltip dwell timer (60Hz animation loop).
    /// Caret blinking runs on its own low-frequency 530ms timer via [`Self::blink_caret`]
    /// so idling with a focused text box burns 0% GPU/CPU instead of repainting at 60 FPS.
    /// Returns `true` if another 60Hz animation frame is needed.
    pub fn tick(&mut self, dt_secs: f32, motion: MotionMode, animations_enabled: bool) -> bool {
        let dt = dt_secs.max(0.0);
        let spring = Spring::for_mode(motion, animations_enabled);
        let mut animating = false;
        for anim in self.springs.values_mut() {
            if anim.step(spring, dt) {
                animating = true;
            }
        }
        if self.hovered_id.is_some() && self.hover_elapsed < 1.15 {
            self.hover_elapsed = (self.hover_elapsed + dt).min(1.15);
            if self.hover_elapsed < 1.15 {
                animating = true;
            }
        }
        if self.focused_id.is_none() {
            self.caret_blink_visible = true;
            self.caret_blink_accum = 0.0;
        }
        animating
    }

    /// Toggles caret visibility on the 530ms low-frequency timer when an input is focused.
    /// Returns `true` if the window should repaint for the caret phase change.
    pub fn blink_caret(&mut self) -> bool {
        if self.focused_id.is_some() {
            self.caret_blink_visible = !self.caret_blink_visible;
            true
        } else {
            let was_hidden = !self.caret_blink_visible;
            self.caret_blink_visible = true;
            was_hidden
        }
    }

    /// Returns `true` only when 60Hz animation ticks are genuinely needed (unsettled springs or
    /// tooltip dwell countdown) — never for static focused text carets.
    #[must_use]
    pub fn needs_animation(&self) -> bool {
        (self.hovered_id.is_some() && self.hover_elapsed < 1.15)
            || self.springs.values().any(|s| !s.is_settled(0.002))
    }
}

/// Result of one immediate-mode layout & paint pass.
pub struct FrameOutput<A> {
    pub draw: DrawList,
    pub spots: Vec<HitSpot<A>>,
    pub scrolls: Vec<ScrollRegion>,
    pub caption_rects: Vec<Rect>,
    pub max_button_rect: Option<Rect>,
    pub active_caret_rect: Option<Rect>,
}

impl<A> Default for FrameOutput<A> {
    fn default() -> Self {
        Self {
            draw: DrawList::new(),
            spots: Vec::new(),
            scrolls: Vec::new(),
            caption_rects: Vec::new(),
            max_button_rect: None,
            active_caret_rect: None,
        }
    }
}

impl<A: Clone> FrameOutput<A> {
    /// Returns the topmost interactive hit spot at `pos` respecting overlay `layer` priority.
    /// Drop-only zones (`drop_target.is_some()` with no click/text/drag action) never swallow clicks.
    #[must_use]
    pub fn hit_test(&self, pos: Point) -> Option<&HitSpot<A>> {
        let mut best: Option<&HitSpot<A>> = None;
        for spot in &self.spots {
            if !spot.rect.contains(pos) {
                continue;
            }
            let drop_only = spot.drop_target.is_some()
                && spot.action.is_none()
                && spot.alt_action.is_none()
                && !spot.is_text_input
                && spot.drag_source.is_none();
            if drop_only {
                continue;
            }
            match best {
                None => best = Some(spot),
                Some(prev) if spot.layer >= prev.layer => best = Some(spot),
                Some(_) => {}
            }
        }
        best
    }

    /// Finds the topmost scrollable region at `pos` respecting overlay `layer` isolation
    /// so scrolling inside modals/popovers never bleeds through to Layer 0 underneath.
    #[must_use]
    pub fn scroll_at(&self, pos: Point) -> Option<&ScrollRegion> {
        self.scroll_at_axis(pos, false)
    }

    #[must_use]
    pub fn scroll_at_axis(&self, pos: Point, horizontal: bool) -> Option<&ScrollRegion> {
        let top_layer = self.hit_test(pos).map_or(0, |s| s.layer);
        let mut best: Option<&ScrollRegion> = None;
        for region in &self.scrolls {
            if region.horizontal != horizontal || !region.viewport.contains(pos) {
                continue;
            }
            if region.layer < top_layer {
                continue;
            }
            match best {
                None => best = Some(region),
                Some(prev) if region.layer >= prev.layer => best = Some(region),
                Some(_) => {}
            }
        }
        best
    }

    #[must_use]
    pub fn is_caption(&self, pos: Point) -> bool {
        self.hit_test(pos).is_none() && self.caption_rects.iter().any(|r| r.contains(pos))
    }

    #[must_use]
    pub fn is_maximize_button(&self, pos: Point) -> bool {
        self.max_button_rect.is_some_and(|r| r.contains(pos))
    }

    #[must_use]
    pub fn cursor_at(&self, pos: Point) -> CursorKind {
        self.hit_test(pos).map_or(CursorKind::Arrow, |s| s.cursor)
    }
}

/// Builder context passed to every view's `render` function.
pub struct Ui<'a, A> {
    pub palette: GlassPalette,
    pub viewport: Rect,
    pub state: &'a mut UiState,
    pub measurer: &'a dyn TextMeasurer,
    pub out: FrameOutput<A>,
    current_layer: u8,
    clip_stack: Vec<Rect>,
}

impl<'a, A> Ui<'a, A> {
    #[must_use]
    pub fn new(
        palette: GlassPalette,
        viewport: Rect,
        state: &'a mut UiState,
        measurer: &'a dyn TextMeasurer,
    ) -> Self {
        Self {
            palette,
            viewport,
            state,
            measurer,
            out: FrameOutput::default(),
            current_layer: 0,
            clip_stack: Vec::new(),
        }
    }

    pub fn set_layer(&mut self, layer: u8) {
        self.current_layer = layer;
    }

    #[must_use]
    pub fn measure(&self, text: &str, size: f32, weight: FontWeight, tabular: bool) -> f32 {
        self.measurer.measure_width(text, size, weight, tabular)
    }

    #[must_use]
    pub fn is_hovered(&self, id: u64) -> bool {
        self.state.hovered_id == Some(id)
    }

    #[must_use]
    pub fn is_pressed(&self, id: u64) -> bool {
        self.state.pressed_id == Some(id)
    }

    #[must_use]
    pub fn is_focused(&self, id: u64) -> bool {
        self.state.focused_id == Some(id)
    }

    pub fn push_clip(&mut self, rect: Rect, radius: f32) {
        let effective = self
            .clip_stack
            .last()
            .copied()
            .map_or(rect, |prev| prev.intersect(rect));
        self.clip_stack.push(effective);
        self.out.draw.push_clip(rect, radius);
    }

    pub fn pop_clip(&mut self) {
        let _ = self.clip_stack.pop();
        self.out.draw.pop_clip();
    }

    pub fn add_caption(&mut self, rect: Rect) {
        if !rect.is_empty() {
            self.out.caption_rects.push(rect);
        }
    }

    /// Registers the custom Maximize/Restore button hit bounds so Windows 11 `WM_NCHITTEST`
    /// returns `HTMAXBUTTON` to trigger native Snap Layouts while preserving custom hover/click rendering.
    pub fn set_maximize_button_rect(&mut self, rect: Rect) {
        if !rect.is_empty() {
            self.out.max_button_rect = Some(rect);
        }
    }

    pub fn register_scroll(&mut self, id: u64, viewport: Rect, content_height: f32) -> f32 {
        let max_scroll = (content_height - viewport.h).max(0.0);
        let cur = self.state.scroll_of(id).clamp(0.0, max_scroll);
        self.state.set_scroll(id, cur, max_scroll);
        self.out.scrolls.push(ScrollRegion {
            id,
            viewport,
            max_scroll,
            layer: self.current_layer,
            horizontal: false,
        });
        cur
    }

    pub fn register_hscroll(&mut self, id: u64, viewport: Rect, content_width: f32) -> f32 {
        let max_scroll = (content_width - viewport.w).max(0.0);
        let cur = self.state.scroll_of(id).clamp(0.0, max_scroll);
        self.state.set_scroll(id, cur, max_scroll);
        self.out.scrolls.push(ScrollRegion {
            id,
            viewport,
            max_scroll,
            layer: self.current_layer,
            horizontal: true,
        });
        cur
    }

    pub fn add_spot(&mut self, mut spot: HitSpot<A>) {
        if let Some(clip) = self.clip_stack.last().copied() {
            spot.rect = spot.rect.intersect(clip);
        }
        if spot.rect.is_empty() {
            return;
        }
        spot.layer = self.current_layer;
        self.out.spots.push(spot);
    }

    /// Registers an inert opaque surface blocker at `self.current_layer` so clicks inside a
    /// modal/popover never fall through to scrims or lower layers.
    pub fn block_surface(&mut self, id: u64, rect: Rect) {
        self.add_spot(HitSpot {
            id,
            rect,
            action: None,
            alt_action: None,
            hover_action: None,
            cursor: CursorKind::Arrow,
            tooltip: None,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
            layer: self.current_layer,
        });
    }

    pub fn click_spot(
        &mut self,
        id: u64,
        rect: Rect,
        action: A,
        cursor: CursorKind,
        tooltip: Option<String>,
    ) {
        self.add_spot(HitSpot {
            id,
            rect,
            action: Some(action),
            alt_action: None,
            hover_action: None,
            cursor,
            tooltip,
            is_text_input: false,
            drag_source: None,
            drop_target: None,
            layer: self.current_layer,
        });
    }

    #[must_use]
    pub fn finish(self) -> FrameOutput<A> {
        self.out
    }
}
