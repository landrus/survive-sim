//! Defs: content loaded from `defs/*.ron` into a `DefDatabase` (ADR 0004).
//!
//! One pipeline per Def kind:
//!
//! ```text
//! terrain.ron ──parse──▶ Vec<RawTerrainDef> ──resolve──▶ Vec<TerrainDef> + name → handle
//!               serde                         your code   (collecting every DefError)
//! ```
//!
//! *Raw* structs mirror the file; *resolved* structs are what the simulation uses.
//! For terrain the two look alike. They drift apart once Defs name other Defs
//! (a `String` becomes a handle) or use human units (a Day becomes Ticks).

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The terrain file's name inside the Defs directory, also used in error messages.
const TERRAIN_FILE: &str = "terrain.ron";

/// A handle to one `TerrainDef`: its index in the `DefDatabase` that minted it.
///
/// A *newtype*: a struct around one value, with no runtime cost. In Java you'd pass a
/// raw `int`, or pay for a wrapper object. The field is private to this module, so
/// code elsewhere can copy and compare handles but never make one up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TerrainDefId(u16);

/// One kind of ground, as the simulation sees it.
///
/// No `Eq`, only `PartialEq`: `move_cost` is an `f32`, and `NaN != NaN` breaks the
/// promise `Eq` makes that every value equals itself.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainDef {
    pub name: String,
    /// Whether a Pawn can walk here at all. Never expressed as a huge `move_cost` (ADR 0005).
    pub passable: bool,
    /// Multiplier on the time a step onto this terrain takes; finite and above 0.
    pub move_cost: f32,
    /// Picture path. The sim ignores it, the renderer loads it.
    pub texture: String,
}

/// One entry of `terrain.ron`, exactly as written.
///
/// `derive(Deserialize)` does Jackson's job, but it generates the parsing code at
/// compile time instead of using reflection at run time. `deny_unknown_fields` turns a
/// misspelt field into an error (Jackson: `FAIL_ON_UNKNOWN_PROPERTIES`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTerrainDef {
    name: String,
    #[serde(default = "default_passable")]
    passable: bool,
    #[serde(default = "default_move_cost")]
    move_cost: f32,
    texture: String,
}

fn default_passable() -> bool {
    true
}

fn default_move_cost() -> f32 {
    1.0
}

/// Handles of the Defs that code needs by name, looked up once while loading, so a
/// missing one fails at startup and never mid-game.
///
/// Prefer finding Defs by property (`passable`); a name lands here only when no
/// property will do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreDefs {
    /// `Soil`: the ground of the start area (ADR 0010).
    pub soil: TerrainDefId,
}

/// One thing wrong with the Def files.
///
/// Each variant carries its own data, which a Java `enum` can't do; the closest match
/// is a sealed interface with one record per case. Nothing is thrown: errors are plain
/// values that you collect in a `Vec` and return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefError {
    /// A file couldn't be read.
    Io { path: PathBuf, message: String },
    /// A file isn't valid RON, or doesn't fit the raw struct. RON stops at the first of
    /// these, so there is at most one per file. `line` and `col` are 1-based.
    Parse {
        file: &'static str,
        line: usize,
        col: usize,
        message: String,
    },
    /// A second Def with a name already used in the same file.
    DuplicateName { file: &'static str, name: String },
    /// A field that parsed, but whose value makes no sense.
    InvalidValue {
        file: &'static str,
        def: String,
        field: &'static str,
        message: String,
    },
    /// A Def that `CoreDefs` needs isn't in the file.
    MissingCoreDef { file: &'static str, name: String },
}

/// `Display` is Java's `toString()` for people; `Debug` (derived) is the one for
/// programmers. Implementing it also gives you `to_string()` for free.
impl fmt::Display for DefError {
    /// One line per error, starting with where to look:
    /// - `Io`: the path, then the message;
    /// - `Parse`: `terrain.ron:12:5: ` (file, line, column), then the message;
    /// - the others: the file, then every other piece of data the variant carries.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DefError::Io { path, message } => {
                write!(f, "File `{}` could not be read: {message}", path.display())
            }
            DefError::Parse {
                file,
                line,
                col,
                message,
            } => {
                write!(
                    f,
                    "Parsing error in file `{file}` on line {line} ({col}): {message}"
                )
            }
            DefError::DuplicateName { file, name } => {
                write!(f, "Def with name `{name}` already exists in file `{file}`")
            }
            DefError::InvalidValue {
                file,
                def,
                field,
                message,
            } => {
                write!(
                    f,
                    "Parsing field `{field}` from def {def} in file `{file}` failed: {message}"
                )
            }
            DefError::MissingCoreDef { file, name } => {
                write!(f, "Missing core definition `{name}` in file `{file}")
            }
        }
    }
}

