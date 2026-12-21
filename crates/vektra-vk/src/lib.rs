//! Direct Vulkan 1.1+ backend for vektra-engine.
//!
//! This crate talks to the GPU through `ash`. It is a graphics pipeline, not a
//! compute-shader Vello port. Shader sources live in `shaders/`.

pub mod cache;
pub mod device;
pub mod dirty;
pub mod error;
pub mod pass;
pub mod pipeline;
pub mod shaders;
pub mod surface;

#[cfg(target_os = "android")]
pub use surface::android;

pub use cache::{TileCache, TileKey};
pub use device::{vulkan_available, VkDeviceContext};
pub use dirty::{DirtyTracker, Rect};
pub use error::{Result, VkError};
pub use pipeline::StrokePipelineDesc;
pub use shaders::{STROKE_SDF_FRAG, STROKE_SDF_VERT};
pub use surface::{HeadlessSurface, PlatformSurface, WetInkTarget};
