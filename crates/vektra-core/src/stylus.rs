//! Stylus samples, One-Euro smoothing, pull-string stabilization, pressure curves.

use serde::{Deserialize, Serialize};

use crate::coords::{Camera, Viewport, ViewportPoint, WorldPoint};

/// One packed stylus report. The C ABI packs each sample as seven `f32`s:
/// `[x, y, pressure, tilt, azimuth, timestamp_us_lo_bits, timestamp_us_hi_bits]`.
/// The two timestamp lanes carry the `u64` microsecond clock as raw IEEE bits
/// so historical `MotionEvent` times survive the trip through `f32`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StylusSample {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
    pub tilt: f32,
    pub azimuth: f32,
    pub timestamp_us: u64,
}

impl StylusSample {
    pub fn new(x: f32, y: f32, pressure: f32, timestamp_us: u64) -> Self {
        Self {
            x,
            y,
            pressure,
            tilt: 0.0,
            azimuth: 0.0,
            timestamp_us,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PressureCurve {
    Soft,
    #[default]
    Linear,
    Firm,
}

impl PressureCurve {
    pub fn map(self, pressure: f32) -> f32 {
        let p = pressure.clamp(0.0, 1.0);
        match self {
            Self::Soft => p.sqrt(),
            Self::Linear => p,
            Self::Firm => p * p,
        }
    }
}

/// Casiez One-Euro filter (adaptive low-pass).
#[derive(Clone, Debug)]
pub struct OneEuro {
    min_cutoff: f32,
    beta: f32,
    d_cutoff: f32,
    x: LowPass,
    dx: LowPass,
    last_t: Option<u64>,
}

impl Default for OneEuro {
    fn default() -> Self {
        Self::new(1.0, 0.007, 1.0)
    }
}

impl OneEuro {
    pub fn new(min_cutoff: f32, beta: f32, d_cutoff: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff,
            x: LowPass::default(),
            dx: LowPass::default(),
            last_t: None,
        }
    }

    pub fn reset(&mut self) {
        self.x = LowPass::default();
        self.dx = LowPass::default();
        self.last_t = None;
    }

    pub fn filter(&mut self, value: f32, timestamp_us: u64) -> f32 {
        let dt = match self.last_t {
            Some(prev) if timestamp_us > prev => (timestamp_us - prev) as f32 / 1_000_000.0,
            _ => 1.0 / 120.0,
        };
        self.last_t = Some(timestamp_us);
        let dt = dt.max(1.0e-4);
        let dx = match self.x.hat {
            Some(prev) => (value - prev) / dt,
            None => 0.0,
        };
        let edx = self.dx.filter(dx, alpha(self.d_cutoff, dt));
        let cutoff = self.min_cutoff + self.beta * edx.abs();
        self.x.filter(value, alpha(cutoff, dt))
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct LowPass {
    hat: Option<f32>,
}

impl LowPass {
    fn filter(&mut self, value: f32, alpha: f32) -> f32 {
        let hat = match self.hat {
            Some(prev) => alpha * value + (1.0 - alpha) * prev,
            None => value,
        };
        self.hat = Some(hat);
        hat
    }
}

fn alpha(cutoff: f32, dt: f32) -> f32 {
    let tau = 1.0 / (2.0 * std::f32::consts::PI * cutoff.max(1.0e-3));
    1.0 / (1.0 + tau / dt)
}

/// Optional "string" that lags the brush until the stylus walks past `radius_px`.
#[derive(Clone, Debug)]
pub struct PullString {
    pub radius_px: f32,
    anchor: Option<(f32, f32)>,
}

impl PullString {
    pub fn new(radius_px: f32) -> Self {
        Self {
            radius_px: radius_px.max(0.0),
            anchor: None,
        }
    }

    pub fn reset(&mut self) {
        self.anchor = None;
    }

    pub fn filter(&mut self, x: f32, y: f32) -> Option<(f32, f32)> {
        match self.anchor {
            None => {
                self.anchor = Some((x, y));
                Some((x, y))
            }
            Some((ax, ay)) => {
                let dx = x - ax;
                let dy = y - ay;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= self.radius_px {
                    None
                } else {
                    let t = (dist - self.radius_px) / dist;
                    let nx = ax + dx * t;
                    let ny = ay + dy * t;
                    self.anchor = Some((nx, ny));
                    Some((nx, ny))
                }
            }
        }
    }
}

/// Per-stroke input pipeline: curve → One-Euro → optional pull-string → world point.
#[derive(Clone, Debug)]
pub struct StrokeSmoother {
    pub curve: PressureCurve,
    euro_x: OneEuro,
    euro_y: OneEuro,
    euro_p: OneEuro,
    pull: Option<PullString>,
    last_candidate: Option<SmoothedSample>,
    last_emitted: Option<(f32, f32)>,
}

impl Default for StrokeSmoother {
    fn default() -> Self {
        Self::new(PressureCurve::Linear, None)
    }
}

impl StrokeSmoother {
    pub fn new(curve: PressureCurve, pull_radius_px: Option<f32>) -> Self {
        Self {
            curve,
            euro_x: OneEuro::default(),
            euro_y: OneEuro::default(),
            euro_p: OneEuro::new(1.5, 0.01, 1.0),
            pull: pull_radius_px.map(PullString::new),
            last_candidate: None,
            last_emitted: None,
        }
    }

    pub fn reset(&mut self) {
        self.euro_x.reset();
        self.euro_y.reset();
        self.euro_p.reset();
        if let Some(pull) = &mut self.pull {
            pull.reset();
        }
        self.last_candidate = None;
        self.last_emitted = None;
    }

    pub fn push(
        &mut self,
        sample: StylusSample,
        camera: &Camera,
        viewport: Viewport,
    ) -> Option<SmoothedSample> {
        let x = self.euro_x.filter(sample.x, sample.timestamp_us);
        let y = self.euro_y.filter(sample.y, sample.timestamp_us);
        let pressure = self
            .curve
            .map(self.euro_p.filter(sample.pressure, sample.timestamp_us));
        let candidate = SmoothedSample {
            world: camera.unproject(ViewportPoint { x, y }, viewport),
            viewport: ViewportPoint { x, y },
            pressure,
            tilt: sample.tilt,
            azimuth: sample.azimuth,
            timestamp_us: sample.timestamp_us,
            world_per_px: camera.world_per_pixel(),
            camera_tier: camera.center.tier,
        };
        self.last_candidate = Some(candidate);
        let (x, y) = if let Some(pull) = &mut self.pull {
            pull.filter(x, y)?
        } else {
            (x, y)
        };
        let emitted = SmoothedSample {
            world: camera.unproject(ViewportPoint { x, y }, viewport),
            viewport: ViewportPoint { x, y },
            ..candidate
        };
        self.last_emitted = Some((x, y));
        Some(emitted)
    }

    /// Emit the stylus release point when pull-string held the last samples back.
    pub fn flush(&mut self) -> Option<SmoothedSample> {
        self.pull.as_ref()?;
        let candidate = self.last_candidate?;
        if let Some((ex, ey)) = self.last_emitted {
            let dx = candidate.viewport.x - ex;
            let dy = candidate.viewport.y - ey;
            if dx * dx + dy * dy < 1.0e-8 {
                return None;
            }
        }
        self.last_emitted = Some((candidate.viewport.x, candidate.viewport.y));
        Some(candidate)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SmoothedSample {
    pub world: WorldPoint,
    pub viewport: ViewportPoint,
    pub pressure: f32,
    pub tilt: f32,
    pub azimuth: f32,
    pub timestamp_us: u64,
    /// World units per viewport pixel at the moment this sample was captured.
    pub world_per_px: f64,
    /// Camera center tier used when the sample width was measured.
    pub camera_tier: crate::coords::ScaleTier,
}
