//! QuickShape detector stub: snap a held stroke to a line, circle, ellipse, or arc.

use serde::{Deserialize, Serialize};

use crate::coords::WorldPoint;
use crate::stylus::SmoothedSample;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum QuickShape {
    Line {
        a: WorldPoint,
        b: WorldPoint,
    },
    Circle {
        center: WorldPoint,
        radius: f64,
    },
    Ellipse {
        center: WorldPoint,
        rx: f64,
        ry: f64,
        rotation: f64,
    },
    Arc {
        center: WorldPoint,
        radius: f64,
        start: f64,
        sweep: f64,
    },
}

/// Detect a canonical shape from a stroke. Phase 1 uses cheap geometric heuristics.
pub fn detect_quick_shape(samples: &[SmoothedSample]) -> Option<QuickShape> {
    if samples.len() < 4 {
        return None;
    }
    let origin = samples[0].world;
    let pts: Vec<(f64, f64)> = samples
        .iter()
        .map(|s| s.world.delta_in_tier(origin))
        .collect();
    if is_line(&pts) {
        return Some(QuickShape::Line {
            a: samples[0].world,
            b: samples[samples.len() - 1].world,
        });
    }
    let (cx, cy, r, rms) = fit_circle(&pts)?;
    let closed = dist(pts[0], pts[pts.len() - 1]) < r * 0.35;
    if rms < r * 0.08 {
        let center = origin.translated(cx, cy);
        if closed {
            return Some(QuickShape::Circle { center, radius: r });
        }
        let start = (pts[0].1 - cy).atan2(pts[0].0 - cx);
        let sweep = signed_sweep(&pts, cx, cy);
        return Some(QuickShape::Arc {
            center,
            radius: r,
            start,
            sweep,
        });
    }
    if closed {
        let (rx, ry) = axis_extents(&pts, cx, cy);
        if rx > 0.0 && ry > 0.0 && (rx / ry) < 4.0 && (ry / rx) < 4.0 {
            return Some(QuickShape::Ellipse {
                center: origin.translated(cx, cy),
                rx,
                ry,
                rotation: 0.0,
            });
        }
    }
    None
}

fn is_line(pts: &[(f64, f64)]) -> bool {
    let a = pts[0];
    let b = pts[pts.len() - 1];
    let len = dist(a, b);
    if len < 1.0e-12 {
        return false;
    }
    let mut max_dev: f64 = 0.0;
    let mut path: f64 = 0.0;
    for w in pts.windows(2) {
        path += dist(w[0], w[1]);
    }
    for p in pts {
        max_dev = max_dev.max(point_line_distance(*p, a, b));
    }
    path > 0.0 && (len / path) > 0.96 && max_dev / len < 0.04
}

fn fit_circle(pts: &[(f64, f64)]) -> Option<(f64, f64, f64, f64)> {
    let n = pts.len() as f64;
    let cx = pts.iter().map(|p| p.0).sum::<f64>() / n;
    let cy = pts.iter().map(|p| p.1).sum::<f64>() / n;
    let r = pts.iter().map(|p| dist(*p, (cx, cy))).sum::<f64>() / n;
    if r <= 1.0e-12 {
        return None;
    }
    let rms = (pts
        .iter()
        .map(|p| {
            let d = dist(*p, (cx, cy)) - r;
            d * d
        })
        .sum::<f64>()
        / n)
        .sqrt();
    Some((cx, cy, r, rms))
}

fn axis_extents(pts: &[(f64, f64)], cx: f64, cy: f64) -> (f64, f64) {
    let rx = pts.iter().map(|p| (p.0 - cx).abs()).fold(0.0, f64::max);
    let ry = pts.iter().map(|p| (p.1 - cy).abs()).fold(0.0, f64::max);
    (rx, ry)
}

fn signed_sweep(pts: &[(f64, f64)], cx: f64, cy: f64) -> f64 {
    let mut prev = (pts[0].1 - cy).atan2(pts[0].0 - cx);
    let mut sweep = 0.0;
    for p in &pts[1..] {
        let ang = (p.1 - cy).atan2(p.0 - cx);
        let mut delta = ang - prev;
        while delta > std::f64::consts::PI {
            delta -= std::f64::consts::TAU;
        }
        while delta < -std::f64::consts::PI {
            delta += std::f64::consts::TAU;
        }
        sweep += delta;
        prev = ang;
    }
    sweep
}

fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

fn point_line_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let len = (vx * vx + vy * vy).sqrt();
    if len < 1.0e-12 {
        return dist(p, a);
    }
    ((p.0 - a.0) * vy - (p.1 - a.1) * vx).abs() / len
}
