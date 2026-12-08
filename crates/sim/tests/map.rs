//! Behaviour tests for M1: the Map, `TilePos` and the ASCII testkit.
//!
//! An integration test is its own crate, so it sees only `sim`'s `pub` API (ADR 0012).
//! These tests define "done" for the milestone; don't change them to make them pass.
//!
//! Run them with `cargo test -p sim --test map`.

use sim::testkit::{self, TestMap};
use sim::{Map, Terrain, TilePos};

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
    let map = Map::new(4, 3, Terrain::Sand);
    assert_eq!(map.width(), 4);
    assert_eq!(map.height(), 3);
    for y in 0..3 {
        for x in 0..4 {
            assert_eq!(map.terrain(TilePos::new(x, y)), Some(Terrain::Sand));
        }
    }
}

#[test]
#[should_panic]
fn new_map_rejects_zero_width() {
    Map::new(0, 3, Terrain::Soil);
}

#[test]
#[should_panic]
fn new_map_rejects_zero_height() {
    Map::new(3, 0, Terrain::Soil);
}

#[test]
fn contains_is_true_exactly_inside() {
    let map = Map::new(4, 3, Terrain::Soil);
    assert!(map.contains(TilePos::new(0, 0)));
    assert!(map.contains(TilePos::new(3, 2)));
    assert!(!map.contains(TilePos::new(4, 0)));
    assert!(!map.contains(TilePos::new(0, 3)));
    assert!(!map.contains(TilePos::new(-1, 0)));
    assert!(!map.contains(TilePos::new(0, -1)));
}

#[test]
fn out_of_bounds_terrain_is_none() {
    let map = Map::new(4, 3, Terrain::Soil);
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
    let map = TestMap::from_ascii(
        "
        ~...
        ....",
    )
    .build();
    assert_eq!(map.terrain(TilePos::new(4, 0)), None);
    assert_eq!(map.terrain(TilePos::new(0, 1)), Some(Terrain::ShallowWater));
}

#[test]
fn set_terrain_changes_exactly_one_tile() {
    let mut map = Map::new(4, 3, Terrain::Soil);
    map.set_terrain(TilePos::new(1, 0), Terrain::DeepWater);
    map.set_terrain(TilePos::new(3, 2), Terrain::Sand);
    testkit::assert_ascii!(
        map,
        "
        ...:
        ....
        .=.."
    );
}

#[test]
#[should_panic]
fn set_terrain_off_the_map_panics() {
    let mut map = Map::new(4, 3, Terrain::Soil);
    map.set_terrain(TilePos::new(4, 0), Terrain::Sand);
}

#[test]
fn maps_compare_by_content() {
    let a = Map::new(2, 2, Terrain::Soil);
    let mut b = a.clone();
    assert_eq!(a, b);
    b.set_terrain(TilePos::new(1, 1), Terrain::Sand);
    assert_ne!(a, b);
}

// --- ASCII -----------------------------------------------------------------

#[test]
fn top_line_is_the_highest_y() {
    let map = TestMap::from_ascii(
        "
        =~
        :.
        ..",
    )
    .build();
    assert_eq!(map.width(), 2);
    assert_eq!(map.height(), 3);
    assert_eq!(map.terrain(TilePos::new(0, 2)), Some(Terrain::DeepWater));
    assert_eq!(map.terrain(TilePos::new(1, 2)), Some(Terrain::ShallowWater));
    assert_eq!(map.terrain(TilePos::new(0, 1)), Some(Terrain::Sand));
    assert_eq!(map.terrain(TilePos::new(1, 0)), Some(Terrain::Soil));
}

#[test]
fn ascii_round_trips() {
    let picture = "
        ..::~~==
        .::~~==~
        ::~~==~~";
    let map = TestMap::from_ascii(picture).build();
    assert_eq!(testkit::to_ascii(&map), testkit::normalize_ascii(picture));
    assert_eq!(TestMap::from_ascii(&testkit::to_ascii(&map)).build(), map);
}

#[test]
fn to_ascii_prints_the_canonical_form() {
    let mut map = Map::new(3, 2, Terrain::Soil);
    map.set_terrain(TilePos::new(0, 1), Terrain::DeepWater);
    assert_eq!(testkit::to_ascii(&map), "=..\n...");
}

#[test]
fn whitespace_in_pictures_is_ignored() {
    let spaced = TestMap::from_ascii(
        "

        . ~ =
        : . .

        ",
    )
    .build();
    let tight = TestMap::from_ascii(".~=\n:..").build();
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
        "
        ...
        .x.",
    );
}

#[test]
#[should_panic(expected = "line 2")]
fn unknown_character_names_the_line() {
    TestMap::from_ascii(
        "
        ...
        .x.",
    );
}

#[test]
#[should_panic(expected = "same width")]
fn ragged_rows_are_rejected() {
    TestMap::from_ascii(
        "
        ...
        ..",
    );
}

#[test]
#[should_panic(expected = "no rows")]
fn empty_picture_is_rejected() {
    TestMap::from_ascii("\n   \n");
}

#[test]
fn assert_ascii_passes_on_equal_pictures_in_any_layout() {
    let map = TestMap::from_ascii(".~\n:=").build();
    testkit::assert_ascii!(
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
    let map = TestMap::from_ascii(
        "
        ...
        ...
        ...",
    )
    .build();
    testkit::assert_ascii!(
        map,
        "
        ...
        .~.
        ..="
    );
}
