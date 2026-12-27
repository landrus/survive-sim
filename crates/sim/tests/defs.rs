//! Behaviour tests for M2, stage 1: loading and validating Defs.
//!
//! These tests define "done" for the milestone; don't change them to make them pass.
//!
//! Run them with `cargo test -p sim --test defs`. They don't touch `Map`, so they
//! compile and can all pass before you start on stage 2 (`tests/map.rs`).

use std::path::Path;

use sim::testkit;
use sim::{DefDatabase, DefError};

/// Loads inline terrain that is expected to be broken.
fn errors_in(terrain: &str) -> Vec<DefError> {
    DefDatabase::from_sources(terrain).expect_err("these Defs should be rejected")
}

// --- The real files --------------------------------------------------------

/// Gives `defs/` CI coverage: `testkit::defs()` panics with every error in the files.
#[test]
fn the_real_defs_are_valid() {
    let defs = testkit::defs();

    for (name, passable) in [
        ("DeepWater", false),
        ("ShallowWater", true),
        ("Sand", true),
        ("Soil", true),
    ] {
        let id = defs
            .terrain_id(name)
            .unwrap_or_else(|| panic!("no terrain {name}"));
        assert_eq!(defs.terrain(id).name, name);
        assert_eq!(defs.terrain(id).passable, passable, "{name}");
    }
}

#[test]
fn core_defs_point_at_the_named_defs() {
    let defs = testkit::defs();
    assert_eq!(defs.terrain(defs.core().soil).name, "Soil");
}

// --- Resolving -------------------------------------------------------------

#[test]
fn fields_are_read_and_omitted_ones_get_defaults() {
    let defs = DefDatabase::from_sources(
        r#"[
            (name: "Soil", texture: "soil.png"),
            (name: "Lava", passable: false, move_cost: 2.5, texture: "lava.png"),
        ]"#,
    )
    .unwrap();

    let soil = defs.terrain(defs.terrain_id("Soil").unwrap());
    assert!(soil.passable);
    assert_eq!(soil.move_cost, 1.0);
    assert_eq!(soil.texture, "soil.png");

    let lava = defs.terrain(defs.terrain_id("Lava").unwrap());
    assert!(!lava.passable);
    assert_eq!(lava.move_cost, 2.5);
    assert_eq!(lava.texture, "lava.png");
}

#[test]
fn handles_follow_file_order() {
    // Not alphabetical, so handing out handles while walking a BTreeMap would fail.
    let defs = DefDatabase::from_sources(
        r#"[
            (name: "Soil", texture: ""),
            (name: "Clay", texture: ""),
            (name: "Moss", texture: ""),
        ]"#,
    )
    .unwrap();

    let id = |name| defs.terrain_id(name).unwrap();
    assert!(id("Soil") < id("Clay"));
    assert!(id("Clay") < id("Moss"));
}

#[test]
fn an_unknown_name_has_no_handle() {
    assert_eq!(testkit::defs().terrain_id("Chocolate"), None);
}

// --- Errors ----------------------------------------------------------------

#[test]
fn every_error_is_reported_at_once() {
    let errors = errors_in(
        r#"[
            (name: "Sand", texture: ""),
            (name: "Sand", texture: ""),
            (name: "Mud", move_cost: 0.0, texture: ""),
            (name: "Ice", move_cost: -1.0, texture: ""),
            (name: "Fog", move_cost: inf, texture: ""),
            (name: "Void", move_cost: NaN, texture: ""),
        ]"#,
    );

    assert!(
        errors
            .iter()
            .any(|e| matches!(e, DefError::DuplicateName { name, .. } if name == "Sand")),
        "{errors:?}"
    );
    for bad in ["Mud", "Ice", "Fog", "Void"] {
        assert!(
            errors.iter().any(|e| matches!(
                e,
                DefError::InvalidValue { def, field: "move_cost", .. } if def == bad
            )),
            "nothing about {bad}: {errors:?}"
        );
    }
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, DefError::MissingCoreDef { name, .. } if name == "Soil")),
        "{errors:?}"
    );
    assert_eq!(errors.len(), 6, "{errors:?}");
}

#[test]
fn an_invalid_def_is_not_also_reported_as_missing() {
    let errors = errors_in(r#"[(name: "Soil", move_cost: 0.0, texture: "")]"#);
    assert!(
        matches!(errors.as_slice(), [DefError::InvalidValue { def, .. }] if def == "Soil"),
        "{errors:?}"
    );
}

#[test]
fn a_misspelt_field_is_a_parse_error_with_its_line() {
    let errors = errors_in(
        r#"[
            (name: "Soil", texture: ""),
            (name: "Sand", pasable: true, texture: ""),
        ]"#,
    );
    assert!(
        matches!(errors.as_slice(), [DefError::Parse { line: 3, message, .. }] if message.contains("pasable")),
        "{errors:?}"
    );
}

#[test]
fn a_missing_file_is_an_io_error_with_its_path() {
    let errors = DefDatabase::load_dir(Path::new("no/such/dir")).expect_err("nothing to load");
    assert!(
        matches!(errors.as_slice(), [DefError::Io { path, .. }] if path == Path::new("no/such/dir/terrain.ron")),
        "{errors:?}"
    );
}

#[test]
fn messages_say_where_to_look() {
    let parse = DefError::Parse {
        file: "terrain.ron",
        line: 12,
        col: 5,
        message: "expected a comma".into(),
    };
    assert_eq!(parse.to_string(), "terrain.ron:12:5: expected a comma");

    let cases: [(DefError, &[&str]); 4] = [
        (
            DefError::Io {
                path: "defs/terrain.ron".into(),
                message: "not found".into(),
            },
            &["defs/terrain.ron", "not found"],
        ),
        (
            DefError::DuplicateName {
                file: "terrain.ron",
                name: "Sand".into(),
            },
            &["terrain.ron", "Sand"],
        ),
        (
            DefError::InvalidValue {
                file: "terrain.ron",
                def: "Mud".into(),
                field: "move_cost",
                message: "must be above 0".into(),
            },
            &["terrain.ron", "Mud", "move_cost", "must be above 0"],
        ),
        (
            DefError::MissingCoreDef {
                file: "terrain.ron",
                name: "Soil".into(),
            },
            &["terrain.ron", "Soil"],
        ),
    ];
    for (error, parts) in cases {
        let text = error.to_string();
        for part in parts {
            assert!(text.contains(part), "{part:?} is not in {text:?}");
        }
    }
}
