# How should Defs be stored and loaded in Rust?

Type: research
Status: resolved
Blocked by: 
Map: [Colony engine: first playable slice](../map.md)

## Question

How do Rust projects load data-driven definitions: `serde` with RON, TOML or JSON, and the trade-offs between them? How do people handle references between definitions (an item Def referring to a texture or another Def by name), inheritance/abstract parents (like RimWorld's ParentName), validation errors with good messages, and optionally hot reload? Note what each crate is for, so it can be judged against the crate allowlist.

## Answer

- Use `serde` (derive `Deserialize` on Def structs, `deny_unknown_fields`, `default`) with **RON** files (`ron` crate): Rust-like syntax, comments, native enums, `line:col` errors. TOML has nicer errors but nests and does enums poorly; JSON lacks comments.
- Cross-references: store names as strings, then after loading all files run a resolve pass that maps names to typed handles (`ItemDefId(u16)` indices into a `DefDatabase`), erroring on unknown or duplicate names. This mirrors RimWorld's defName resolution and `[DefOf]`.
- Inheritance (RimWorld `ParentName`/`Abstract` is a merge of the raw XML before it becomes objects): skip it for the slice and use serde defaults. The later upgrade path is to merge untyped trees and then deserialize, which is easier with TOML/JSON than RON.
- Errors: format-crate locations, optionally `serde_path_to_error`, then a `validate()` that collects all semantic errors, run as a `cargo test` over `defs/`. Hot reload via `notify` is deferred.

Details: [research/def-data-formats.md](../research/def-data-formats.md)
