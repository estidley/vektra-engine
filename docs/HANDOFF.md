# HANDOFF

Last updated: 2026-12-20 20:19 CST (America/Chicago)

Secrets rule: reference secrets **by path only**. Never paste secret values into this file, chat, commits, or CI logs.

## Current State

Phase 1 scaffold is on `cursor/phase-0-1-engine-scaffold-3341`, targeting `main`. The workspace builds as a `library-rust-native` engine: `vektra-core`, `vektra-vk`, `vektra-export`, `vektra-ffi`. Architecture is locked in [`decisions/CURRENT.md`](../decisions/CURRENT.md). Desktop `cargo check` does not require a Vulkan device or the Android NDK.

## What Was Done

- Phase 0: MITNC-1.0 `LICENSE`, playbook docs, Cargo workspace, GitHub CI (`cargo check`, `clippy -D warnings`, `test`).
- Phase 1 core: `f64` scale tiers, camera projection, `rstar` per-tier culling, One-Euro + pull-string + pressure curves, six brush presets, OKLCH, layers/bookmarks, QuickShape stub, append-only `.vek` log with undo/redo.
- Vulkan architecture: `ash` device bootstrap, TBDR render-pass helpers, SDF shader sources, tile cache, dirty rects, Android `AHardwareBuffer` / `ASurfaceControl` behind `cfg`.
- SVG exporter plus PDF/PNG traits. C ABI + Android JNI stubs.
- Smoke tests: 10^15× `f64` precision, `.vek` round-trip, SVG path emission.
- Re-exported `UnimplementedPdf` / `UnimplementedPng` so CI clippy `-D warnings` on rustc 1.100 stays clean.
- Review fixes: tier-aware stroke translate/ribbon widths, logged scale/rotation replay, `.vek` decoder bounds, undo/redo kept across failed edits, stroke layer and width captured at sample time, pull-string release flush, FFI timestamps as split `u64` bits, Vulkan/Android handle cleanup, tile keys in tier units, SVG `mix-blend-mode`, signed QuickShape arc sweep.
- Follow-up: logged `dx`/`dy` stay in the stroke bounds tier even when the centroid renormalizes onto another tier.

## Next Steps

- Phase 2: compile SDF shaders to SPIR-V, present retained tiles on a real swapchain, and wire Android front-buffer wet ink on device.
- Phase 3: implement Vector PDF and high-DPI PNG writers behind the existing export traits.
- Keep CHANGELOG append-only. Do not switch to Vello or absolute `f32` world coordinates.
