# AGENTS

Shared rules for every assistant that touches `vektra-engine`.

## Read order

1. [`PLAN.md`](./PLAN.md) — current phase, deployment kind, token rules.
2. [`decisions/CURRENT.md`](./decisions/CURRENT.md) — locked snapshot.
3. [`docs/HANDOFF.md`](./docs/HANDOFF.md) — current state, what was done, next steps.

Do not dump the whole tree into context. Do not invent stacks or phases.

## Deployment kind

**`library-rust-native`**. Do not run the `app-web` A1–D4 playbook.

## Working rules

- Lock the decision in `decisions/` the same day (append changelog; update CURRENT if the snapshot row changed).
- Implement via GitHub branch + PR.
- Secrets by path only. Never commit secret values.
- Original implementation. Do not clone third-party painting-app source.
- When handing off: update `docs/HANDOFF.md` (`Current State`, `What Was Done`, `Next Steps`) and the America/Chicago timestamp.

## What not to do

- Do not switch the renderer to compute-shader Vello.
- Do not store the scene graph in absolute `f32` world coordinates.
- Do not rewrite `decisions/CHANGELOG.md` history.
