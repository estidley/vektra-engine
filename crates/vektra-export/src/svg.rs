//! SVG 1.1 / 2.0 exporter. Ribbons are projected into viewport space.

use vektra_core::{Camera, Document, Viewport};

use crate::Result;

#[derive(Clone, Debug)]
pub struct SvgExportRequest {
    pub camera: Camera,
    pub viewport: Viewport,
    pub background: Option<String>,
}

impl Default for SvgExportRequest {
    fn default() -> Self {
        Self {
            camera: Camera::new(),
            viewport: Viewport::new(1920.0, 1080.0),
            background: Some("#ffffff".into()),
        }
    }
}

pub fn export_svg(document: &Document, request: &SvgExportRequest) -> Result<String> {
    let w = request.viewport.width;
    let h = request.viewport.height;
    let mut out = String::new();
    out.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    out.push('\n');
    out.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
    ));
    out.push('\n');
    if let Some(bg) = &request.background {
        out.push_str(&format!(
            r#"  <rect width="100%" height="100%" fill="{bg}"/>"#
        ));
        out.push('\n');
    }
    for layer in &document.layers {
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let blend = css_blend(layer.blend);
        out.push_str(&format!(
            r#"  <g id="layer-{id}" opacity="{opacity}" style="mix-blend-mode:{blend}" data-blend="{blend}">"#,
            id = layer.id,
            opacity = layer.opacity,
            blend = blend
        ));
        out.push('\n');
        let mut ids: Vec<u64> = document
            .strokes
            .values()
            .filter(|s| s.layer_id == layer.id)
            .map(|s| s.id)
            .collect();
        ids.sort_unstable();
        for id in ids {
            let stroke = &document.strokes[&id];
            if stroke.ribbon.len() < 2 {
                continue;
            }
            let mut d = String::new();
            for (i, p) in stroke.ribbon.iter().enumerate() {
                let vp = request.camera.project(*p, request.viewport);
                if i == 0 {
                    d.push_str(&format!("M {:.3} {:.3} ", vp.x, vp.y));
                } else {
                    d.push_str(&format!("L {:.3} {:.3} ", vp.x, vp.y));
                }
            }
            d.push('Z');
            let opacity = stroke.brush.opacity * stroke.color.a;
            out.push_str(&format!(
                r#"    <path d="{d}" fill="{fill}" fill-opacity="{opacity:.3}" stroke="none"/>"#,
                fill = stroke.color.css_hex(),
            ));
            out.push('\n');
        }
        out.push_str("  </g>\n");
    }
    out.push_str("</svg>\n");
    Ok(out)
}

fn css_blend(mode: vektra_core::BlendMode) -> &'static str {
    match mode {
        vektra_core::BlendMode::Normal => "normal",
        vektra_core::BlendMode::Multiply => "multiply",
        vektra_core::BlendMode::Screen => "screen",
        vektra_core::BlendMode::Overlay => "overlay",
        vektra_core::BlendMode::Darken => "darken",
        vektra_core::BlendMode::Lighten => "lighten",
    }
}
