//! Behaviour tests for the Map, `TilePos` and the ASCII testkit (M1), on Def handles (M2).
//!
//! An integration test is its own crate, so it sees only `sim`'s `pub` API (ADR 0012).
//! These tests define "done" for the milestone; don't change them to make them pass.
//!
//! M2, stage 2: this file is already written against the *new* API, so it doesn't
//! compile until `Map` and `testkit` use `TerrainDefId` instead of the `Terrain` enum:
//!
//! - `Map::new(w, h, id)`, `map.terrain(pos) -> Option<TerrainDefId>`, `map.set_terrain(pos, id)`
//! - `TestMap::from_ascii(&defs, picture)`, `testkit::to_ascii(&defs, &map)`
//! - `testkit::assert_ascii!(defs, map, picture)`
//!
//! Run them with `cargo test -p sim --test map`.

use sim::testkit::{self, TestMap};
use sim::{DefDatabase, Map, TerrainDefId, TilePos};

/// The handle of a terrain that must exist.
fn id(defs: &DefDatabase, name: &str) -> TerrainDefId {
    defs.terrain_id(name)
        .unwrap_or_else(|| panic!("no terrain {name}"))
}

/// A `width` × `height` Map of Soil.
fn soil_map(defs: &DefDatabase, width: u32, height: u32) -> Map {
    Map::new(width, height, id(defs, "Soil"))
}

// --- TilePos ---------------------------------------------------------------

#[test]
fn tile_pos_new_and_from_tuple_agree() {
    let a = TilePos::new(3, -2);
    assert_eq!(a.x, 3);
    assert_eq!(a.y, -2);
    assert_eq!(TilePos::from((3, -2)), a);
    let b: TilePos = (3, -2).into();
    assert_eq!(b, a);
}

#[test]
fn tile_pos_offset_can_leave_the_map() {
    let origin = TilePos::new(0, 0);
    assert_eq!(origin.offset(-1, 0), TilePos::new(-1, 0));
    assert_eq!(origin.offset(2, 5), TilePos::new(2, 5));
    // `TilePos` is `Copy`: `origin` is still usable after being passed by value.
    assert_eq!(origin, TilePos::new(0, 0));
}

// --- Map -------------------------------------------------------------------

#[test]
fn new_map_has_its_size_and_fill() {
    let sand = id(&testkit::defs(), "Sand");
    let map = Map::new(4, 3, sand);
    assert_eq!(map.width(), 4);
    assert_eq!(map.height(), 3);
    for y in 0..3 {
        for x in 0..4 {
            assert_eq!(map.terrain(TilePos::new(x, y)), Some(sand));
        }
    }
}

#[test]
#[should_panic(expected = "Invalid map dimensions")]
fn new_map_rejects_zero_width() {
    soil_map(&testkit::defs(), 0, 3);
}

#[test]
#[should_panic(expected = "Invalid map dimensions")]
fn new_map_rejects_zero_height() {
    soil_map(&testkit::defs(), 3, 0);
}

#[test]
fn contains_is_true_exactly_inside() {
    let map = soil_map(&testkit::defs(), 4, 3);
    assert!(map.contains(TilePos::new(0, 0)));
    assert!(map.contains(TilePos::new(3, 2)));
    assert!(!map.contains(TilePos::new(4, 0)));
    assert!(!map.contains(TilePos::new(0, 3)));
    assert!(!map.contains(TilePos::new(-1, 0)));
    assert!(!map.contains(TilePos::new(0, -1)));
}

#[test]
fn out_of_bounds_terrain_is_none() {
    let map = soil_map(&testkit::defs(), 4, 3);
    for pos in [
        (-1, 0),
        (0, -1),
        (4, 0),
        (0, 3),
        (4, 3),
        (-1, -1),
        (i32::MAX, 0),
        (0, i32::MIN),
    ] {
        assert_eq!(map.terrain(pos.into()), None, "{pos:?} is off a 4x3 Map");
    }
}

#[test]
fn a_column_past_the_edge_does_not_wrap_into_the_next_row() {
    // In a flat Vec, (4, 0) on a 4-wide Map would be index 4, the first Tile of
    // row 1. A bounds check on the index alone would miss that.
    let defs = testkit::defs();
    let map = TestMap::from_ascii(
        &defs,
        "
        ~...
        ....",
    )
    .build();
    assert_eq!(map.terrain(TilePos::new(4, 0)), None);
    assert_eq!(
        map.terrain(TilePos::new(0, 1)),
        Some(id(&defs, "ShallowWater"))
    );
}

