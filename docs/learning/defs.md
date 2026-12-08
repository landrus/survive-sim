# Defs: data, handles, and what belongs in code

Decision record: [ADR 0004](../adr/0004-defs-as-typed-handles-owned-by-sim.md). Format research: [def-data-formats.md](../research/def-data-formats.md).

## What a Def is

A Def describes a *kind* of thing: "Soil has move cost 1", "a Meal gives 0.8 nutrition". A live instance (a Tile, an Item stack) only stores what is unique to *it* (how many Meals are in this stack) plus a pointer to its Def.

In Java you'd model this as a class `ItemDef` and give each `Item` a field `ItemDef def`: an object reference, kept alive by the garbage collector. Rust has no GC, so "a pointer to the Def" needs a decision.

## Why a handle, not a reference

Options for `Item.def` in Rust:

| Option | What it means | Problem |
|---|---|---|
| `&ItemDef` | a borrow of the Def inside the database | The borrow has a *lifetime*: `Item<'a>`, `Map<'a>`, `Sim<'a>`… it spreads into every struct that holds one, and the borrow checker then fights any mutation of `Sim`. |
| `Rc<ItemDef>` / `Arc<ItemDef>` | reference-counted shared pointer, closest to a Java reference | Works, but costs a counter update per clone, isn't `Copy`, can't be compared or saved cheaply, and isn't needed: Defs never die during a game. |
| `ItemDefId(u16)` | an index into `DefDatabase.items` | None worth worrying about. Look it up with `sim.defs.item(id)`. |

A **handle** is just a number with a type around it:

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ItemDefId(u16);   // field private: only the database can make one
```

It is `Copy` (passed around like an `int`), deterministic (assigned in file order), trivially saveable, and the *newtype* stops you passing an `ItemDefId` where a `WallDefId` is wanted, a mistake Java would only catch if you'd written two classes.

The same idea is used for Things in [ADR 0002](../adr/0002-typed-arenas-for-things.md) (generational arena ids). It's the standard Rust answer to "objects pointing at objects".

## Why not a singleton

Java's reflex is `DefDatabase.getInstance()`. Rust's equivalent is a `static DEFS: OnceLock<DefDatabase>`. It compiles, but:

- every function that reads it has a hidden dependency;
- `cargo test` runs tests in parallel threads in one process, and a global can be set only once, so two tests can't use two different small Def sets.

Instead `Sim` owns the database (`sim.defs`), and code that needs it receives `&DefDatabase` or `&Sim`. Passing it explicitly is a little more typing and a lot more honesty.

## Behaviour vs data: why there's no JobDef

A Def pays off when variants **differ only in numbers**, so adding one needs no code: a tenth terrain is a new line in `terrain.ron`.

Job kinds (haul, build, eat, sleep) differ in **behaviour**: walk to food, pick it up, eat for N Ticks; vs walk to a Construction site, add work each Tick. That's code, a Rust `enum` with a variant per Job kind. A new Job kind always needs new Rust code, so a `JobDef` would merely repeat the enum.

In Java terms: Job kinds are like an `enum` whose constants carry methods; Defs are like config rows read into one class.

The *numbers* that tune Jobs still live in data, on the Def being acted on: `WallDef.work_to_build`, `ItemDef.nutrition`, `NeedDef` decay rates.

## Find Defs by property, not by name

Code sometimes needs specific Defs. Prefer asking a *property* ("any Item with `nutrition`", "the Need with `satisfied_by: Sleep`") over a *name* (`"Meal"`). Properties keep the code working when content changes. Where a name is unavoidable, it's looked up once at load time into a `CoreDefs` struct, so a typo fails at startup, not three hours into a game (RimWorld's `[DefOf]`).

## Human units in, Ticks out

Def files say `decay_per_day: 2.5`. The resolve step, which already turns names into handles, also turns human units into per-Tick values (`/ 60_000` for a Day). Same pattern twice: a *raw* form for people, a *resolved* form for the engine.
