//! High-DPI PNG export interface (rasterizer lands in Phase 3).

use vektra_core::{Camera, Document};

use crate::{ExportError, Result};

#[derive(Clone, Debug)]
pub struct PngExportRequest {
    pub camera: Camera,
    pub width: u32,
    pub height: u32,
    pub dpi: f32,
}

pub trait PngExport {
    fn export_png(&self, document: &Document, request: &PngExportRequest) -> Result<Vec<u8>>;
}

#[derive(Debug, Default)]
pub struct UnimplementedPng;

impl PngExport for UnimplementedPng {
    fn export_png(&self, _document: &Document, request: &PngExportRequest) -> Result<Vec<u8>> {
        if request.width == 0 || request.height == 0 {
            return Err(ExportError::Invalid("PNG size must be non-zero".into()));
        }
        Err(ExportError::Unimplemented("high-DPI PNG"))
    }
}
