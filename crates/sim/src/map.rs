//! The Map: a rectangular grid of Tiles, and `TilePos` to address one.
//!
//! Coordinates follow ADR 0007: Tile `(x, y)` covers world space `(x, y)`–`(x+1, y+1)`,
//! `x` grows to the right and `y` grows **up**, so `(0, 0)` is the bottom-left Tile.

use crate::terrain::Terrain;

/// The position of one Tile on the Map.
///
/// Signed on purpose: a neighbour of `(0, 0)` is `(-1, 0)`, which is a valid
/// `TilePos` that simply lies outside every Map. Asking the Map about it gives `None`
/// instead of the wrap-around or panic you'd get from subtracting 1 from an unsigned 0.
///
/// `Copy`: a `TilePos` is two `i32`s, so assigning or passing it copies the bits,
/// like a Java `int`. Without `Copy`, `let b = a;` would *move* `a` and make it unusable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    /// Rust has no constructors; `new` is only a naming convention for an
    /// associated function (Java: a static factory method) that returns `Self`.
    ///
    /// `const fn` so it can be used in constants, e.g. `const ORIGIN: TilePos = TilePos::new(0, 0);`.
    pub const fn new(x: i32, y: i32) -> TilePos {
        TilePos { x, y }
    }

    /// This position moved by `(dx, dy)`. The result may lie outside the Map.
    ///
    /// Takes `self` by value, not `&self`: for a small `Copy` type that is the
    /// idiomatic choice, and the caller keeps its own copy.
    pub fn offset(self, dx: i32, dy: i32) -> TilePos {
        TilePos::new(self.x + dx, self.y + dy)
    }
}

/// `TilePos::from((3, 4))`, and through the matching `Into`, any function taking
/// `impl Into<TilePos>` accepts a plain tuple. Tests use this to stay short.
impl From<(i32, i32)> for TilePos {
    fn from((x, y): (i32, i32)) -> TilePos {
        TilePos::new(x, y)
    }
}

/// A rectangular grid of Tiles, `width` × `height`, each with one `Terrain`.
///
/// The Tiles are stored in one flat `Vec`, row by row from `y = 0` upwards
/// ("row-major"): Tile `(x, y)` is at index `y * width + x`. One allocation,
/// neighbours in a row are neighbours in memory, and there is no `Vec<Vec<_>>`
/// whose rows could end up different lengths.
///
/// The fields are private, so the only way to touch a Tile is through the
/// bounds-checked methods below. Later milestones turn `set_terrain` into the
/// "Tile changed" choke point (ADR 0002, ADR 0007).
///
/// `PartialEq` and `Debug` are required of all simulation state (ADR 0012): the
/// lockstep determinism test compares two `Sim`s with `==` and prints them on failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    width: u32,
    height: u32,
    tiles: Vec<Terrain>,
}

impl Map {
    /// A `width` × `height` Map with every Tile set to `fill`.
    ///
    /// # Panics
    ///
    /// If `width` or `height` is 0: an empty Map is always a bug, so fail at the
    /// source rather than later in some loop.
    pub fn new(width: u32, height: u32, fill: Terrain) -> Map {
        assert!(
            width > 0 && height > 0,
            "Invalid map dimensions ({width}, {height})"
        );

        Map {
            width,
            height,
            tiles: vec![fill; width as usize * height as usize],
        }
    }

    /// The number of Tile columns.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The number of Tile rows.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Whether `pos` lies on this Map.
    pub fn contains(&self, pos: TilePos) -> bool {
        pos.x >= 0 && pos.x < self.width as i32 && pos.y >= 0 && pos.y < self.height as i32
    }

    /// The terrain at `pos`, or `None` if `pos` is outside the Map.
    ///
    /// Java would return `null` or throw; Rust's `Option` makes the caller handle
    /// "off the Map" because it can't get at the `Terrain` without unwrapping.
    /// Looking past the edge is normal (every neighbour scan does it), so it is a
    /// value, not an error.
    pub fn terrain(&self, pos: TilePos) -> Option<Terrain> {
        Some(self.tiles[self.index(pos)?])
    }

    /// Sets the terrain at `pos`.
    ///
    /// # Panics
    ///
    /// If `pos` is outside the Map; the message names `pos` and the Map's size.
    /// Unlike reading, *writing* off the Map is always a bug in the caller, so it
    /// fails loudly, like an out-of-range `Vec` index (Java: `IndexOutOfBoundsException`).
    pub fn set_terrain(&mut self, pos: TilePos, terrain: Terrain) {
        let Some(index) = self.index(pos) else {
            panic!(
                "{:?} is outside the {}x{} map",
                pos, self.width, self.height
            )
        };
        self.tiles[index] = terrain;
    }

    /// The index of `pos` in `tiles`, or `None` if `pos` is outside the Map.
    /// The one place that knows the row-major layout; `terrain` and
    /// `set_terrain` both go through it.
    fn index(&self, pos: TilePos) -> Option<usize> {
        if self.contains(pos) {
            Some(pos.y as usize * self.width as usize + pos.x as usize)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_counts_row_by_row() {
        let map = Map::new(4, 3, Terrain::DeepWater);

        assert_eq!(map.index(TilePos::new(0, 0)), Some(0));
        assert_eq!(map.index(TilePos::new(3, 0)), Some(3));
        assert_eq!(map.index(TilePos::new(0, 1)), Some(4));
        assert_eq!(map.index(TilePos::new(0, 2)), Some(8));
        assert_eq!(map.index(TilePos::new(3, 2)), Some(11));
    }

    #[test]
    fn index_is_none_outside_the_map() {
        let map = Map::new(4, 3, Terrain::DeepWater);

        assert_eq!(map.index(TilePos::new(0, -1)), None);
        assert_eq!(map.index(TilePos::new(-1, 0)), None);
        assert_eq!(map.index(TilePos::new(4, 0)), None);
        assert_eq!(map.index(TilePos::new(0, 3)), None);
    }
}
