//! Infinite-zoom coordinates.
//!
//! Positions live in a scale tier (`i32` power-of-two exponent) with an `f64`
//! mantissa kept near unit magnitude. Camera projection stays in `f64` until the
//! final viewport-local `f32` vertex, which keeps ink stable past 10^15× zoom.

use serde::{Deserialize, Serialize};

/// Power-of-two world scale. A point's Cartesian value is `mantissa * 2^tier`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct ScaleTier(pub i32);

impl ScaleTier {
    pub const UNIT: Self = Self(0);

    pub fn scale(self) -> f64 {
        (self.0 as f64).exp2()
    }

    /// Tier whose unit size is near one viewport pixel at `log2_scale`.
    pub fn from_log2_scale(log2_scale: f64) -> Self {
        Self(log2_scale.floor() as i32)
    }
}

/// World position: `x, y` are tier-relative `f64` mantissas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldPoint {
    pub tier: ScaleTier,
    pub x: f64,
    pub y: f64,
}

impl WorldPoint {
    pub const ORIGIN: Self = Self {
        tier: ScaleTier::UNIT,
        x: 0.0,
        y: 0.0,
    };

    pub fn new(tier: ScaleTier, x: f64, y: f64) -> Self {
        let mut p = Self { tier, x, y };
        p.renormalize();
        p
    }

    /// Build from absolute tier-0 coordinates, then renormalize into a stable tier.
    pub fn from_xy(x: f64, y: f64) -> Self {
        Self::new(ScaleTier::UNIT, x, y)
    }

    /// Keep `|x|`/`|y|` in a band around 1 so `f64` ulp stays tiny relative to ink.
    pub fn renormalize(&mut self) {
        if !self.x.is_finite() || !self.y.is_finite() {
            return;
        }
        let mag = self.x.abs().max(self.y.abs());
        if mag == 0.0 {
            self.tier = ScaleTier::UNIT;
            return;
        }
        while self.x.abs().max(self.y.abs()) >= 2.0 {
            self.x *= 0.5;
            self.y *= 0.5;
            self.tier.0 = self.tier.0.saturating_add(1);
        }
        while self.x.abs().max(self.y.abs()) < 0.5 {
            self.x *= 2.0;
            self.y *= 2.0;
            self.tier.0 = self.tier.0.saturating_sub(1);
        }
    }

    /// Cartesian offset of `self` from `origin`, expressed in `origin.tier` units.
    pub fn delta_in_tier(self, origin: WorldPoint) -> (f64, f64) {
        let dt = self.tier.0 - origin.tier.0;
        let scale = (dt as f64).exp2();
        (self.x * scale - origin.x, self.y * scale - origin.y)
    }

    pub fn translated(self, dx_tier: f64, dy_tier: f64) -> Self {
        Self::new(self.tier, self.x + dx_tier, self.y + dy_tier)
    }
}

/// Axis-aligned bounds in a single reference tier (used by the R-tree).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldAabb {
    pub tier: ScaleTier,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl WorldAabb {
    pub fn from_points(
        tier: ScaleTier,
        points: impl IntoIterator<Item = WorldPoint>,
    ) -> Option<Self> {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut any = false;
        let origin = WorldPoint {
            tier,
            x: 0.0,
            y: 0.0,
        };
        for p in points {
            let (x, y) = p.delta_in_tier(origin);
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            any = true;
        }
        any.then_some(Self {
            tier,
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }

    pub fn inflate(self, pad: f64) -> Self {
        Self {
            min_x: self.min_x - pad,
            min_y: self.min_y - pad,
            max_x: self.max_x + pad,
            max_y: self.max_y + pad,
            ..self
        }
    }

    pub fn width(self) -> f64 {
        (self.max_x - self.min_x).max(0.0)
    }

    pub fn height(self) -> f64 {
        (self.max_y - self.min_y).max(0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
}

impl Viewport {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

/// Viewport-local pixel, origin at the top-left, `+y` down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ViewportPoint {
    pub x: f32,
    pub y: f32,
}

/// View transform. `log2_scale` is log2(pixels per tier-0 world unit).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub log2_scale: f64,
    pub center: WorldPoint,
    pub rotation: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            log2_scale: 0.0,
            center: WorldPoint::ORIGIN,
            rotation: 0.0,
        }
    }
}

impl Camera {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pixels_per_tier_unit(&self) -> f64 {
        (self.log2_scale - self.center.tier.0 as f64).exp2()
    }

    pub fn zoom_factor(&self) -> f64 {
        self.log2_scale.exp2()
    }

    /// Project a world point into viewport-local `f32` pixels.
    pub fn project(&self, point: WorldPoint, viewport: Viewport) -> ViewportPoint {
        let (dx, dy) = point.delta_in_tier(self.center);
        let px = self.pixels_per_tier_unit();
        let mut x = dx * px;
        let mut y = dy * px;
        if self.rotation != 0.0 {
            let (s, c) = self.rotation.sin_cos();
            let rx = c * x - s * y;
            let ry = s * x + c * y;
            x = rx;
            y = ry;
        }
        ViewportPoint {
            x: (x + f64::from(viewport.width) * 0.5) as f32,
            y: (y + f64::from(viewport.height) * 0.5) as f32,
        }
    }

    /// Inverse of [`Self::project`]. Input is viewport-local pixels.
    pub fn unproject(&self, point: ViewportPoint, viewport: Viewport) -> WorldPoint {
        let mut x = f64::from(point.x) - f64::from(viewport.width) * 0.5;
        let mut y = f64::from(point.y) - f64::from(viewport.height) * 0.5;
        if self.rotation != 0.0 {
            let (s, c) = (-self.rotation).sin_cos();
            let rx = c * x - s * y;
            let ry = s * x + c * y;
            x = rx;
            y = ry;
        }
        let px = self.pixels_per_tier_unit();
        let inv = if px == 0.0 { 0.0 } else { 1.0 / px };
        self.center.translated(x * inv, y * inv)
    }

    pub fn pan_pixels(&mut self, dx: f32, dy: f32) {
        let px = self.pixels_per_tier_unit();
        let inv = if px == 0.0 { 0.0 } else { 1.0 / px };
        let mut x = -f64::from(dx);
        let mut y = -f64::from(dy);
        if self.rotation != 0.0 {
            let (s, c) = (-self.rotation).sin_cos();
            let rx = c * x - s * y;
            let ry = s * x + c * y;
            x = rx;
            y = ry;
        }
        self.center = self.center.translated(x * inv, y * inv);
    }

    pub fn zoom_by(&mut self, factor: f64) {
        if factor > 0.0 && factor.is_finite() {
            self.log2_scale += factor.log2();
        }
    }

    pub fn rotate_by(&mut self, radians: f64) {
        self.rotation += radians;
    }

    /// World-space length of one viewport pixel, in `center.tier` units.
    pub fn world_per_pixel(&self) -> f64 {
        let px = self.pixels_per_tier_unit();
        if px == 0.0 {
            0.0
        } else {
            1.0 / px
        }
    }
}

/// Named camera pose stored in the document and `.vek` log.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraBookmark {
    pub name: String,
    pub camera: Camera,
}
