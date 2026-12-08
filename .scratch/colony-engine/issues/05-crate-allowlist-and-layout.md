# Which crates are allowed, and how is the code split into crates/modules?

Type: grilling
Status: resolved
Blocked by: 
Map: [Colony engine: first playable slice](../map.md)

## Question

Settle the crate allowlist concretely (each crate explained in plain terms: what it does, and why writing it ourselves would or wouldn't teach engine concepts), and the workspace layout: is the headless simulation its own crate, separate from the renderer and the app that wires them together? What may the simulation depend on, and what is the boundary the renderer reads through?

## Answer

Recorded in [ADR 0001: Crate allowlist and a three-crate workspace](../../../docs/adr/0001-crate-allowlist-and-workspace.md); this is the summary.

- **Layout:** Cargo workspace (like a Maven multi-module build) with `crates/sim` (lib, headless), `crates/render` (lib, wgpu) and `crates/app` (bin, winit loop + wiring). Arrows: `app → render → sim`, `app → sim`. The boundary is enforced by `Cargo.toml`: `sim` cannot see wgpu/winit, and `cargo test -p sim` never compiles the GPU stack. Converting the current single `engine` package is build work for the milestone plan, not done here.
- **sim may depend on:** `serde` (+`derive`), `ron`, `log`. Nothing else. No `glam` (tile coords are a hand-written integer `TilePos`; floats are a determinism hazard). No `rand`: write a seeded PCG/xorshift RNG by hand (stable output forever; teaches wrapping arithmetic).
- **render/app may depend on:** `winit`, `wgpu`, `pollster`, `bytemuck`, `glam`, `image`, `env_logger`. Text/font and UI crates are not decided (UI fog).
- **Tests:** built-in `#[test]` / `cargo test` from the first milestone; no extra test crates until scenario testing is designed.
- **Renderer ↔ sim boundary:** the renderer borrows `&Sim` read-only and uses only its `pub` read methods, **only inside an extract step** (`&Sim` → plain instance data); the draw step never touches `Sim`. Upgrade path to per-frame snapshots (for a threaded sim) is moving `extract`, a few hours of work.
- **Adding crates later:** write it yourself if it is an engine concept worth learning; foundational plumbing may be added with a row + reason in ADR 0001.
