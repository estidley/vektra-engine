//! Document export: SVG now; PDF and PNG interfaces for later backends.

mod pdf;
mod png;
mod svg;

pub use pdf::{PdfExport, PdfExportRequest, UnimplementedPdf};
pub use png::{PngExport, PngExportRequest, UnimplementedPng};
pub use svg::{export_svg, SvgExportRequest};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("export backend is not implemented yet: {0}")]
    Unimplemented(&'static str),
    #[error("invalid export request: {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, ExportError>;
