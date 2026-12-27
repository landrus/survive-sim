//! Helpers for tests: build Maps from ASCII pictures and print them back (ADR 0012).
//!
//! A plain `pub` module, always compiled, not `#[cfg(test)]`: integration tests in
//! `sim/tests/` and `render`'s tests are separate crates and could not see
//! `#[cfg(test)]` code. See `docs/learning/testing.md`.
//!
//! # The picture
//!
//! One character per Tile, one line per row. The **top line is the highest `y`**,
//! so a picture looks the way the Map looks on screen (y up, ADR 0007): in a
//! 3-row picture the first line is `y = 2` and the last line is `y = 0`.
//!
//! Whitespace is ignored, so pictures can be indented inside a test and written
//! with or without spaces between Tiles. Blank lines are skipped.
//!
//! | char | Terrain        |
//! |------|----------------|
//! | `=`  | `DeepWater`    |
//! | `~`  | `ShallowWater` |
//! | `:`  | `Sand`         |
//! | `.`  | `Soil`         |
//!
//! Later milestones add `#` Walls, `P` Colonists and Item letters to the legend.

use std::path::Path;

use crate::TilePos;
pub use crate::assert_ascii;
use crate::defs::DefDatabase;
use crate::map::Map;
use crate::terrain::Terrain;

/// The game's real Defs, from `defs/` at the workspace root (ADR 0012).
///
/// `env!` is read by the compiler: it bakes this crate's directory into the test
/// binary, so it works whatever directory the test runs in.
///
/// # Panics
///
/// If the files are invalid, with every error on its own line.
pub fn defs() -> DefDatabase {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../defs");
    DefDatabase::load_dir(&dir).unwrap_or_else(|errors| {
        let lines: Vec<String> = errors.iter().map(|error| error.to_string()).collect();
        panic!("invalid Defs:\n{}", lines.join("\n"))
    })
}

/// Builds a test Map from an ASCII picture.
///
/// A builder, even though it only has `build` for now: later milestones add
/// methods such as `.item_count('w', 20)` between `from_ascii` and `build`.
#[derive(Debug)]
pub struct TestMap {
    map: Map,
}

impl TestMap {
    /// Parses a picture (see the module docs).
    ///
    /// # Panics
    ///
    /// With a message a test author can act on:
    /// - the picture has no Tiles: the message contains `no rows`;
    /// - a character isn't in the legend: the message contains the character in
    ///   single quotes, e.g. `'x'`, and its row as `line N` (1-based from the top,
    ///   counting rows only, so blank lines before the picture don't count);
    /// - rows differ in length: the message contains `same width`.
    pub fn from_ascii(ascii: &str) -> TestMap {
        let parsed: Vec<Vec<Terrain>> = normalize_ascii(ascii)
            .lines()
            .enumerate()
            .map(|(h, line)| {
                line.chars()
                    .enumerate()
                    .map(|(w, c)| {
                        char_terrain(c).unwrap_or_else(|| {
                            panic!(
                                "Failed to parse terrain for '{c}' in line {} column {}",
                                h + 1,
                                w + 1
                            )
                        })
                    })
                    .collect::<Vec<Terrain>>()
            })
            .collect();

        if parsed.is_empty() {
            panic!("Failed to parse test map: no rows");
        }

        let width = parsed[0].len();
        assert!(
            parsed.iter().all(|row| row.len() == width),
            "Rows must all be same width"
        );

        let mut map = Map::new(width as u32, parsed.len() as u32, Terrain::DeepWater);

        for (y, row) in parsed.iter().rev().enumerate() {
            for (x, terrain) in row.iter().enumerate() {
                map.set_terrain(TilePos::new(x as i32, y as i32), *terrain)
            }
        }

        TestMap { map }
    }

    /// Finishes building and hands over the Map. Takes `self` by value, so the
    /// builder is used up (moved) and can't be built twice.
    pub fn build(self) -> Map {
        self.map
    }
}

