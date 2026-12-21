//! Per-tier `rstar` R-trees for viewport and sub-pixel culling.

use std::collections::BTreeMap;

use rstar::{PointDistance, RTree, RTreeObject, AABB};

use crate::brush::Stroke;
use crate::coords::{Camera, ScaleTier, Viewport, WorldAabb, WorldPoint};

const SUBPIXEL_PX: f32 = 0.5;

#[derive(Clone, Debug)]
struct StrokeItem {
    id: u64,
    envelope: AABB<[f64; 2]>,
}

impl RTreeObject for StrokeItem {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        self.envelope
    }
}

impl PointDistance for StrokeItem {
    fn distance_2(&self, point: &[f64; 2]) -> f64 {
        self.envelope.distance_2(point)
    }
}

/// One R-tree per [`ScaleTier`]. Bounds are stored in that tier's units.
#[derive(Clone, Debug, Default)]
pub struct SpatialIndex {
    trees: BTreeMap<i32, RTree<StrokeItem>>,
}

impl SpatialIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.trees.clear();
    }

    pub fn insert_stroke(&mut self, stroke: &Stroke) {
        let item = StrokeItem {
            id: stroke.id,
            envelope: aabb_envelope(stroke.bounds),
        };
        self.trees
            .entry(stroke.bounds.tier.0)
            .or_default()
            .insert(item);
    }

    pub fn rebuild<'a>(&mut self, strokes: impl IntoIterator<Item = &'a Stroke>) {
        self.clear();
        for stroke in strokes {
            self.insert_stroke(stroke);
        }
    }

    /// Strokes whose bounds overlap the viewport and whose screen extent is ≥ 0.5 px.
    pub fn query_visible(
        &self,
        strokes: &BTreeMap<u64, Stroke>,
        camera: &Camera,
        viewport: Viewport,
    ) -> Vec<u64> {
        let view = viewport_aabb(camera, viewport);
        let mut ids = Vec::new();
        for (tier, tree) in &self.trees {
            let query = reproject_aabb(view, ScaleTier(*tier));
            let envelope = aabb_envelope(query);
            for item in tree.locate_in_envelope_intersecting(&envelope) {
                if let Some(stroke) = strokes.get(&item.id) {
                    if stroke.screen_extent_px(camera, viewport) >= SUBPIXEL_PX {
                        ids.push(stroke.id);
                    }
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

fn aabb_envelope(b: WorldAabb) -> AABB<[f64; 2]> {
    AABB::from_corners([b.min_x, b.min_y], [b.max_x, b.max_y])
}

fn viewport_aabb(camera: &Camera, viewport: Viewport) -> WorldAabb {
    let corners = [
        camera.unproject(crate::coords::ViewportPoint { x: 0.0, y: 0.0 }, viewport),
        camera.unproject(
            crate::coords::ViewportPoint {
                x: viewport.width,
                y: 0.0,
            },
            viewport,
        ),
        camera.unproject(
            crate::coords::ViewportPoint {
                x: 0.0,
                y: viewport.height,
            },
            viewport,
        ),
        camera.unproject(
            crate::coords::ViewportPoint {
                x: viewport.width,
                y: viewport.height,
            },
            viewport,
        ),
    ];
    WorldAabb::from_points(camera.center.tier, corners).unwrap_or(WorldAabb {
        tier: camera.center.tier,
        min_x: camera.center.x,
        min_y: camera.center.y,
        max_x: camera.center.x,
        max_y: camera.center.y,
    })
}

fn reproject_aabb(bounds: WorldAabb, tier: ScaleTier) -> WorldAabb {
    let corners = [
        WorldPoint::new(bounds.tier, bounds.min_x, bounds.min_y),
        WorldPoint::new(bounds.tier, bounds.max_x, bounds.min_y),
        WorldPoint::new(bounds.tier, bounds.min_x, bounds.max_y),
        WorldPoint::new(bounds.tier, bounds.max_x, bounds.max_y),
    ];
    WorldAabb::from_points(tier, corners).unwrap_or(WorldAabb {
        tier,
        min_x: 0.0,
        min_y: 0.0,
        max_x: 0.0,
        max_y: 0.0,
    })
}
