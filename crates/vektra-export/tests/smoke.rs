use vektra_core::{Engine, StylusSample};
use vektra_export::{export_svg, SvgExportRequest};

#[test]
fn svg_export_emits_projected_ribbon() {
    let mut engine = Engine::new();
    engine.set_viewport(640.0, 480.0);
    engine.begin_stroke().unwrap();
    engine
        .push_samples(&[
            StylusSample::new(40.0, 50.0, 0.6, 1_000),
            StylusSample::new(80.0, 90.0, 0.8, 8_000),
            StylusSample::new(130.0, 70.0, 0.5, 16_000),
        ])
        .unwrap();
    engine.end_stroke().unwrap();

    let svg = export_svg(
        &engine.document,
        &SvgExportRequest {
            camera: engine.camera,
            viewport: engine.viewport,
            background: Some("#ffffff".into()),
        },
    )
    .unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("<path"));
    assert!(svg.contains("fill="));
    assert!(svg.contains("</svg>"));
    assert!(svg.contains("mix-blend-mode:"));
}
