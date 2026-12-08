//! Drawing with wgpu. Reads the sim only inside an extract step (ADR 0001).

// The determinism lints in `clippy.toml` are for `sim` only (ADR 0013).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

// Cargo 1.100 warns about a dependency (here the `render → sim` edge of ADR 0001) that no code
// uses yet (`unused_dependencies`); `use … as _` marks it used without importing a name.
// Delete once render imports a real item from sim.
use sim as _;
