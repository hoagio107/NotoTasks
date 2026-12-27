//! Pure 2D layout geometry primitives and safe carving operations.

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

impl Size {
    #[must_use]
    pub const fn new(w: f32, h: f32) -> Self {
        Self { w, h }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn sanitize_pos(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

fn sanitize_dim(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

impl Rect {
    #[must_use]
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x: sanitize_pos(x),
            y: sanitize_pos(y),
            w: sanitize_dim(w),
            h: sanitize_dim(h),
        }
    }

    #[must_use]
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    #[must_use]
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    #[must_use]
    pub fn cx(self) -> f32 {
        self.x + self.w * 0.5
    }

    #[must_use]
    pub fn cy(self) -> f32 {
        self.y + self.h * 0.5
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    #[must_use]
    pub fn contains(self, p: Point) -> bool {
        p.x.is_finite()
            && p.y.is_finite()
            && p.x >= self.x
            && p.x < self.right()
            && p.y >= self.y
            && p.y < self.bottom()
    }

    #[must_use]
    pub fn inset(self, dx: f32, dy: f32) -> Self {
        let dx = sanitize_pos(dx);
        let dy = sanitize_pos(dy);
        Self::new(
            self.x + dx,
            self.y + dy,
            (self.w - dx * 2.0).max(0.0),
            (self.h - dy * 2.0).max(0.0),
        )
    }

    #[must_use]
    pub fn translate(self, dx: f32, dy: f32) -> Self {
        Self::new(
            self.x + sanitize_pos(dx),
            self.y + sanitize_pos(dy),
            self.w,
            self.h,
        )
    }

    #[must_use]
    pub fn center(self, w: f32, h: f32) -> Self {
        let w = sanitize_dim(w);
        let h = sanitize_dim(h);
        Self::new(self.cx() - w * 0.5, self.cy() - h * 0.5, w, h)
    }

    /// Carves `amount` from the top edge and returns the carved strip while shrinking `self`.
    #[must_use]
    pub fn cut_top(&mut self, amount: f32) -> Self {
        let take = sanitize_dim(amount).min(self.h);
        let carved = Self::new(self.x, self.y, self.w, take);
        self.y += take;
        self.h = (self.h - take).max(0.0);
        carved
    }

    /// Carves `amount` from the bottom edge and returns the carved strip while shrinking `self`.
    #[must_use]
    pub fn cut_bottom(&mut self, amount: f32) -> Self {
        let take = sanitize_dim(amount).min(self.h);
        self.h = (self.h - take).max(0.0);
        Self::new(self.x, self.y + self.h, self.w, take)
    }

    /// Carves `amount` from the left edge and returns the carved strip while shrinking `self`.
    #[must_use]
    pub fn cut_left(&mut self, amount: f32) -> Self {
        let take = sanitize_dim(amount).min(self.w);
        let carved = Self::new(self.x, self.y, take, self.h);
        self.x += take;
        self.w = (self.w - take).max(0.0);
        carved
    }

    /// Carves `amount` from the right edge and returns the carved strip while shrinking `self`.
    #[must_use]
    pub fn cut_right(&mut self, amount: f32) -> Self {
        let take = sanitize_dim(amount).min(self.w);
        self.w = (self.w - take).max(0.0);
        Self::new(self.x + self.w, self.y, take, self.h)
    }

    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        let x1 = self.x.max(other.x);
        let y1 = self.y.max(other.y);
        let x2 = self.right().min(other.right());
        let y2 = self.bottom().min(other.bottom());
        Self::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
    }

    /// Clamps `self` inside `bounds` with `margin` padding without flipping width/height negative.
    #[must_use]
    pub fn clamp_to(self, bounds: Self, margin: f32) -> Self {
        let m = sanitize_dim(margin);
        let max_w = (bounds.w - m * 2.0).max(0.0);
        let max_h = (bounds.h - m * 2.0).max(0.0);
        let w = self.w.min(max_w);
        let h = self.h.min(max_h);
        let min_x = bounds.x + m;
        let max_x = (bounds.right() - m - w).max(min_x);
        let min_y = bounds.y + m;
        let max_y = (bounds.bottom() - m - h).max(min_y);
        Self::new(self.x.clamp(min_x, max_x), self.y.clamp(min_y, max_y), w, h)
    }
}
