# Current snapshot

**Read this after `PLAN.md`.**

| Item | Status |
| --- | --- |
| Name | **vektra-engine** |
| Deployment kind | **`library-rust-native`** |
| Current phase | **Phase 1** — engine scaffold |
| License | **MITNC-1.0** (`LICENSE`), Copyright (c) 2026 Ethan Stidley |
| Scene graph | **`f64` scale-tiered** coordinates (`ScaleTier` `i32` exponent). Camera stores `log2_scale: f64`, tier-relative `center`, `rotation: f64`. Project to viewport-local `f32` only after `f64` tier math. |
| Curves / ribbons | **`kurbo`** cubic/quadratic spines + variable-width ribbons. GPU path is **analytical quadratic-Bezier SDF**, not tessellated fills as the retained representation. |
| Spatial culling | **`rstar`** R-tree **per scale tier**. Viewport query plus sub-pixel (`< 0.5 px`) reject. |
| Renderer | **Direct Vulkan 1.1+** via **`ash`**. TBDR-friendly render pass (`LOAD_OP_DONT_CARE`, transient attachments). **Not** compute-shader Vello. |
| Android wet ink | NDK **`AHardwareBuffer`** (`FRONT_BUFFER`) + **`ASurfaceControl`**, gated `#[cfg(target_os = "android")]`. |
| Document log | **`.vek` append-only event log** (`StrokeAdd`, `StrokeErase`, `StrokeTransform`, `LayerOp`, `CameraBookmark`). Undo/redo and future deterministic stroke-replay timelapse. |
| Export | SVG 1.1/2.0 now. Vector PDF and high-DPI PNG are interfaces until Phase 3. |
| Host ABI | C (`extern "C"`) + Android JNI. Packed `f32` stylus batches (`MotionEvent.getHistorical*`). |
| GitHub | https://github.com/estidley/vektra-engine |
| Handoff | `decisions/` + `docs/HANDOFF.md` — not chat history |

## Stack (`library-rust-native`)

Rust workspace (edition 2021): `vektra-core`, `vektra-vk`, `vektra-export`, `vektra-ffi`. Host apps (including the private Android studio) link `vektra-ffi`.

## Explicit non-goals (until a decision supersedes)

- Compute-shader Vello as the primary renderer
- Absolute `f32` world coordinates
- Raster-first document storage
- Shipping the Android UI from this repo
- Weakening MITNC-1.0
