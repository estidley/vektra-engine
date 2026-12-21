//! C ABI (and Android JNI) for vektra-engine.
//!
//! Packed stylus batches use stride 7:
//! `[x, y, pressure, tilt, azimuth, timestamp_us_lo_bits, timestamp_us_hi_bits]`.
//! Timestamp lanes are the raw `u32` halves of a `u64` microsecond clock, stored
//! as `f32` bits so historical MotionEvent times keep microsecond precision.

use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use vektra_core::{BrushPreset, Engine, Oklch, PressureCurve, StylusSample};
use vektra_export::{export_svg, SvgExportRequest};

static NEXT_HANDLE: AtomicU64 = AtomicU64::new(1);
static ENGINES: Mutex<Option<HashMap<u64, Engine>>> = Mutex::new(None);

fn with_engines<R>(f: impl FnOnce(&mut HashMap<u64, Engine>) -> R) -> R {
    let mut guard = ENGINES.lock().expect("engine mutex");
    if guard.is_none() {
        *guard = Some(HashMap::new());
    }
    f(guard.as_mut().unwrap())
}

fn with_engine<R>(handle: u64, f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
    with_engines(|map| map.get_mut(&handle).map(f))
}

fn timestamp_from_bits(lo: f32, hi: f32) -> u64 {
    u64::from(lo.to_bits()) | (u64::from(hi.to_bits()) << 32)
}

