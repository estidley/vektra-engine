//! Vector PDF export interface (writer lands in Phase 3).

use vektra_core::{Camera, Document, Viewport};

use crate::{ExportError, Result};

#[derive(Clone, Debug)]
pub struct PdfExportRequest {
    pub camera: Camera,
    pub viewport: Viewport,
}

pub trait PdfExport {
    fn export_pdf(&self, document: &Document, request: &PdfExportRequest) -> Result<Vec<u8>>;
}

/// Placeholder backend so hosts can compile against the trait today.
#[derive(Debug, Default)]
pub struct UnimplementedPdf;

impl PdfExport for UnimplementedPdf {
    fn export_pdf(&self, _document: &Document, _request: &PdfExportRequest) -> Result<Vec<u8>> {
        Err(ExportError::Unimplemented("vector PDF"))
    }
}
