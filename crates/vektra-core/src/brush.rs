//! Vector brush presets, kurbo spine fitting, and variable-width ribbons.

use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveDeriv, Point, QuadBez, Vec2};
use serde::{Deserialize, Serialize};

use crate::color::Oklch;
use crate::coords::{Camera, ScaleTier, Viewport, WorldAabb, WorldPoint};
use crate::stylus::SmoothedSample;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrushPreset {
    FountainPen,
    TechnicalMonoline,
    TaperedBrushPen,
    GraphitePencil,
    DryInkBristle,
    SoftAirbrush,
}

impl BrushPreset {
    pub const ALL: [Self; 6] = [
        Self::FountainPen,
        Self::TechnicalMonoline,
        Self::TaperedBrushPen,
        Self::GraphitePencil,
        Self::DryInkBristle,
        Self::SoftAirbrush,
    ];

    pub fn params(self) -> BrushParams {
        match self {
            Self::FountainPen => BrushParams {
                preset: self,
                base_width: 2.4,
                min_width: 0.35,
                pressure_gain: 1.15,
                opacity: 1.0,
                taper: 0.18,
            },
            Self::TechnicalMonoline => BrushParams {
                preset: self,
                base_width: 1.6,
                min_width: 1.6,
                pressure_gain: 0.0,
                opacity: 1.0,
                taper: 0.0,
            },
            Self::TaperedBrushPen => BrushParams {
                preset: self,
                base_width: 6.0,
                min_width: 0.4,
                pressure_gain: 1.4,
                opacity: 0.95,
                taper: 0.45,
            },
            Self::GraphitePencil => BrushParams {
                preset: self,
                base_width: 1.8,
                min_width: 0.6,
                pressure_gain: 0.7,
                opacity: 0.72,
                taper: 0.12,
            },
            Self::DryInkBristle => BrushParams {
                preset: self,
                base_width: 8.0,
                min_width: 1.2,
                pressure_gain: 0.9,
                opacity: 0.8,
                taper: 0.25,
            },
            Self::SoftAirbrush => BrushParams {
                preset: self,
                base_width: 18.0,
                min_width: 6.0,
                pressure_gain: 0.5,
                opacity: 0.28,
                taper: 0.05,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BrushParams {
    pub preset: BrushPreset,
    pub base_width: f32,
    pub min_width: f32,
    pub pressure_gain: f32,
    pub opacity: f32,
    pub taper: f32,
}

impl BrushParams {
    pub fn width_for(self, pressure: f32, t_along: f32) -> f32 {
        let p = pressure.clamp(0.0, 1.0);
        let pressed = self.min_width
            + (self.base_width - self.min_width) * (p * self.pressure_gain).clamp(0.0, 1.0);
        let head = (t_along / self.taper.max(1.0e-3)).clamp(0.0, 1.0);
        let tail = ((1.0 - t_along) / self.taper.max(1.0e-3)).clamp(0.0, 1.0);
        let taper = if self.taper <= 0.0 {
            1.0
        } else {
            head.min(tail)
        };
        (pressed * taper).max(self.min_width * 0.25)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpinePoint {
    pub world: WorldPoint,
    pub width: f32,
    pub pressure: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SpineSeg {
    Line {
        p0: WorldPoint,
        p1: WorldPoint,
    },
    Quad {
        p0: WorldPoint,
        p1: WorldPoint,
        p2: WorldPoint,
    },
    Cubic {
        p0: WorldPoint,
        p1: WorldPoint,
        p2: WorldPoint,
        p3: WorldPoint,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RibbonVertex {
    pub world: WorldPoint,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    pub id: u64,
    pub layer_id: u64,
    pub brush: BrushParams,
    pub color: Oklch,
    pub samples: Vec<SpinePoint>,
    pub spine: Vec<SpineSeg>,
    pub ribbon: Vec<WorldPoint>,
    pub bounds: WorldAabb,
}

impl Stroke {
    pub fn from_samples(
        id: u64,
        layer_id: u64,
        brush: BrushParams,
        color: Oklch,
        samples: &[SmoothedSample],
    ) -> Option<Self> {
        if samples.is_empty() {
            return None;
        }
        let n = samples.len().max(1) as f32;
        let spine_pts: Vec<SpinePoint> = samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let t = if samples.len() == 1 {
                    0.5
                } else {
                    i as f32 / (n - 1.0)
                };
                let width_px = brush.width_for(s.pressure, t);
                let tier_scale = ((s.camera_tier.0 - s.world.tier.0) as f64).exp2();
                SpinePoint {
                    world: s.world,
                    width: (f64::from(width_px) * s.world_per_px * tier_scale) as f32,
                    pressure: s.pressure,
                }
            })
            .collect();
        let mut stroke = Self {
            id,
            layer_id,
            brush,
            color,
            samples: spine_pts,
            spine: Vec::new(),
            ribbon: Vec::new(),
            bounds: WorldAabb {
                tier: ScaleTier::UNIT,
                min_x: 0.0,
                min_y: 0.0,
                max_x: 0.0,
                max_y: 0.0,
            },
        };
        stroke.rebuild_geometry()?;
        Some(stroke)
    }

    pub fn screen_extent_px(&self, camera: &Camera, viewport: Viewport) -> f32 {
        let corners = [
            WorldPoint::new(self.bounds.tier, self.bounds.min_x, self.bounds.min_y),
            WorldPoint::new(self.bounds.tier, self.bounds.max_x, self.bounds.min_y),
            WorldPoint::new(self.bounds.tier, self.bounds.min_x, self.bounds.max_y),
            WorldPoint::new(self.bounds.tier, self.bounds.max_x, self.bounds.max_y),
        ];
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for c in corners {
            let p = camera.project(c, viewport);
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        (max_x - min_x).max(max_y - min_y)
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.apply_transform(dx, dy, 0.0, 0.0);
    }

    /// Apply a logged `StrokeTransform`: translate in the stroke bounds tier,
    /// then scale and rotate about the stroke centroid.
    pub fn apply_transform(&mut self, dx: f64, dy: f64, d_log2_scale: f64, d_rotation: f64) {
        let bounds_tier = self.bounds.tier;
        let origin = WorldPoint::new(
            bounds_tier,
            (self.bounds.min_x + self.bounds.max_x) * 0.5,
            (self.bounds.min_y + self.bounds.max_y) * 0.5,
        );
        // Logged dx/dy are in the stroke bounds tier. `WorldPoint::new` may
        // renormalize the centroid onto a different tier, so convert first.
        let to_origin = ((bounds_tier.0 - origin.tier.0) as f64).exp2();
        let dx = dx * to_origin;
        let dy = dy * to_origin;
        let scale = d_log2_scale.exp2();
        let (sin_r, cos_r) = d_rotation.sin_cos();
        for sample in &mut self.samples {
            let (x, y) = sample.world.delta_in_tier(origin);
            let rx = cos_r * x - sin_r * y;
            let ry = sin_r * x + cos_r * y;
            let width_origin = f64::from(sample.width)
                * ((sample.world.tier.0 - origin.tier.0) as f64).exp2();
            let moved = origin.translated(rx * scale + dx, ry * scale + dy);
            let width_moved =
                width_origin * scale * ((origin.tier.0 - moved.tier.0) as f64).exp2();
            sample.world = moved;
            sample.width = width_moved as f32;
        }
        let _ = self.rebuild_geometry();
    }

    fn rebuild_geometry(&mut self) -> Option<()> {
        self.spine = fit_spine(&self.samples);
        self.ribbon = build_ribbon(&self.samples);
        let tier = self.samples.first()?.world.tier;
        let pad = self
            .samples
            .iter()
            .map(|s| {
                f64::from(s.width) * ((s.world.tier.0 - tier.0) as f64).exp2()
            })
            .fold(0.0, f64::max);
        self.bounds = WorldAabb::from_points(tier, self.ribbon.iter().copied())?.inflate(pad);
        Some(())
    }
}

fn to_kurbo(origin: WorldPoint, p: WorldPoint) -> Point {
    let (x, y) = p.delta_in_tier(origin);
    Point::new(x, y)
}

fn from_kurbo(origin: WorldPoint, p: Point) -> WorldPoint {
    origin.translated(p.x, p.y)
}

/// Fit a kurbo path through smoothed samples, preferring cubics and falling back to quads.
pub fn fit_spine(samples: &[SpinePoint]) -> Vec<SpineSeg> {
    if samples.len() < 2 {
        return Vec::new();
    }
    let origin = samples[0].world;
    if samples.len() == 2 {
        return vec![SpineSeg::Line {
            p0: samples[0].world,
            p1: samples[1].world,
        }];
    }
    let mut path = BezPath::new();
    path.move_to(to_kurbo(origin, samples[0].world));
    let mut i = 0;
    while i + 2 < samples.len() {
        let p0 = to_kurbo(origin, samples[i].world);
        let p1 = to_kurbo(origin, samples[i + 1].world);
        let p2 = to_kurbo(origin, samples[i + 2].world);
        let cubic = elevate_quad(QuadBez::new(p0, p1, p2));
        path.curve_to(cubic.p1, cubic.p2, cubic.p3);
        i += 2;
    }
    if i + 1 < samples.len() {
        path.line_to(to_kurbo(origin, samples[samples.len() - 1].world));
    }
    flatten_path(origin, &path)
}

fn elevate_quad(q: QuadBez) -> CubicBez {
    CubicBez::new(
        q.p0,
        q.p0 + (2.0 / 3.0) * (q.p1 - q.p0),
        q.p2 + (2.0 / 3.0) * (q.p1 - q.p2),
        q.p2,
    )
}

fn flatten_path(origin: WorldPoint, path: &BezPath) -> Vec<SpineSeg> {
    let mut segs = Vec::new();
    let mut current = origin;
    for el in path.elements() {
        match *el {
            kurbo::PathEl::MoveTo(p) => current = from_kurbo(origin, p),
            kurbo::PathEl::LineTo(p) => {
                let next = from_kurbo(origin, p);
                segs.push(SpineSeg::Line {
                    p0: current,
                    p1: next,
                });
                current = next;
            }
            kurbo::PathEl::QuadTo(p1, p2) => {
                let c1 = from_kurbo(origin, p1);
                let next = from_kurbo(origin, p2);
                segs.push(SpineSeg::Quad {
                    p0: current,
                    p1: c1,
                    p2: next,
                });
                current = next;
            }
            kurbo::PathEl::CurveTo(p1, p2, p3) => {
                segs.push(SpineSeg::Cubic {
                    p0: current,
                    p1: from_kurbo(origin, p1),
                    p2: from_kurbo(origin, p2),
                    p3: from_kurbo(origin, p3),
                });
                current = from_kurbo(origin, p3);
            }
            kurbo::PathEl::ClosePath => {}
        }
    }
    segs
}

/// Offset a variable-width ribbon around the spine using kurbo tangents.
pub fn build_ribbon(samples: &[SpinePoint]) -> Vec<WorldPoint> {
    if samples.is_empty() {
        return Vec::new();
    }
    if samples.len() == 1 {
        return disc(samples[0].world, f64::from(samples[0].width) * 0.5);
    }
    let origin = samples[0].world;
    let mut left = Vec::with_capacity(samples.len());
    let mut right = Vec::with_capacity(samples.len());
    for i in 0..samples.len() {
        let prev = samples[i.saturating_sub(1)].world;
        let next = samples[(i + 1).min(samples.len() - 1)].world;
        let a = to_kurbo(origin, prev);
        let b = to_kurbo(origin, next);
        let tangent = b - a;
        let n = if tangent.hypot() < 1.0e-12 {
            Vec2::new(0.0, 1.0)
        } else {
            let t = tangent.normalize();
            Vec2::new(-t.y, t.x)
        };
        let hw = f64::from(samples[i].width)
            * 0.5
            * ((samples[i].world.tier.0 - origin.tier.0) as f64).exp2();
        let p = to_kurbo(origin, samples[i].world);
        left.push(from_kurbo(origin, p + n * hw));
        right.push(from_kurbo(origin, p - n * hw));
    }
    let mut ribbon = left;
    ribbon.extend(right.into_iter().rev());
    if let Some(first) = ribbon.first().copied() {
        ribbon.push(first);
    }
    ribbon
}

fn disc(center: WorldPoint, radius: f64) -> Vec<WorldPoint> {
    const N: usize = 12;
    (0..=N)
        .map(|i| {
            let a = (i as f64) * std::f64::consts::TAU / (N as f64);
            center.translated(radius * a.cos(), radius * a.sin())
        })
        .collect()
}

/// Evaluate a cubic spine segment at `t` (used by hit tests / future SDF upload).
pub fn eval_cubic(seg: &SpineSeg, t: f64) -> Option<WorldPoint> {
    match *seg {
        SpineSeg::Cubic { p0, p1, p2, p3 } => {
            let origin = p0;
            let c = CubicBez::new(
                to_kurbo(origin, p0),
                to_kurbo(origin, p1),
                to_kurbo(origin, p2),
                to_kurbo(origin, p3),
            );
            Some(from_kurbo(origin, c.eval(t)))
        }
        _ => None,
    }
}

pub fn cubic_tangent(seg: &SpineSeg, t: f64) -> Option<Vec2> {
    match *seg {
        SpineSeg::Cubic { p0, p1, p2, p3 } => {
            let origin = p0;
            let c = CubicBez::new(
                to_kurbo(origin, p0),
                to_kurbo(origin, p1),
                to_kurbo(origin, p2),
                to_kurbo(origin, p3),
            );
            Some(c.deriv().eval(t).to_vec2())
        }
        _ => None,
    }
}

pub fn dominant_tier(samples: &[SpinePoint]) -> ScaleTier {
    samples
        .first()
        .map(|s| s.world.tier)
        .unwrap_or(ScaleTier::UNIT)
}
