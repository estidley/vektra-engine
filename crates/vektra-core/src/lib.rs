//! vektra-core: infinite-zoom vector painting primitives.

pub mod brush;
pub mod color;
pub mod coords;
pub mod document;
pub mod engine;
pub mod error;
pub mod shape;
pub mod spatial;
pub mod stylus;
pub mod vek;

pub use brush::{BrushParams, BrushPreset, SpineSeg, Stroke};
pub use color::Oklch;
pub use coords::{
    Camera, CameraBookmark, ScaleTier, Viewport, ViewportPoint, WorldAabb, WorldPoint,
};
pub use document::{BlendMode, Document, Layer};
pub use engine::Engine;
pub use error::{CoreError, Result};
pub use shape::{detect_quick_shape, QuickShape};
pub use spatial::SpatialIndex;
pub use stylus::{PressureCurve, StrokeSmoother, StylusSample};
pub use vek::{LayerOp, VekLog, VekOp, VEK_MAGIC, VEK_VERSION};
