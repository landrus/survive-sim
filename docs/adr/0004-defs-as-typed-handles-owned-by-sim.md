# Defs: RON files resolved into typed handles, owned by `Sim`

Content lives in `defs/` at the workspace root, one RON file per Def kind (`terrain.ron`, `items.ron`, `walls.ron`, `needs.ron`, and `scenarios.ron`, added by ADR 0010), each a list of Defs keyed by a PascalCase `name`. Loading runs one pipeline: raw structs (serde, `deny_unknown_fields`) → assign ids in file order → resolve names into handles and human units into per-Tick values → validate, collecting every error. `DefDatabase::load_dir(path)` serves the app and the test over the real `defs/`; `DefDatabase::from_sources(..)` serves unit tests with inline Defs. If loading fails the app prints all errors and exits before opening a window.

## Runtime shape

- `Sim` owns the `DefDatabase` by value; it is immutable after loading. No globals; the renderer reads it through `&Sim`.
- One typed `Copy` handle per kind: `TerrainDefId(u16)`, `ItemDefId(u16)`, `WallDefId(u16)`, `NeedDefId(u8)`, an index into that kind's `Vec`. Only the database mints them.
- Instances hold handles, never copies of Def data: `Tile { terrain, wall: Option<WallDefId> }`, `Item { def, count }`, `ConstructionSite { wall, .. }`, a Pawn's Need levels indexed by `NeedDefId`.
- Code finds Defs by property first (food = an `ItemDef` with `nutrition`; a `NeedDef` has `satisfied_by: Eat | Sleep`). What can't be a property goes in a small `CoreDefs` struct of handles, looked up by name at load time, so a missing Def fails at startup, never mid-game.
- Files use human units (`decay_per_day`, `eat_duration_secs`); the resolve step converts them once into per-Tick values, so the simulation only sees Ticks.
- Each Def carries a `texture` path string the sim ignores; the renderer maps `DefId` → atlas region at startup.

## Considered options

- **A `JobDef` kind**: Job kinds differ by behaviour (Rust code: one enum variant and its steps each), not by data, so a JobDef would only mirror the enum. Job tunables live on the Def acted on (`WallDef.work_to_build`, `ItemDef.nutrition`, `NeedDef` rates). Can be added later, e.g. for UI labels.
- **`&ItemDef` references or `Rc<ItemDef>`**: lifetimes would spread through every struct holding one; handles are tiny, `Copy`, hashable, deterministic and saveable.
- **A global `OnceLock<DefDatabase>`** (the Java singleton): hides a dependency and makes parallel tests with different Def sets awkward.
- **`Arc<DefDatabase>` shared with the renderer**: no need for separate ownership.
- **Ticks in Def files**: unreadable numbers (`0.0000416` per Tick).
- **Render-side Def files for textures**: purer headlessness, but two files to keep in step per Def.

## Consequences

- Handles appear throughout `sim`; changing this later is a codebase-wide refactor.
- Hot reload stays possible if ids are reassigned in the same order; deferred.
- Inheritance (`ParentName`) is skipped; shared values use serde defaults.
