use vektra_core::{Camera, Engine, StylusSample, Viewport, ViewportPoint, WorldPoint};

#[test]
fn f64_scale_tier_holds_at_1e15_zoom() {
    let mut camera = Camera::new();
    camera.log2_scale = 1.0e15f64.log2();
    // Park the camera far from the origin so absolute f64/f32 would lose the pixel grid.
    camera.center = WorldPoint::from_xy(1.0e12, -4.0e11);
    let viewport = Viewport::new(1920.0, 1080.0);

    let origin = camera.project(camera.center, viewport);
    assert!((origin.x - 960.0).abs() < 0.01);
    assert!((origin.y - 540.0).abs() < 0.01);

    let world_per_px = camera.world_per_pixel();
    let neighbor = camera.center.translated(world_per_px, 0.0);
    let projected = camera.project(neighbor, viewport);
    assert!(
        (projected.x - origin.x - 1.0).abs() < 0.05,
        "1 px step at 1e15 zoom drifted: {} vs {}",
        projected.x,
        origin.x + 1.0
    );

    let back = camera.unproject(
        ViewportPoint {
            x: projected.x,
            y: projected.y,
        },
        viewport,
    );
    let (dx, _) = back.delta_in_tier(neighbor);
    assert!(dx.abs() < world_per_px * 0.1);
}

#[test]
fn vek_log_round_trip_preserves_stroke() {
    let mut engine = Engine::new();
    engine.set_viewport(800.0, 600.0);
    engine.begin_stroke().unwrap();
    let samples = [
        StylusSample::new(100.0, 120.0, 0.4, 1_000),
        StylusSample::new(140.0, 160.0, 0.7, 9_000),
        StylusSample::new(190.0, 150.0, 0.5, 17_000),
        StylusSample::new(240.0, 200.0, 0.8, 25_000),
    ];
    engine.push_samples(&samples).unwrap();
    engine.end_stroke().unwrap();
    assert_eq!(engine.document.strokes.len(), 1);

    let bytes = engine.save_vek().unwrap();
    assert!(bytes.starts_with(b"VEK1"));
    let loaded = Engine::load_vek(&bytes).unwrap();
    assert_eq!(loaded.document.strokes.len(), 1);
    let original = engine.document.strokes.values().next().unwrap();
    let restored = loaded.document.strokes.values().next().unwrap();
    assert_eq!(original.samples.len(), restored.samples.len());
    assert_eq!(original.ribbon.len(), restored.ribbon.len());
    assert_eq!(loaded.document.log.ops.len(), engine.document.log.ops.len());
}

#[test]
fn stroke_translate_uses_bounds_tier_units() {
    let mut engine = Engine::new();
    engine.set_viewport(800.0, 600.0);
    engine.begin_stroke().unwrap();
    engine
        .push_samples(&[
            StylusSample::new(100.0, 120.0, 0.5, 1_000),
            StylusSample::new(180.0, 160.0, 0.5, 9_000),
        ])
        .unwrap();
    let id = engine.end_stroke().unwrap().unwrap();
    let before = engine.document.strokes[&id].samples[0].world;
    let tier = engine.document.strokes[&id].bounds.tier;
    engine.transform_stroke(id, 1.0, 0.0).unwrap();
    let after = engine.document.strokes[&id].samples[0].world;
    let origin = WorldPoint {
        tier,
        x: 0.0,
        y: 0.0,
    };
    let (bx, by) = before.delta_in_tier(origin);
    let (ax, ay) = after.delta_in_tier(origin);
    assert!((ax - bx - 1.0).abs() < 1.0e-9, "dx {ax} vs {}", bx + 1.0);
    assert!((ay - by).abs() < 1.0e-9);
}

#[test]
fn vek_decoder_rejects_oversized_record_count() {
    let mut bytes = b"VEK1".to_vec();
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(vektra_core::VekLog::decode(&bytes).is_err());
}
