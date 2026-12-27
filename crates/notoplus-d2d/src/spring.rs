//! Analytical damped harmonic spring physics for zero-jank compositor motion.

use notoplus_domain::models::MotionMode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub snap_immediately: bool,
}

impl Spring {
    pub const SPRINGY: Self = Self {
        stiffness: 420.0,
        damping: 32.0,
        snap_immediately: false,
    };
    pub const CALM: Self = Self {
        stiffness: 260.0,
        damping: 32.0,
        snap_immediately: false,
    };
    pub const REDUCED: Self = Self {
        stiffness: 1.0,
        damping: 1.0,
        snap_immediately: true,
    };

    #[must_use]
    pub const fn for_mode(mode: MotionMode, animations_enabled: bool) -> Self {
        if !animations_enabled {
            return Self::REDUCED;
        }
        match mode {
            MotionMode::Springy => Self::SPRINGY,
            MotionMode::Calm => Self::CALM,
            MotionMode::Reduced => Self::REDUCED,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animated {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
}

impl Animated {
    #[must_use]
    pub const fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    pub fn snap(&mut self, value: f32) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
            self.velocity = 0.0;
        }
    }

    #[must_use]
    pub fn is_settled(&self, epsilon: f32) -> bool {
        let eps = if epsilon.is_finite() {
            epsilon.max(1e-5)
        } else {
            1e-3
        };
        (self.value - self.target).abs() <= eps && self.velocity.abs() <= eps * 10.0
    }

    /// Advances the spring by `dt_secs` using sub-stepped semi-implicit Euler integration
    /// clamped for stability even on frame hitches. Returns `true` if still animating.
    pub fn step(&mut self, spring: Spring, dt_secs: f32) -> bool {
        if spring.snap_immediately || !dt_secs.is_finite() || dt_secs <= 0.0 {
            if spring.snap_immediately {
                self.value = self.target;
                self.velocity = 0.0;
            }
            return false;
        }
        let clamped_dt = dt_secs.min(0.05);
        let sub_steps: u8 = 4;
        let h = clamped_dt / f32::from(sub_steps);
        for _ in 0..sub_steps {
            let disp = self.value - self.target;
            let acc = -spring.stiffness * disp - spring.damping * self.velocity;
            self.velocity += acc * h;
            self.value += self.velocity * h;
        }
        if self.is_settled(0.002) {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}
