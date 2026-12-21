//! Session façade: camera, live stroke, undo/redo, `.vek` save/load.

use crate::brush::{BrushParams, BrushPreset, Stroke};
use crate::color::Oklch;
use crate::coords::{Camera, CameraBookmark, Viewport};
use crate::document::{BlendMode, Document};
use crate::error::{CoreError, Result};
use crate::shape::{detect_quick_shape, QuickShape};
use crate::stylus::{PressureCurve, StrokeSmoother, StylusSample};
use crate::vek::{LayerOp, VekLog, VekOp};

pub struct Engine {
    pub document: Document,
    pub camera: Camera,
    pub viewport: Viewport,
    pub brush: BrushParams,
    pub color: Oklch,
    smoother: StrokeSmoother,
    live: Vec<crate::stylus::SmoothedSample>,
    drawing: bool,
    drawing_layer: Option<u64>,
    undo_cursor: usize,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        let document = Document::new();
        let undo_cursor = document.log.ops.len();
        Self {
            document,
            camera: Camera::new(),
            viewport: Viewport::new(1920.0, 1080.0),
            brush: BrushPreset::FountainPen.params(),
            color: Oklch::from_srgb_u8(20, 20, 24, 255),
            smoother: StrokeSmoother::new(PressureCurve::Linear, None),
            live: Vec::new(),
            drawing: false,
            drawing_layer: None,
            undo_cursor,
        }
    }

    pub fn set_viewport(&mut self, width: f32, height: f32) {
        self.viewport = Viewport::new(width.max(1.0), height.max(1.0));
    }

    pub fn set_brush_preset(&mut self, preset: BrushPreset) {
        self.brush = preset.params();
    }

    pub fn set_pressure_curve(&mut self, curve: PressureCurve) {
        self.smoother.curve = curve;
    }

    pub fn set_pull_string(&mut self, radius_px: Option<f32>) {
        self.smoother = StrokeSmoother::new(self.smoother.curve, radius_px);
    }

    pub fn pinch_zoom(&mut self, factor: f64) {
        self.camera.zoom_by(factor);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.camera.pan_pixels(dx, dy);
    }

    pub fn rotate(&mut self, radians: f64) {
        self.camera.rotate_by(radians);
    }

    pub fn begin_stroke(&mut self) -> Result<()> {
        if self.drawing {
            return Err(CoreError::StrokeAlreadyActive);
        }
        let layer_id = self.document.active_layer_id();
        if self.document.layer(layer_id)?.locked {
            return Err(CoreError::LayerLocked(layer_id));
        }
        self.smoother.reset();
        self.live.clear();
        self.drawing = true;
        self.drawing_layer = Some(layer_id);
        Ok(())
    }

    pub fn push_samples(&mut self, samples: &[StylusSample]) -> Result<()> {
        if !self.drawing {
            return Err(CoreError::NoActiveStroke);
        }
        for sample in samples {
            if let Some(smoothed) = self.smoother.push(*sample, &self.camera, self.viewport) {
                self.live.push(smoothed);
            }
        }
        Ok(())
    }

    pub fn end_stroke(&mut self) -> Result<Option<u64>> {
        if !self.drawing {
            return Err(CoreError::NoActiveStroke);
        }
        self.drawing = false;
        if let Some(sample) = self.smoother.flush() {
            self.live.push(sample);
        }
        let layer_id = self
            .drawing_layer
            .take()
            .unwrap_or_else(|| self.document.active_layer_id());
        if self.live.is_empty() {
            return Ok(None);
        }
        let id = self.document.alloc_stroke_id()?;
        let stroke = Stroke::from_samples(id, layer_id, self.brush, self.color, &self.live)
            .ok_or_else(|| CoreError::CorruptLog("empty stroke".into()))?;
        self.commit(VekOp::StrokeAdd { stroke })?;
        self.live.clear();
        Ok(Some(id))
    }

    pub fn detect_quick_shape(&self) -> Option<QuickShape> {
        detect_quick_shape(&self.live)
    }

    pub fn erase_stroke(&mut self, stroke_id: u64) -> Result<()> {
        self.commit(VekOp::StrokeErase { stroke_id })
    }

    pub fn transform_stroke(&mut self, stroke_id: u64, dx: f64, dy: f64) -> Result<()> {
        self.commit(VekOp::StrokeTransform {
            stroke_id,
            dx,
            dy,
            d_log2_scale: 0.0,
            d_rotation: 0.0,
        })
    }

    pub fn add_layer(&mut self, name: &str) -> Result<u64> {
        let redo_tail = self.take_redo_tail();
        match self.document.add_layer(name) {
            Ok(id) => {
                self.undo_cursor = self.document.log.ops.len();
                Ok(id)
            }
            Err(err) => {
                self.restore_redo_tail(redo_tail);
                Err(err)
            }
        }
    }

    pub fn set_layer_opacity(&mut self, layer_id: u64, opacity: f32) -> Result<()> {
        self.layer_op(LayerOp::SetOpacity { layer_id, opacity })
    }

    pub fn set_layer_visible(&mut self, layer_id: u64, visible: bool) -> Result<()> {
        self.layer_op(LayerOp::SetVisible { layer_id, visible })
    }

    pub fn set_layer_lock(&mut self, layer_id: u64, locked: bool) -> Result<()> {
        self.layer_op(LayerOp::SetLock { layer_id, locked })
    }

    pub fn set_layer_blend(&mut self, layer_id: u64, blend: BlendMode) -> Result<()> {
        self.layer_op(LayerOp::SetBlend { layer_id, blend })
    }

    fn layer_op(&mut self, op: LayerOp) -> Result<()> {
        self.commit(VekOp::LayerOp { op })
    }

    pub fn add_bookmark(&mut self, name: &str) -> Result<()> {
        self.commit(VekOp::CameraBookmark {
            bookmark: CameraBookmark {
                name: name.to_string(),
                camera: self.camera,
            },
        })
    }

    pub fn undo(&mut self) -> Result<bool> {
        if self.undo_cursor <= 1 {
            return Ok(false);
        }
        self.undo_cursor -= 1;
        self.replay_to_cursor()?;
        Ok(true)
    }

    pub fn redo(&mut self) -> Result<bool> {
        if self.undo_cursor >= self.document.log.ops.len() {
            return Ok(false);
        }
        self.undo_cursor += 1;
        self.replay_to_cursor()?;
        Ok(true)
    }

    fn commit(&mut self, op: VekOp) -> Result<()> {
        let redo_tail = self.take_redo_tail();
        match self.document.apply(op) {
            Ok(()) => {
                self.undo_cursor = self.document.log.ops.len();
                Ok(())
            }
            Err(err) => {
                self.restore_redo_tail(redo_tail);
                Err(err)
            }
        }
    }

    fn take_redo_tail(&mut self) -> Vec<VekOp> {
        if self.undo_cursor < self.document.log.ops.len() {
            self.document.log.ops.split_off(self.undo_cursor)
        } else {
            Vec::new()
        }
    }

    fn restore_redo_tail(&mut self, tail: Vec<VekOp>) {
        self.document.log.ops.extend(tail);
    }

    fn replay_to_cursor(&mut self) -> Result<()> {
        let prefix = VekLog {
            ops: self.document.log.ops[..self.undo_cursor].to_vec(),
        };
        let log_full = self.document.log.clone();
        self.document = Document::rebuild_from_log(&prefix)?;
        self.document.log = log_full;
        Ok(())
    }

    pub fn save_vek(&self) -> Result<Vec<u8>> {
        let mut log = self.document.log.clone();
        log.ops.truncate(self.undo_cursor);
        log.encode()
    }

    pub fn load_vek(bytes: &[u8]) -> Result<Self> {
        let log = VekLog::decode(bytes)?;
        let document = Document::rebuild_from_log(&log)?;
        let undo_cursor = document.log.ops.len();
        Ok(Self {
            document,
            camera: Camera::new(),
            viewport: Viewport::new(1920.0, 1080.0),
            brush: BrushPreset::FountainPen.params(),
            color: Oklch::from_srgb_u8(20, 20, 24, 255),
            smoother: StrokeSmoother::new(PressureCurve::Linear, None),
            live: Vec::new(),
            drawing: false,
            drawing_layer: None,
            undo_cursor,
        })
    }

    pub fn visible_stroke_ids(&self) -> Vec<u64> {
        self.document
            .index
            .query_visible(&self.document.strokes, &self.camera, self.viewport)
    }
}
