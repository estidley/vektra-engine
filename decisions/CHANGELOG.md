# Changelog

Newest first. Do not rewrite history. If a decision changes, add a new entry and note what it supersedes.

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
