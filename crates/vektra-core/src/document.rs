//! Multi-layer document with opacity, visibility, lock, blend, and zoom bookmarks.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::brush::Stroke;
use crate::coords::CameraBookmark;
use crate::error::{CoreError, Result};
use crate::spatial::SpatialIndex;
use crate::vek::{LayerOp, VekLog, VekOp};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub opacity: f32,
    pub visible: bool,
    pub locked: bool,
    pub blend: BlendMode,
}

impl Layer {
    pub fn new(id: u64, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            opacity: 1.0,
            visible: true,
            locked: false,
            blend: BlendMode::Normal,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub layers: Vec<Layer>,
    pub strokes: BTreeMap<u64, Stroke>,
    pub bookmarks: Vec<CameraBookmark>,
    pub log: VekLog,
    pub index: SpatialIndex,
    next_layer_id: u64,
    next_stroke_id: u64,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    pub fn new() -> Self {
        let mut doc = Self {
            layers: Vec::new(),
            strokes: BTreeMap::new(),
            bookmarks: Vec::new(),
            log: VekLog::new(),
            index: SpatialIndex::new(),
            next_layer_id: 1,
            next_stroke_id: 1,
        };
        let layer = Layer::new(1, "Layer 1");
        doc.next_layer_id = 2;
        doc.layers.push(layer.clone());
        doc.log.append(VekOp::LayerOp {
            op: LayerOp::Create { layer },
        });
        doc
    }

    pub fn alloc_stroke_id(&mut self) -> Result<u64> {
        let id = self.next_stroke_id;
        self.next_stroke_id = id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptLog("stroke id space exhausted".into()))?;
        Ok(id)
    }

    pub fn layer(&self, id: u64) -> Result<&Layer> {
        self.layers
            .iter()
            .find(|l| l.id == id)
            .ok_or(CoreError::MissingLayer(id))
    }

    pub fn layer_mut(&mut self, id: u64) -> Result<&mut Layer> {
        self.layers
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or(CoreError::MissingLayer(id))
    }

    pub fn active_layer_id(&self) -> u64 {
        self.layers
            .iter()
            .rev()
            .find(|l| l.visible && !l.locked)
            .or_else(|| self.layers.last())
            .map(|l| l.id)
            .unwrap_or(1)
    }

    pub fn apply(&mut self, op: VekOp) -> Result<()> {
        match &op {
            VekOp::StrokeAdd { stroke } => {
                self.layer(stroke.layer_id)?;
                if let Some(next) = stroke.id.checked_add(1) {
                    self.next_stroke_id = self.next_stroke_id.max(next);
                }
                self.index.insert_stroke(stroke);
                self.strokes.insert(stroke.id, stroke.clone());
            }
            VekOp::StrokeErase { stroke_id } => {
                self.strokes
                    .remove(stroke_id)
                    .ok_or(CoreError::MissingStroke(*stroke_id))?;
                self.rebuild_index();
            }
            VekOp::StrokeTransform {
                stroke_id,
                dx,
                dy,
                d_log2_scale,
                d_rotation,
            } => {
                let stroke = self
                    .strokes
                    .get_mut(stroke_id)
                    .ok_or(CoreError::MissingStroke(*stroke_id))?;
                stroke.apply_transform(*dx, *dy, *d_log2_scale, *d_rotation);
                self.rebuild_index();
            }
            VekOp::LayerOp { op } => self.apply_layer_op(op.clone())?,
            VekOp::CameraBookmark { bookmark } => {
                self.bookmarks.retain(|b| b.name != bookmark.name);
                self.bookmarks.push(bookmark.clone());
            }
        }
        self.log.append(op);
        Ok(())
    }

    fn apply_layer_op(&mut self, op: LayerOp) -> Result<()> {
        match op {
            LayerOp::Create { layer } => {
                if let Some(next) = layer.id.checked_add(1) {
                    self.next_layer_id = self.next_layer_id.max(next);
                }
                if !self.layers.iter().any(|l| l.id == layer.id) {
                    self.layers.push(layer);
                }
            }
            LayerOp::Delete { layer_id } => {
                self.layers.retain(|l| l.id != layer_id);
                self.strokes.retain(|_, s| s.layer_id != layer_id);
                self.rebuild_index();
            }
            LayerOp::SetOpacity { layer_id, opacity } => {
                self.layer_mut(layer_id)?.opacity = opacity.clamp(0.0, 1.0);
            }
            LayerOp::SetVisible { layer_id, visible } => {
                self.layer_mut(layer_id)?.visible = visible;
            }
            LayerOp::SetLock { layer_id, locked } => {
                self.layer_mut(layer_id)?.locked = locked;
            }
            LayerOp::SetBlend { layer_id, blend } => {
                self.layer_mut(layer_id)?.blend = blend;
            }
            LayerOp::Reorder { layer_id, to_index } => {
                let from = self
                    .layers
                    .iter()
                    .position(|l| l.id == layer_id)
                    .ok_or(CoreError::MissingLayer(layer_id))?;
                let layer = self.layers.remove(from);
                let idx = to_index.min(self.layers.len());
                self.layers.insert(idx, layer);
            }
        }
        Ok(())
    }

    pub fn rebuild_from_log(log: &VekLog) -> Result<Self> {
        let mut doc = Self {
            layers: Vec::new(),
            strokes: BTreeMap::new(),
            bookmarks: Vec::new(),
            log: VekLog::new(),
            index: SpatialIndex::new(),
            next_layer_id: 1,
            next_stroke_id: 1,
        };
        for op in &log.ops {
            doc.apply(op.clone())?;
        }
        Ok(doc)
    }

    pub fn rebuild_index(&mut self) {
        self.index.rebuild(self.strokes.values());
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> Result<u64> {
        let id = self.next_layer_id;
        self.next_layer_id = id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptLog("layer id space exhausted".into()))?;
        let layer = Layer::new(id, name);
        self.apply(VekOp::LayerOp {
            op: LayerOp::Create { layer },
        })?;
        Ok(id)
    }
}
