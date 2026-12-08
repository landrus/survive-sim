//! Drawing with wgpu. Reads the sim only inside an extract step (ADR 0001).

// The determinism lints in `clippy.toml` are for `sim` only (ADR 0013).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

// Keeps the `render → sim` edge of ADR 0001 wired before anything uses it.
// Delete once render imports a real item from sim.
use sim as _;
