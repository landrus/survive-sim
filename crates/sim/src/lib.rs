//! The headless simulation: everything that makes up a game, and nothing that draws it.
//!
//! `sim` must stay deterministic (ADR 0003): no `HashMap`/`HashSet`, no wall-clock time,
//! no OS-seeded randomness. `clippy.toml` turns each of those into a lint error here,
//! and unlike `render` and `app` this crate never allows them.
