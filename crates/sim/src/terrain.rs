//! What the ground of a Tile is made of.
//!
//! A hard-coded `enum` for now. M2 replaces it with `TerrainDef`s loaded from
//! `defs/terrain.ron` (ADR 0004), and you'll see what that refactor touches.

/// The ground of one Tile, from low to high as Map generation bands it (ADR 0010).
///
/// Java contrast: this looks like a Java `enum`, and it is `Copy` like an `int`,
/// so passing it around never moves or clones anything. Unlike Java, a Rust enum
/// can't give each variant its own method body; behaviour that differs per variant
/// is a `match`, and the compiler rejects a `match` that forgets a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terrain {
    DeepWater,
    ShallowWater,
    Sand,
    Soil,
}

impl Terrain {
    /// Every variant once, in declaration order. Handy for "for each kind" unit tests,
    /// since Rust has no built-in `Terrain.values()`.
    pub const ALL: [Terrain; 4] = [
        Terrain::DeepWater,
        Terrain::ShallowWater,
        Terrain::Sand,
        Terrain::Soil,
    ];
}
