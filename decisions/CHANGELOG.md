# Changelog

Newest first. Do not rewrite history. If a decision changes, add a new entry and note what it supersedes.

### 2026-12-20 — StrokeTransform deltas stay in the bounds tier

- **Context:** Review found `apply_transform` adding logged `dx`/`dy` after the centroid renormalized onto a different tier.
- **Decision(s):** `StrokeTransform` translation units remain the stroke bounds tier. Convert those deltas into the working centroid tier before applying the move.
- **Why:** A renormalized centroid must not change the world distance of a logged translate.
- **Implications:** Replay and `transform_stroke` keep using bounds-tier units. Do not treat renormalized centroid mantissas as the log unit.

### 2026-12-20 — Phase 1 review fixes for replay, log, and FFI

- **Context:** Scaffold review found correctness gaps in stroke transforms, `.vek` decode, undo/redo, and packed stylus timestamps.
- **Decision(s):**
  1. `StrokeTransform` replay applies translate in the stroke bounds tier, then `d_log2_scale` and `d_rotation` about the stroke centroid. Ribbon widths convert across sample tiers.
  2. `.vek` decode rejects a record count larger than the remaining payload and uses checked offsets.
  3. Failed edits keep the redo tail. Stroke layer id and per-sample camera scale are captured while the stroke is live.
  4. C ABI / JNI packed samples use stride 7, with the `u64` microsecond timestamp split across two `f32` bit lanes.
- **Why:** Infinite-zoom ink and a replayable log have to stay consistent across mixed tiers, undo, and Android historical events.
- **Implications:** Callers of `vektra_push_samples` must pass stride ≥ 7. Do not pack `timestamp_us` into a single `f32` value.



Entry shape:

```md
### YYYY-MM-DD — short title

- **Context:** why this came up.
- **Decision(s):** what is locked.
- **Why:** one or two sentences.
- **Implications:** what implementers must do / not do. Phase ID if relevant.
```

---

### 2026-12-20 — Phase 0/1 architecture locked

- **Context:** `vektra-engine` is a new standalone library. Phase 0/1 needs a frozen architecture before crate code lands.
- **Decision(s):**
  1. Scene graph uses **`f64` scale-tiered** coordinates. `ScaleTier` is an `i32` exponent. `WorldPoint` / `Camera` keep `f64` mantissas; viewport vertices become `f32` only after tier-relative projection. Target: stable ink past **10^15×** zoom.
  2. Spines are **`kurbo`** cubic/quadratic Beziers. Variable-width ribbons are built on the CPU for export and hit-testing. The GPU draws **analytical quadratic-Bezier SDF** stroke shaders.
  3. Culling uses an **`rstar`** R-tree **per scale tier**, including sub-pixel (`< 0.5 px`) rejection.
  4. Rendering is **Direct Vulkan 1.1+** through **`ash`**, with TBDR-friendly passes. Android wet ink targets NDK **`AHardwareBuffer`** front-buffer + **`ASurfaceControl`**. Compute-shader Vello is out.
  5. Persistence is a **`.vek` append-only event log** for undo/redo and later deterministic stroke-replay timelapse.
  6. License is **MITNC-1.0**.
- **Why:** Infinite zoom, stylus latency, and a replayable vector document cannot sit on `f32` rasters or a compute-only 2D stack.
- **Implications:** Phase 1 scaffolds these seams. Do not introduce a second coordinate system or a Vello backend without a new ADR. Deployment kind stays `library-rust-native`.

### 2026-12-20 — Playbook docs for a native Rust library

- **Context:** Ethan's project-playbook is `app-web` by default. This repo is a library.
- **Decision(s):**
  1. `PLAN.md` name is `vektra-engine`, deployment kind `library-rust-native`, current phase `Phase 1`.
  2. Handoff lives at `docs/HANDOFF.md` with **Current State**, **What Was Done**, and **Next Steps**, last-updated in America/Chicago, secrets by path only.
- **Why:** Incoming agents need the same read order without inheriting Railway/Prisma process.
- **Implications:** Do not add A1–D4 phase files. Keep CURRENT and CHANGELOG in `decisions/`.
