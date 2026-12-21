# PLAN — read this first

> **Any AI (Cursor, Claude, Grok, Cloud Agent, other):** read this file → [`decisions/CURRENT.md`](./decisions/CURRENT.md) → [`docs/HANDOFF.md`](./docs/HANDOFF.md). Then work. Do not scan the whole repo “for context.”

This repository is the standalone open-source infinite-zoom vector painting engine. The Android studio lives in a separate product repo and consumes this engine through `vektra-ffi`.

---

## Project

| Field | Value |
| --- | --- |
| **Name** | **vektra-engine** |
| **Owner** | Ethan Stidley (`estidley`) |
| **Deployment kind** | **`library-rust-native`** |
| **Current phase** | **Phase 1** |
| **Phase file** | This file (Phase 0 + Phase 1 scaffold). Not an `app-web` A1–D4 product. |

Deployment kind is **not** `app-web`. Do **not** run the A1–D4 playbook, Railway, Prisma, or Resend process.

---

## Phase index (`library-rust-native`)

| ID | Slice | Done when |
| --- | --- | --- |
| **Phase 0** | Repo, MITNC-1.0, workspace, CI, playbook docs | `cargo check --workspace` is green on a clean checkout |
| **Phase 1** | Core engine scaffold: scale-tiered `f64` coords, `rstar` culling, stylus smoothing, kurbo brushes, layers, `.vek` log, Vulkan 1.1+ architecture, SVG export, C-ABI/JNI | Clippy `-D warnings` and the smoke suite pass |
| **Phase 2** | Live Vulkan present, compiled SPIR-V, Android front-buffer wet ink on device | Device draws retained tiles + wet stroke |
| **Phase 3** | Vector PDF + high-DPI PNG backends, stroke-replay timelapse | Export interfaces have real writers |

Keep **Current phase** accurate. Advance it when the phase’s **done-when** is true.

---

## Where to look (do not invent)

| Need | Read |
| --- | --- |
| Locked architecture | [`decisions/CURRENT.md`](./decisions/CURRENT.md) + newest [`decisions/CHANGELOG.md`](./decisions/CHANGELOG.md) |
| Cross-AI board | [`docs/HANDOFF.md`](./docs/HANDOFF.md) |
| Agent rules | [`AGENTS.md`](./AGENTS.md) |
| Crate map | [`README.md`](./README.md) |

---

## Token rules (non-negotiable)

1. **Lock decisions before code.** If a choice is not in `decisions/`, write the decision first (context → decision → why → implications), then implement.
2. **Core data plane first.** Coordinates, strokes, layers, and the `.vek` log before polish exporters or host UI.
3. **Cloud Agent for repo code.** Source of truth is GitHub. Use Cloud Agents / PRs — not paste-bin apps.
4. **Append decisions.** Newest changelog entry at the **top**. Do not rewrite history; supersede with a new entry.
5. **No secret commits.** Secrets are referenced by path only. Never paste secret values into docs, chat, or git.

---

## Workspace

| Crate | Role |
| --- | --- |
| `vektra-core` | Scene graph, input, brushes, document, `.vek` |
| `vektra-vk` | Direct Vulkan 1.1+ (`ash`), SDF shaders, tile cache, Android wet-ink trait |
| `vektra-export` | SVG 1.1/2.0 writer; PDF/PNG interfaces |
| `vektra-ffi` | C ABI + Android JNI |
