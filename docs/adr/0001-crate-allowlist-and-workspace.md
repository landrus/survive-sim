# Crate allowlist and a three-crate workspace

This engine exists to learn Rust and how game engines work, so we write engine concepts ourselves and only pull in foundational plumbing. The code is a Cargo workspace of three crates, so the compiler, not discipline, keeps the simulation headless: `crates/sim` (library: Defs, simulation, no visual dependencies), `crates/render` (library: wgpu drawing) and `crates/app` (binary: winit event loop, wires sim + render + input). Dependency arrows: `app → render → sim`, `app → sim`.

## Allowlist

| Crate | Where | Why it's allowed |
|---|---|---|
| `serde` (+ `derive`) | sim | Loading Defs; file-format plumbing |
| `ron` | sim | Def file format |
| `log` | sim, render, app | Logging facade (like SLF4J) |
| `winit` | app (render if needed) | OS windows and input events |
| `wgpu` | render, app | GPU API; using it *is* the lesson, writing drivers is not |
| `pollster` | app | Blocks on wgpu's async setup |
| `bytemuck` | render | Safe struct-to-bytes casts for GPU upload, avoids pointless `unsafe` |
| `glam` | render, app | Camera/vertex maths (not in sim: tile coords are integers) |
| `image` | render | PNG decoding for the atlas |
| `env_logger` | app | Backend that prints `log` output |

No test-only crates yet: the built-in `#[test]` / `cargo test` covers the slice.

**Rule for additions:** if a crate implements an engine concept we want to learn (ECS, pathfinding, scheduling, UI layout, RNG…), write it ourselves; if it's foundational plumbing (OS, GPU, file formats, maths), it may be added with a row in this table and a one-line reason.

## Considered options

- **One crate with modules:** simpler, but nothing stops `sim` importing `wgpu`, and `cargo test` would compile the GPU stack.
- **`rand` for randomness:** rejected; its algorithms and traits have shifted across major versions, which breaks "same seed = same result". A hand-written PCG/xorshift in `sim` is ~20 lines and a good exercise.

## Consequences

- The renderer reads the sim through a borrowed `&Sim` and its `pub` read methods, and **only inside an extract step** that turns sim state into plain instance data; drawing never touches `Sim`. Moving to per-frame snapshots (e.g. if the sim gets its own thread) then means relocating `extract`, not rewriting the renderer.