#[test]
fn set_terrain_changes_exactly_one_tile() {
    let defs = testkit::defs();
    let mut map = soil_map(&defs, 4, 3);
    map.set_terrain(TilePos::new(1, 0), id(&defs, "DeepWater"));
    map.set_terrain(TilePos::new(3, 2), id(&defs, "Sand"));
    testkit::assert_ascii!(
        defs,
        map,
        "
        ...:
        ....
        .=.."
    );
}

#[test]
#[should_panic(expected = "outside the 4x3 map")]
fn set_terrain_off_the_map_panics() {
    let defs = testkit::defs();
    let mut map = soil_map(&defs, 4, 3);
    map.set_terrain(TilePos::new(4, 0), id(&defs, "Sand"));
}

#[test]
fn maps_compare_by_content() {
    let defs = testkit::defs();
    let a = soil_map(&defs, 2, 2);
    let mut b = a.clone();
    assert_eq!(a, b);
    b.set_terrain(TilePos::new(1, 1), id(&defs, "Sand"));
    assert_ne!(a, b);
}

// --- ASCII -----------------------------------------------------------------

#[test]
fn top_line_is_the_highest_y() {
    let defs = testkit::defs();
    let map = TestMap::from_ascii(
        &defs,
        "
        =~
        :.
        ..",
    )
    .build();
    assert_eq!(map.width(), 2);
    assert_eq!(map.height(), 3);
    for (pos, name) in [
        ((0, 2), "DeepWater"),
        ((1, 2), "ShallowWater"),
        ((0, 1), "Sand"),
        ((1, 0), "Soil"),
    ] {
        assert_eq!(map.terrain(pos.into()), Some(id(&defs, name)), "{pos:?}");
    }
}

#[test]
fn ascii_round_trips() {
    let defs = testkit::defs();
    let picture = "
        ..::~~==
        .::~~==~
        ::~~==~~";
    let map = TestMap::from_ascii(&defs, picture).build();
    let printed = testkit::to_ascii(&defs, &map);
    assert_eq!(printed, testkit::normalize_ascii(picture));
    assert_eq!(TestMap::from_ascii(&defs, &printed).build(), map);
}

#[test]
fn to_ascii_prints_the_canonical_form() {
    let defs = testkit::defs();
    let mut map = soil_map(&defs, 3, 2);
    map.set_terrain(TilePos::new(0, 1), id(&defs, "DeepWater"));
    assert_eq!(testkit::to_ascii(&defs, &map), "=..\n...");
}

#[test]
fn whitespace_in_pictures_is_ignored() {
    let defs = testkit::defs();
    let spaced = TestMap::from_ascii(
        &defs,
        "

        . ~ =
        : . .

        ",
    )
    .build();
    let tight = TestMap::from_ascii(&defs, ".~=\n:..").build();
    assert_eq!(spaced, tight);
}

#[test]
fn normalize_ascii_strips_whitespace_and_blank_lines() {
    assert_eq!(
        testkit::normalize_ascii("\n    . ~\n\n    : =\n  "),
        ".~\n:="
    );
    assert_eq!(testkit::normalize_ascii(".~\n:="), ".~\n:=");
}

#[test]
#[should_panic(expected = "'x'")]
fn unknown_character_names_the_character() {
    TestMap::from_ascii(
        &testkit::defs(),
        "
        ...
        .x.",
    );
}

#[test]
#[should_panic(expected = "line 2")]
fn unknown_character_names_the_line() {
    TestMap::from_ascii(
        &testkit::defs(),
        "
        ...
        .x.",
    );
}

#[test]
#[should_panic(expected = "same width")]
fn ragged_rows_are_rejected() {
    TestMap::from_ascii(
        &testkit::defs(),
        "
        ...
        ..",
    );
}

#[test]
#[should_panic(expected = "no rows")]
fn empty_picture_is_rejected() {
    TestMap::from_ascii(&testkit::defs(), "\n   \n");
}

#[test]
fn assert_ascii_passes_on_equal_pictures_in_any_layout() {
    let defs = testkit::defs();
    let map = TestMap::from_ascii(&defs, ".~\n:=").build();
    testkit::assert_ascii!(
        defs,
        map,
        "
        . ~
        : =
        "
    );
}

#[test]
#[should_panic(expected = "line 2")]
fn assert_ascii_names_the_first_differing_line() {
    let defs = testkit::defs();
    let map = TestMap::from_ascii(
        &defs,
        "
        ...
        ...
        ...",
    )
    .build();
    testkit::assert_ascii!(
        defs,
        map,
        "
        ...
        .~.
        ..="
    );
}
