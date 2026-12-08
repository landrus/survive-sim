//! The game binary: owns the window, the real-time clock and input, and wires `sim` to `render`.

// The determinism lints in `clippy.toml` are for `sim` only (ADR 0013).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

// Cargo 1.100 warns about dependencies (here the `app → sim`/`app → render` edges of ADR 0001)
// that no code uses yet (`unused_dependencies`); `use … as _` marks them used without importing a name.
// Delete each once app imports a real item from that crate.
use render as _;
use sim as _;

fn main() {}