fn parse_samples(ptr: *const f32, count: usize, stride: usize) -> Option<Vec<StylusSample>> {
    if ptr.is_null() || stride < 7 {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    unsafe {
        for i in 0..count {
            let base = ptr.add(i * stride);
            out.push(StylusSample {
                x: *base,
                y: *base.add(1),
                pressure: *base.add(2),
                tilt: *base.add(3),
                azimuth: *base.add(4),
                timestamp_us: timestamp_from_bits(*base.add(5), *base.add(6)),
            });
        }
    }
    Some(out)
}

#[no_mangle]
pub extern "C" fn vektra_engine_create() -> u64 {
    let handle = NEXT_HANDLE.fetch_add(1, Ordering::Relaxed);
    with_engines(|map| {
        map.insert(handle, Engine::new());
    });
    handle
}

#[no_mangle]
pub extern "C" fn vektra_engine_destroy(handle: u64) -> c_int {
    with_engines(|map| if map.remove(&handle).is_some() { 0 } else { -1 })
}

#[no_mangle]
pub extern "C" fn vektra_set_viewport(handle: u64, width: f32, height: f32) -> c_int {
    with_engine(handle, |e| {
        e.set_viewport(width, height);
        0
    })
    .unwrap_or(-1)
}

/// Packed historical samples. `stride` is floats per sample (must be ≥ 7).
///
/// # Safety
/// `samples` must point to `count * stride` readable `f32`s.
#[no_mangle]
pub unsafe extern "C" fn vektra_push_samples(
    handle: u64,
    samples: *const f32,
    count: usize,
    stride: usize,
) -> c_int {
    let Some(batch) = parse_samples(samples, count, stride) else {
        return -2;
    };
    with_engine(handle, |e| match e.push_samples(&batch) {
        Ok(()) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_begin_stroke(handle: u64) -> c_int {
    with_engine(handle, |e| match e.begin_stroke() {
        Ok(()) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_end_stroke(handle: u64) -> c_int {
    with_engine(handle, |e| match e.end_stroke() {
        Ok(_) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_pinch_zoom(handle: u64, factor: f64) -> c_int {
    with_engine(handle, |e| {
        e.pinch_zoom(factor);
        0
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_pan(handle: u64, dx: f32, dy: f32) -> c_int {
    with_engine(handle, |e| {
        e.pan(dx, dy);
        0
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_rotate(handle: u64, radians: f64) -> c_int {
    with_engine(handle, |e| {
        e.rotate(radians);
        0
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_set_brush_preset(handle: u64, preset: c_int) -> c_int {
    let preset = match preset {
        0 => BrushPreset::FountainPen,
        1 => BrushPreset::TechnicalMonoline,
        2 => BrushPreset::TaperedBrushPen,
        3 => BrushPreset::GraphitePencil,
        4 => BrushPreset::DryInkBristle,
        5 => BrushPreset::SoftAirbrush,
        _ => return -2,
    };
    with_engine(handle, |e| {
        e.set_brush_preset(preset);
        0
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_set_pressure_curve(handle: u64, curve: c_int) -> c_int {
    let curve = match curve {
        0 => PressureCurve::Soft,
        1 => PressureCurve::Linear,
        2 => PressureCurve::Firm,
        _ => return -2,
    };
    with_engine(handle, |e| {
        e.set_pressure_curve(curve);
        0
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_set_color_srgb(handle: u64, r: u8, g: u8, b: u8, a: u8) -> c_int {
    with_engine(handle, |e| {
        e.color = Oklch::from_srgb_u8(r, g, b, a);
        0
    })
    .unwrap_or(-1)
}

/// # Safety
/// `name` must be null or a valid NUL-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn vektra_add_layer(handle: u64, name: *const c_char) -> c_int {
    let name = if name.is_null() {
        "Layer"
    } else {
        CStr::from_ptr(name).to_str().unwrap_or("Layer")
    };
    with_engine(handle, |e| match e.add_layer(name) {
        Ok(_) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_undo(handle: u64) -> c_int {
    with_engine(handle, |e| match e.undo() {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn vektra_redo(handle: u64) -> c_int {
    with_engine(handle, |e| match e.redo() {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -3,
    })
    .unwrap_or(-1)
}

/// Write `.vek` bytes into `out`. Returns byte length, or negative on error.
///
/// # Safety
/// `out` must be writable for `out_cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn vektra_save_vek(handle: u64, out: *mut u8, out_cap: usize) -> isize {
    let bytes = match with_engine(handle, |e| e.save_vek()) {
        Some(Ok(b)) => b,
        _ => return -1,
    };
    if out.is_null() || out_cap < bytes.len() {
        return bytes.len() as isize;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
    bytes.len() as isize
}

/// Replace engine state from a `.vek` blob.
///
/// # Safety
/// `bytes` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn vektra_load_vek(handle: u64, bytes: *const u8, len: usize) -> c_int {
    if bytes.is_null() {
        return -2;
    }
    let slice = std::slice::from_raw_parts(bytes, len);
    match Engine::load_vek(slice) {
        Ok(engine) => with_engines(|map| {
            if let std::collections::hash_map::Entry::Occupied(mut slot) = map.entry(handle) {
                slot.insert(engine);
                0
            } else {
                -1
            }
        }),
        Err(_) => -3,
    }
}

/// Export SVG into a newly allocated C string. Free with [`vektra_string_free`].
#[no_mangle]
pub extern "C" fn vektra_export_svg(handle: u64) -> *mut c_char {
    let svg = with_engine(handle, |e| {
        export_svg(
            &e.document,
            &SvgExportRequest {
                camera: e.camera,
                viewport: e.viewport,
                background: Some("#ffffff".into()),
            },
        )
    });
    match svg {
        Some(Ok(text)) => CString::new(text)
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut()),
        _ => std::ptr::null_mut(),
    }
}

/// # Safety
/// `ptr` must have been returned by [`vektra_export_svg`] and not already freed.
#[no_mangle]
pub unsafe extern "C" fn vektra_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

#[no_mangle]
pub extern "C" fn vektra_vk_available() -> c_int {
    if vektra_vk::vulkan_available() {
        1
    } else {
        0
    }
}

#[cfg(target_os = "android")]
pub mod android_jni {
    use super::*;
    use jni::objects::{JClass, JFloatArray};
    use jni::sys::{jfloat, jlong};
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_estidley_vektra_EngineNative_create(
        _env: JNIEnv,
        _class: JClass,
    ) -> jlong {
        vektra_engine_create() as jlong
    }

    #[no_mangle]
    pub extern "system" fn Java_com_estidley_vektra_EngineNative_destroy(
        _env: JNIEnv,
        _class: JClass,
        handle: jlong,
    ) {
        let _ = vektra_engine_destroy(handle as u64);
    }

    /// `packed` is MotionEvent historical samples flattened as stride-7 floats.
    #[no_mangle]
    pub extern "system" fn Java_com_estidley_vektra_EngineNative_pushSamples(
        env: JNIEnv,
        _class: JClass,
        handle: jlong,
        packed: JFloatArray,
    ) -> i32 {
        let len = match env.get_array_length(&packed) {
            Ok(n) => n as usize,
            Err(_) => return -2,
        };
        let mut buf = vec![0.0f32; len];
        if env.get_float_array_region(&packed, 0, &mut buf).is_err() {
            return -2;
        }
        if len % 7 != 0 {
            return -2;
        }
        unsafe { vektra_push_samples(handle as u64, buf.as_ptr(), len / 7, 7) }
    }

    #[allow(dead_code)]
    fn _keep_jfloat(_: jfloat) {}
}
