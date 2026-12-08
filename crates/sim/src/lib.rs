//! The headless simulation: everything that makes up a game, and nothing that draws it.
//!
//! `sim` must stay deterministic (ADR 0003): no `HashMap`/`HashSet`, no wall-clock time,
//! no OS-seeded randomness. `clippy.toml` turns each of those into a lint error here,
//! and unlike `render` and `app` this crate never allows them.

// Scaffold only: `todo!()` bodies leave parameters and private items unused.
// `expect` (not `allow`) turns into a warning of its own once nothing is unused
// any more, so CI reminds you to delete this line when the last `todo!()` is gone.
#![expect(unused_variables, dead_code)]

// Each `pub mod x;` pulls in `src/x.rs`. Unlike Java packages, Rust modules exist
// only where they are declared; a file nobody declares is never compiled.
pub mod map;
pub mod terrain;
pub mod testkit;

// Re-exports, so users write `sim::Map` instead of `sim::map::Map`.
pub use map::{Map, TilePos};
pub use terrain::Terrain;
