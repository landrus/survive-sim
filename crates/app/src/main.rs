//! The game binary: owns the window, the real-time clock and input, and wires `sim` to `render`.

// The determinism lints in `clippy.toml` are for `sim` only (ADR 0013).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

// Keep the `app → sim` and `app → render` edges of ADR 0001 wired before anything uses them.
// Delete each once app imports a real item from that crate.
use render as _;
use sim as _;

fn main() {}