/// Prints `map` as a picture in the same legend `from_ascii` reads: top line is
/// the highest `y`, no spaces, lines separated by `'\n'`, no trailing newline.
///
/// `from_ascii(&to_ascii(&map)).build() == map` holds for every Map.
pub fn to_ascii(map: &Map) -> String {
    let mut ascii = String::new();

    for y in (0..map.height()).rev() {
        if y < map.height() - 1 {
            ascii.push('\n');
        }
        for x in 0..map.width() {
            ascii.push(terrain_char(
                map.terrain(TilePos::new(x as i32, y as i32))
                    .unwrap_or_else(|| panic!("No tile at ({x},{y})")),
            ))
        }
    }

    ascii
}

/// The canonical form of a picture: every whitespace character inside a line
/// removed, lines that are then empty dropped, the rest joined with `'\n'` and no
/// trailing newline. `to_ascii` already prints this form.
///
/// ```
/// use sim::testkit::normalize_ascii;
/// assert_eq!(normalize_ascii("\n    . ~\n\n    : =\n  "), ".~\n:=");
/// ```
pub fn normalize_ascii(ascii: &str) -> String {
    let parts: Vec<String> = ascii
        .lines()
        .map(|part| {
            part.chars()
                .filter(|ch| !ch.is_whitespace())
                .collect::<String>()
        })
        .filter(|s| !s.is_empty())
        .collect();
    parts.join("\n")
}

/// Compares two pictures after normalising both; what `assert_ascii!` calls.
///
/// # Panics
///
/// If they differ. The message names the first differing line (`line 2`, 1-based
/// from the top) and shows both pictures one line per row, so a failure reads like
/// a diff rather than one long string full of `\n`.
///
/// `#[track_caller]` makes the panic report the caller's line, not this one,
/// like a JUnit assertion's stack trace pointing at the test.
#[track_caller]
pub fn assert_ascii_eq(actual: &str, expected: &str) {
    let actual = normalize_ascii(actual);
    let expected = normalize_ascii(expected);

    if actual != expected {
        let equal_lines = actual
            .lines()
            .zip(expected.lines())
            .take_while(|(actual_line, expected_line)| actual_line == expected_line)
            .count();

        panic!(
            "pictures differ at line {}\nactual:\n{actual}\nexpected:\n{expected}",
            equal_lines + 1
        );
    }
}

/// The legend, one way. A `match` with one arm per variant: add a variant to
/// `Terrain` and this stops compiling until you add its character.
fn terrain_char(terrain: Terrain) -> char {
    match terrain {
        Terrain::DeepWater => '=',
        Terrain::ShallowWater => '~',
        Terrain::Sand => ':',
        Terrain::Soil => '.',
    }
}

/// The legend, the other way. `None` for a character that isn't in it.
fn char_terrain(c: char) -> Option<Terrain> {
    match c {
        '=' => Some(Terrain::DeepWater),
        '~' => Some(Terrain::ShallowWater),
        ':' => Some(Terrain::Sand),
        '.' => Some(Terrain::Soil),
        _ => None,
    }
}

/// Asserts that a Map looks like a picture:
///
/// ```ignore
/// testkit::assert_ascii!(map, "
///     .~~.
///     ..::");
/// ```
///
/// A macro rather than a function so it can grow: once `Sim` exists it will accept
/// a `Sim` as well as a `Map`. `macro_rules!` matches the call's *tokens* against
/// patterns (`$map:expr` = any expression) and pastes them into the template, at
/// compile time. Java has nothing like it; annotation processors come closest.
///
/// `$crate` names the `sim` crate wherever the macro is used, so the paths work
/// from integration tests and from `render` alike. `#[macro_export]` puts the macro
/// at the crate root (`sim::assert_ascii!`); the `pub use` below also makes it
/// reachable as `sim::testkit::assert_ascii!`.
#[macro_export]
macro_rules! assert_ascii {
    ($map:expr, $expected:expr $(,)?) => {
        $crate::testkit::assert_ascii_eq(&$crate::testkit::to_ascii(&$map), $expected)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_terrain_survives_the_round_trip() {
        for terrain in Terrain::ALL {
            let char = terrain_char(terrain);
            assert_eq!(char_terrain(char), Some(terrain));
        }
    }
}