/// Lets `DefError` be used where any error is expected (Java: `extends Exception`).
impl std::error::Error for DefError {}

/// Every Def, immutable once loaded. `Sim` will own it by value (M6); until then,
/// whoever needs it borrows a `&DefDatabase`. There is no global instance.
#[derive(Debug, Clone, PartialEq)]
pub struct DefDatabase {
    /// Indexed by `TerrainDefId`.
    terrains: Vec<TerrainDef>,
    /// A `BTreeMap`, like Java's `TreeMap`: always iterates in key order. `HashMap`'s
    /// order changes from run to run, so `sim` bans it (ADR 0003).
    terrain_by_name: BTreeMap<String, TerrainDefId>,
    core: CoreDefs,
}

impl DefDatabase {
    /// Loads every Def file in `dir`: reads the files, then does what `from_sources` does.
    ///
    /// # Errors
    ///
    /// `DefError::Io` with the full path of a file that can't be read, otherwise
    /// whatever `from_sources` reports.
    pub fn load_dir(dir: &Path) -> Result<DefDatabase, Vec<DefError>> {
        todo!("read TERRAIN_FILE from dir, then from_sources")
    }

    /// Builds the database from the *contents* of the Def files. For tests of the
    /// loading itself; everything else uses the real files.
    ///
    /// # Errors
    ///
    /// A `DefError::Parse` alone if the file can't be parsed. Otherwise every
    /// remaining error in one go, like a compiler, so nobody fixes a file one error
    /// per run.
    pub fn from_sources(terrain: &str) -> Result<DefDatabase, Vec<DefError>> {
        todo!("parse, resolve, look up CoreDefs, then Ok only if no error was collected")
    }

    /// The Def behind a handle.
    ///
    /// Returns a borrow, not a copy. Written out in full the signature is
    /// `fn terrain<'a>(&'a self, id: TerrainDefId) -> &'a TerrainDef`: the result can't
    /// outlive the database. The compiler fills in that `'a` by itself.
    pub fn terrain(&self, id: TerrainDefId) -> &TerrainDef {
        todo!()
    }

    /// The handle of the terrain called `name`, or `None` if there is none.
    pub fn terrain_id(&self, name: &str) -> Option<TerrainDefId> {
        todo!()
    }

    /// The Defs that code refers to by name.
    pub fn core(&self) -> &CoreDefs {
        &self.core
    }
}

/// Parses the terrain file, turning RON's error into ours.
fn parse_terrain(source: &str) -> Result<Vec<RawTerrainDef>, DefError> {
    ron::from_str(source).map_err(|error| DefError::Parse {
        file: TERRAIN_FILE,
        line: error.span.start.line,
        col: error.span.start.col,
        message: error.code.to_string(),
    })
}

/// Turns raw terrain into resolved terrain plus the name → handle map. Handles count
/// up from 0 in file order.
///
/// Doesn't stop at a problem: it pushes an error and carries on with the next check.
/// - A name seen before is a `DuplicateName`.
/// - A `move_cost` that isn't finite and above 0 is an `InvalidValue` for `"move_cost"`.
///
/// A Def with an invalid value still gets its handle and its name in the map, so one
/// mistake doesn't cause a second, misleading error (such as `Soil` being "missing").
///
/// `raw` is taken by value: you own the `String`s inside and can move them into the
/// result instead of cloning. `errors` is a mutable borrow of the caller's `Vec`.
fn resolve_terrain(
    raw: Vec<RawTerrainDef>,
    errors: &mut Vec<DefError>,
) -> (Vec<TerrainDef>, BTreeMap<String, TerrainDefId>) {
    let mut defs: Vec<TerrainDef> = Vec::new();
    let mut terrain_by_name: BTreeMap<String, TerrainDefId> = BTreeMap::new();

    for (i, raw_def) in raw.into_iter().enumerate() {
        if terrain_by_name
            .insert(
                raw_def.name.clone(),
                TerrainDefId(u16::try_from(i).expect("more than 65,536 terrain Defs")),
            )
            .is_some()
        {
            errors.push(DefError::DuplicateName {
                file: TERRAIN_FILE,
                name: raw_def.name.clone(),
            });
        }

        if !raw_def.move_cost.is_finite() || raw_def.move_cost <= 0.0 {
            errors.push(DefError::InvalidValue {
                file: TERRAIN_FILE,
                def: raw_def.name.clone(),
                field: "move_cost",
                message: format!("Value must be finite and positive: {}", raw_def.move_cost),
            });
        }

        defs.push(TerrainDef {
            name: raw_def.name,
            passable: raw_def.passable,
            move_cost: raw_def.move_cost,
            texture: raw_def.texture,
        })
    }

    (defs, terrain_by_name)
}
