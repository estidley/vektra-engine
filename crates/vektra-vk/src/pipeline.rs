//! Stroke SDF graphics pipeline descriptor (SPIR-V compile is a host/build step).

use ash::vk;

use crate::pass::{color_attachment_ref, tbdr_color_attachment};
use crate::shaders::{STROKE_SDF_FRAG, STROKE_SDF_VERT};

#[derive(Clone, Copy)]
pub struct StrokePipelineDesc {
    pub vert_glsl: &'static str,
    pub frag_glsl: &'static str,
    pub color_format: vk::Format,
}

impl Default for StrokePipelineDesc {
    fn default() -> Self {
        Self {
            vert_glsl: STROKE_SDF_VERT,
            frag_glsl: STROKE_SDF_FRAG,
            color_format: vk::Format::R8G8B8A8_UNORM,
        }
    }
}

/// Vertex layout: pos, p0, p1, p2, half_width, color.
pub fn stroke_vertex_bindings() -> [vk::VertexInputBindingDescription; 1] {
    [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride((2 + 2 + 2 + 2 + 1 + 4) * 4)
        .input_rate(vk::VertexInputRate::VERTEX)]
}

pub fn stroke_vertex_attributes() -> [vk::VertexInputAttributeDescription; 6] {
    [
        attr(0, 0, vk::Format::R32G32_SFLOAT),
        attr(1, 8, vk::Format::R32G32_SFLOAT),
        attr(2, 16, vk::Format::R32G32_SFLOAT),
        attr(3, 24, vk::Format::R32G32_SFLOAT),
        attr(4, 32, vk::Format::R32_SFLOAT),
        attr(5, 36, vk::Format::R32G32B32A32_SFLOAT),
    ]
}

fn attr(location: u32, offset: u32, format: vk::Format) -> vk::VertexInputAttributeDescription {
    vk::VertexInputAttributeDescription::default()
        .location(location)
        .binding(0)
        .format(format)
        .offset(offset)
}

/// Build a TBDR render pass. Requires a live device.
///
/// # Safety
/// `device` must be a valid Vulkan device.
pub unsafe fn create_tbdr_render_pass(
    device: &ash::Device,
    format: vk::Format,
) -> crate::error::Result<vk::RenderPass> {
    let attachments = [tbdr_color_attachment(format)];
    let color_ref = color_attachment_ref();
    let color_refs = [color_ref];
    let subpass = vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&color_refs);
    let subpasses = [subpass];
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpasses);
    Ok(device.create_render_pass(&info, None)?)
}
