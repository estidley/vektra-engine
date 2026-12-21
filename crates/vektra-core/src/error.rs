use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("stroke {0} was not found")]
    MissingStroke(u64),
    #[error("layer {0} was not found")]
    MissingLayer(u64),
    #[error("layer {0} is locked")]
    LayerLocked(u64),
    #[error("no active stroke")]
    NoActiveStroke,
    #[error("a stroke is already active")]
    StrokeAlreadyActive,
    #[error("`.vek` log is truncated or corrupt: {0}")]
    CorruptLog(String),
    #[error("unsupported `.vek` version {0}")]
    UnsupportedVersion(u16),
    #[error("I/O error: {0}")]
    Io(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;
