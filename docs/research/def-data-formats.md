# How should Defs be stored and loaded in Rust?

Research for [ticket 04](https://github.com/landrus/survive-sim/issues/5). Sources are primary: crate docs (docs.rs, serde.rs, the ron README via Context7) and the RimWorld modding wiki for how RimWorld does it.

## TL;DR

- **serde** does the heavy lifting regardless of format. You `#[derive(Deserialize)]` a Rust struct, and any format crate can fill it in. The file format is close to a swappable detail.
- **Recommended format: RON** (`ron` crate). It looks like Rust, has comments and trailing commas, writes Rust enums naturally (`Terrain(Soil)`), and reports errors as `line:col`. Second choice: **TOML**, which has the best error messages but nests poorly. **JSON** is a poor fit for hand-written files because it has no comments.
- **References between Defs:** store the other Def's name as a string in the file. After *all* files are loaded, run a **resolve pass** that turns each name into a typed handle (an index into a `Vec`), and report any name that doesn't exist. This is what RimWorld does. It resolves cross-references "by both Type and defName" after loading.
- **Inheritance (RimWorld's `ParentName`/`Abstract`)** isn't something serde does. RimWorld merges the *raw XML* before turning it into objects. The Rust version of that: parse each file into a loose, untyped tree, merge child-over-parent, then deserialize the merged tree into the typed struct. That works cleanly with `toml::Table` or `serde_json::Value`, and less well with `ron::Value`, which loses enum variant names. For the first slice, **skip inheritance**; serde's `#[serde(default)]` covers most of the need.
- **Good errors** come in three layers: (1) syntax and type errors with line:col, from the format crate; (2) *where* in the structure it failed, from `serde_path_to_error`, optional; (3) semantic checks in your own `validate()` pass (unknown Def name, negative values, duplicates), which collect *all* problems before failing.
- **Hot reload** is optional and can wait. `notify` watches files. On change, reload everything and swap the whole Def database only if loading succeeded.

## What each crate is, in plain terms

| Crate | What it is | Java analogue | Needed? |
|---|---|---|---|
| `serde` (+ `derive` feature) | A framework, not a format. It defines two traits, `Serialize` and `Deserialize`, and a derive macro that writes the code to build your struct from *any* format. Formats are separate crates that plug in. | Jackson's `ObjectMapper` plus annotations, minus the reflection. The code is generated at compile time. | Yes. It's the de-facto standard and everything else builds on it. |
| `ron` | Parser/writer for RON (Rusty Object Notation), a text format whose syntax mirrors Rust's own struct, enum, tuple and `Option` syntax. Plugs into serde. | None; imagine a JSON whose syntax was Java constructor calls. | If RON is chosen. |
| `toml` | Parser/writer for TOML, the format of `Cargo.toml`. Plugs into serde. | `.properties` files grown up, with sections and arrays. | If TOML is chosen. |
| `serde_json` | Parser/writer for JSON. Plugs into serde. Also has an untyped `Value` tree. | Jackson's `JsonNode`. | Only if JSON is chosen, or as an untyped tree for merging. |
| `serde_path_to_error` | Wraps any serde deserializer and remembers the path being parsed, so an error says `dependencies.serde.version` rather than just "expected string". | Jackson's `JsonMappingException.getPath()`. | Optional nicety. |
| `notify` | Cross-platform "tell me when files in this folder change" (uses the OS's file-watch APIs). Currently v9. | `java.nio.file.WatchService`. | Only for hot reload; defer. |

All of these are data and IO utilities, not engine, ECS or pathfinding crates, so they fit the foundational-crates spirit of the allowlist ([ticket 05](https://github.com/landrus/survive-sim/issues/6)).

## How serde works (Java contrast)

```rust
use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]        // typo in a field name = error, not silently ignored
struct TerrainDef {
    def_name: String,
    label: String,
    #[serde(default = "default_move_cost")] // missing in file -> call this fn
    move_cost: u32,
    #[serde(default)]                // missing -> Default::default() (false)
    impassable: bool,
    texture: String,                 // a path, resolved later
}
fn default_move_cost() -> u32 { 1 }
```

- `#[derive(Deserialize)]` generates the parsing code at compile time. No reflection and no runtime annotation scanning like Jackson.
- `#[serde(default)]` / `#[serde(default = "path")]`: if the field is missing from the input, use `Default::default()` or call the function ([serde.rs/attr-default](https://serde.rs/attr-default.html)). This is the cheap substitute for inheritance: shared defaults live in Rust code.
- `#[serde(deny_unknown_fields)]`: "Always error during deserialization when encountering unknown fields. When this attribute is not present, by default unknown fields are ignored" ([container attrs](https://serde.rs/container-attrs.html)). **Use it on every Def struct**, so a typo like `moveCost` fails loudly. Caveat: it can't be combined with `#[serde(flatten)]`.
- `#[serde(try_from = "RawType")]`: deserialize into `RawType`, then convert with `TryFrom`, whose error must implement `Display` ([container attrs](https://serde.rs/container-attrs.html)). This is a hook for per-Def validation at parse time.
- `#[serde(deserialize_with = "fn")]`: custom parsing for one field ([field attrs](https://serde.rs/field-attrs.html)).
- Enums: by default serde uses "externally tagged" enums. `#[serde(untagged)]` exists but gives poor errors ("When no variant matches, `untagged` does not produce an informative error") and RON supports it only partially. Avoid it in Defs.

## Format comparison

The same terrain Def in each format.

**RON**
```ron
// terrains.ron
[
    (
        def_name: "Soil",
        label: "soil",
        move_cost: 1,
        texture: "terrain/soil.png",
    ),
    (
        def_name: "Water",
        label: "shallow water",
        move_cost: 3,
        impassable: false,
        texture: "terrain/water.png",   // trailing commas are fine
    ),
]
```

**TOML**
```toml
[[terrain]]
def_name = "Soil"
label = "soil"
move_cost = 1
texture = "terrain/soil.png"

[[terrain]]
def_name = "Water"
label = "shallow water"
move_cost = 3
texture = "terrain/water.png"
```

**JSON** looks the same as RON but with quoted keys, no comments, and no trailing commas.

| | RON | TOML | JSON |
|---|---|---|---|
| Comments | Yes | Yes | No (not in the JSON spec) |
| Rust enums (`Job::Haul { .. }`) | Native: `Haul(item: "Wood")` | Awkward (tables, tag fields) | Awkward (`{"Haul": {...}}`) |
| Deep nesting (Def -> props -> list of structs) | Natural | Gets verbose (`[[a.b.c]]`) | Natural |
| Error location | `SpannedError` with `span` (1-based `line:col`, start and end), displays as `line:col: message` | Best: shows the source line with a caret, e.g. `TOML parse error at line 1, column 10 \| ... ^ Unexpected 'a'` | `Error::line()` / `column()`, 1-based, plus `classify()` into Syntax/Data/Eof |
| Self-describing (works with `untagged`, `flatten`, untyped `Value`) | Partly. The README warns `flatten`/`untagged`/internally tagged enums have "limited support", and `ron::Value` "does not store enums" | Yes | Yes |
| Familiar to others / tooling | Rust-niche | Cargo users know it | Universal |
| Untyped tree for merging (inheritance) | `ron::Value`, lossy for enums | `toml::Table` / `toml::Value`, good | `serde_json::Value`, good |

Sources: ron README and docs via Context7 (`/ron-rs/ron`): `from_str` returns `SpannedResult<T>`, the `Span`/`Position` structs, and the "Limitations" section. toml docs: `toml::from_str` and the `Display for Error` example (docs.rs/toml). serde_json: `Error::line/column/classify` (docs.rs/serde_json).

**Recommendation: RON for Defs.** The learning goal favors a format that maps one-to-one onto Rust types, enums especially. Job and Need Defs will want enum fields, and RON writes them as `kind: Haul`. Its errors give line:col, which is enough. Avoid `flatten`/`untagged` in Def structs, which is good advice anyway for clear errors. If inheritance via raw-tree merging becomes important later, that's the one point where TOML or JSON would be easier. Because serde decouples the struct from the format, switching costs a few lines in the loader plus rewriting data files.

## References between Defs

**How RimWorld does it.** A field typed as another Def (e.g. `ingestSound` of type `SoundDef`) is written in XML as just the target's `defName` (`<ingestSound>Slurp</ingestSound>`). "RimWorld resolves these by both Type and defName" ([XML Defs](https://rimworldwiki.com/wiki/Modding_Tutorials/XML_Defs)). C# code grabs well-known Defs via `[DefOf]` classes, whose static fields get "a value, matching the name of the variable to the defName of a Def of that type" after loading ([Mending job tutorial](https://rimworldwiki.com/wiki/Modding_Tutorials/Code_MendingJob)).

**The Rust pattern: two phases, raw then resolved.**

```rust
// Phase 1: what the file says (serde fills this)
#[derive(Deserialize)]
struct RawItemDef { def_name: String, stack_limit: u32, made_from: Option<String> }

// Phase 2: what the game uses
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct ItemDefId(u16);            // a "handle": index into DefDatabase.items

struct ItemDef { name: String, stack_limit: u32, made_from: Option<ItemDefId> }

struct DefDatabase {
    items: Vec<ItemDef>,
    item_by_name: HashMap<String, ItemDefId>,
    // terrains, buildings, ...
}
```

1. Load every file of every Def type into `Raw*` structs.
2. Assign each Def an ID in load order and build the name -> ID maps. Duplicate names are an error here.
3. Resolve: convert each `Raw*` into the final struct, looking names up in the maps. An unknown name becomes an error message like `items.ron: ItemDef "WoodWall" -> made_from "Wod": no ItemDef with that name`.

Why handles (`ItemDefId(u16)`) rather than references (`&ItemDef`) or `Rc<ItemDef>`. This is a Rust-specific point; in Java you'd just hold the object reference.
- `&ItemDef` borrows from the database, so the lifetime spreads into every struct that holds one. That's painful while learning.
- IDs are `Copy`, tiny, hashable, and deterministic. They're also trivially saveable later, and the sim stays plain data.
- The `[DefOf]` equivalent is a struct of IDs looked up once after loading (`struct CoreDefs { soil: TerrainDefId, wall: BuildingDefId }`). It fails at startup if a required Def is missing, never mid-game.

Texture references work the same way. The Def stores a path string. The renderer, not the simulation, resolves it into an atlas region later. That keeps the headless sim free of GPU types.

## Inheritance (RimWorld `ParentName` / `Abstract`)

**What RimWorld does** ([XML file structure: Inheritance](https://rimworldwiki.com/wiki/Modding_Tutorials/XML_file_structure)):
- `Name="BaseGun"` gives a node a name for inheritance. `ParentName="BaseGun"` makes a node "take all contents from" that parent.
- `Abstract="True"` means "the contents of this tag aren't instantiated". It exists only to be inherited from.
- Scalars in the child **overwrite** the parent; **lists append** to the parent's list. `Inherit="False"` on a child element stops inheriting that element, e.g. to *replace* a list.
- This happens on the **XML tree before it becomes objects**. Inheritance is a textual merge, not C# class inheritance.

**Rust options, from simplest:**
1. **No inheritance; use serde defaults.** Shared values live in `#[serde(default = ...)]` functions or `Default` impls. Zero extra code, and fine for a slice with about 3 terrains, 2 items and 1 wall.
2. **Merge untyped trees, then deserialize** (the RimWorld way). Parse each Def into a loose tree (`toml::Table` or `serde_json::Value`), recursively merge parent into child (maps merge, scalars overwrite, lists append unless marked), drop abstract ones, then turn the merged tree into the typed struct (`serde_json::from_value`, or `Value::try_into` for toml). About 50 lines, and a nice exercise in recursion and pattern matching on enums. With RON this is awkward, because `ron::Value` "does not store enums" and you'd lose `Haul` vs `Build` variant names. That's the main argument for TOML/JSON if inheritance matters.
3. **Typed partial structs**: a `PartialItemDef` with every field `Option<T>`, plus a hand-written `merge(parent)` and then `finish() -> Result<ItemDef, Error>`. Type-safe and works with RON, but it doubles the struct definitions. (Crates exist to generate this; they're unnecessary for learning.)

Suggestion: start with (1). Note (2) as the upgrade path. If it's ever needed, it can be done by parsing RON into a typed "raw" form or by switching the inheriting Def types to TOML.

## Validation errors with good messages

Three layers:

1. **Syntax/type errors (free).** Every format crate gives a location: RON `SpannedError` (`line:col: message`), TOML a caret-annotated snippet, JSON `line()`/`column()`. Prefix the file path yourself, e.g. `defs/terrain.ron:12:5: expected integer`.
2. **Structural path (optional).** `serde_path_to_error::deserialize(deserializer)` wraps any format's deserializer, and its error's `path()` gives e.g. `dependencies.serde.version` (example from [docs.rs](https://docs.rs/serde_path_to_error/latest/serde_path_to_error/)). That's handy when one file holds a list of 30 Defs.
3. **Semantic validation (your code).** After resolving, a `validate(&DefDatabase) -> Vec<DefError>` checks things serde can't: unknown references, duplicate `def_name`, `move_cost > 0`, a wall's `build_cost` referring to a real item. **Collect all errors and print them together** rather than stopping at the first, like a compiler does. Make it a unit test: `cargo test` loads the real `defs/` folder and asserts no errors. That gives the data files CI coverage for free, which suits the headless, testable sim.

Plus `#[serde(deny_unknown_fields)]` everywhere, so typos are errors.

Rust contrast: errors are values (`Result<T, E>`), not exceptions. A `DefError` enum with variants like `Parse { file, line, col, msg }` and `UnknownRef { file, def, field, name }`, plus an `impl Display`, is the idiomatic shape. The learner can type this one.

## Hot reload (optional)

- `notify::recommended_watcher(tx)` picks the best OS backend. `watcher.watch(path, RecursiveMode::Recursive)` then sends events over a `std::sync::mpsc` channel ([docs.rs/notify](https://docs.rs/notify/latest/notify/)). Editors often write a file in several steps, so real use adds debouncing. The notify project ships separate debouncer crates (`notify-debouncer-mini`/`-full`), or you can ignore events within ~100 ms of each other.
- Simplest correct strategy: on any change, **re-run the whole load + resolve + validate pipeline**. If it succeeds, swap in the new `DefDatabase`. If it fails, log the errors and keep the old one.
- Catch: live game objects hold `ItemDefId`s. Reloading is safe if IDs stay stable, e.g. reassigned in the same order, or keyed by name. Removing a Def mid-game breaks them. That's fine for tweaking numbers, and the reason to defer hot reload past the first slice.
- Because the sim is headless, a cheaper alternative early on is simply to restart. Startup with a handful of Defs is instant.

## Suggested shape for the slice

- `defs/*.ron`, one file per Def type (`terrain.ron`, `items.ron`, `buildings.ron`, `needs.ron`), each a list of Defs.
- Crates: `serde` (with `derive`) and `ron`. Optionally `serde_path_to_error`. `notify` later.
- Pipeline: `load_raw` -> `assign_ids` -> `resolve` -> `validate` -> `DefDatabase` (+ `CoreDefs` lookups), all in the simulation crate with no window dependency, tested with `cargo test`.
- No inheritance in the slice; use serde defaults. Revisit with untyped-tree merging if Defs multiply.
