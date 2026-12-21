# vektra-engine

Open-source infinite-zoom vector painting engine in Rust.

`f64` scale-tiered scene graph, analytical quadratic-Bezier SDF brushes, Direct Vulkan 1.1+, `.vek` event log, SVG/PDF/PNG export.

## Crates

| Crate | Role |
| --- | --- |
| [`vektra-core`](crates/vektra-core) | Coordinates, `rstar` culling, stylus smoothing, kurbo brushes, layers, `.vek` |
| [`vektra-vk`](crates/vektra-vk) | Direct Vulkan 1.1+ (`ash`), SDF shaders, tile cache, Android wet-ink trait |
| [`vektra-export`](crates/vektra-export) | SVG 1.1/2.0 exporter; PDF/PNG interfaces |
| [`vektra-ffi`](crates/vektra-ffi) | C ABI and Android JNI |

## Build

```bash
cargo check --workspace
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

Android wet-ink and JNI symbols compile only for `target_os = "android"`. Desktop `cargo check` stays clean without the NDK.

## Docs

Read [`PLAN.md`](PLAN.md) → [`decisions/CURRENT.md`](decisions/CURRENT.md) → [`docs/HANDOFF.md`](docs/HANDOFF.md).

## License

MITNC-1.0. See [`LICENSE`](LICENSE).
