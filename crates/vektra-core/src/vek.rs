//! Append-only `.vek` event log (`VEK1` + length-prefixed postcard records).

use serde::{Deserialize, Serialize};

use crate::brush::Stroke;
use crate::coords::{Camera, CameraBookmark, WorldPoint};
use crate::document::{BlendMode, Layer};
use crate::error::{CoreError, Result};

pub const VEK_MAGIC: &[u8; 4] = b"VEK1";
pub const VEK_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LayerOp {
    Create { layer: Layer },
    Delete { layer_id: u64 },
    SetOpacity { layer_id: u64, opacity: f32 },
    SetVisible { layer_id: u64, visible: bool },
    SetLock { layer_id: u64, locked: bool },
    SetBlend { layer_id: u64, blend: BlendMode },
    Reorder { layer_id: u64, to_index: usize },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum VekOp {
    StrokeAdd {
        stroke: Stroke,
    },
    StrokeErase {
        stroke_id: u64,
    },
    StrokeTransform {
        stroke_id: u64,
        dx: f64,
        dy: f64,
        d_log2_scale: f64,
        d_rotation: f64,
    },
    LayerOp {
        op: LayerOp,
    },
    CameraBookmark {
        bookmark: CameraBookmark,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VekLog {
    pub ops: Vec<VekOp>,
}

impl VekLog {
    pub fn new() -> Self {
        Self { ops: Vec::new() }
    }

    pub fn append(&mut self, op: VekOp) {
        self.ops.push(op);
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        out.extend_from_slice(VEK_MAGIC);
        out.extend_from_slice(&VEK_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.ops.len() as u32).to_le_bytes());
        for op in &self.ops {
            let payload = postcard::to_allocvec(op)
                .map_err(|e| CoreError::CorruptLog(format!("encode: {e}")))?;
            out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            out.extend_from_slice(&payload);
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 10 {
            return Err(CoreError::CorruptLog("header too short".into()));
        }
        if &bytes[0..4] != VEK_MAGIC {
            return Err(CoreError::CorruptLog("bad magic".into()));
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != VEK_VERSION {
            return Err(CoreError::UnsupportedVersion(version));
        }
        let count = u32::from_le_bytes(bytes[6..10].try_into().unwrap()) as usize;
        // Each record needs a 4-byte length prefix, so a hostile count cannot
        // reserve more slots than the remaining payload could possibly hold.
        let remaining = bytes.len().saturating_sub(10);
        if count > remaining / 4 {
            return Err(CoreError::CorruptLog(
                "record count exceeds payload".into(),
            ));
        }
        let mut offset = 10usize;
        let mut ops = Vec::new();
        for _ in 0..count {
            let len_end = offset
                .checked_add(4)
                .ok_or_else(|| CoreError::CorruptLog("truncated record length".into()))?;
            if len_end > bytes.len() {
                return Err(CoreError::CorruptLog("truncated record length".into()));
            }
            let len = u32::from_le_bytes(bytes[offset..len_end].try_into().unwrap()) as usize;
            offset = len_end;
            let payload_end = offset
                .checked_add(len)
                .ok_or_else(|| CoreError::CorruptLog("truncated record payload".into()))?;
            if payload_end > bytes.len() {
                return Err(CoreError::CorruptLog("truncated record payload".into()));
            }
            let op: VekOp = postcard::from_bytes(&bytes[offset..payload_end])
                .map_err(|e| CoreError::CorruptLog(format!("decode: {e}")))?;
            ops.push(op);
            offset = payload_end;
        }
        Ok(Self { ops })
    }
}

/// Affine helper used when applying `StrokeTransform` (translate in stroke-tier units).
pub fn transform_point(p: WorldPoint, dx: f64, dy: f64) -> WorldPoint {
    p.translated(dx, dy)
}

pub fn bookmark_camera(name: impl Into<String>, camera: Camera) -> CameraBookmark {
    CameraBookmark {
        name: name.into(),
        camera,
    }
}
