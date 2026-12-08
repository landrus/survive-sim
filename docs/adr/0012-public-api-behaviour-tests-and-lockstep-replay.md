# Testing: behaviour tests through the public API, a `testkit` in `sim`, determinism checked in lockstep

Tests come in two layers. **Algorithm tests** (A\*, noise, RNG, Def resolution) are unit tests in the same file (`#[cfg(test)] mod tests`) and may see private items. **Behaviour tests** build a small world, run Ticks and assert what happened. They live as integration tests in `sim/tests/*.rs` (`construction.rs`, `needs.rs`, `replay.rs`, ...), so they can only drive the game through the same public API `app` uses. They are called *behaviour* tests, not "scenario tests", because Scenario already names the starting conditions of a game (ADR 0010).

**`sim::testkit` is a plain public module, always compiled.** It holds `TestMap` (ADR 0010), `defs()` (loads the real `defs/*.ron`; tests never use their own Def files and change instance state through builders such as `.need(pawn, Hunger, 0.1)`), `to_ascii(&Sim)` and the `assert_ascii!` macro. `#[cfg(test)]` can't be used: integration tests and `render`'s tests (`extract`, `ui::build`, `debug::build` all need a `Sim`) can't see it.

**A behaviour test runs until something happens.** `run_until(predicate, Budget)` steps until the predicate holds and returns the Ticks taken, or fails when the budget runs out. A failure prints a state dump: the Map as ASCII, each Pawn's Job and Needs, and the Reservations. Budgets are generous, so tuning a Def doesn't break tests. `step_n(n)` is kept for "nothing happens" tests. `run_until` checks invariants after every Tick (see below).

**One read API.** Assertions use only the read-only `&Sim` queries the renderer uses. If a test needs to see something new, that query is added to the public read API, not a test-only accessor.

**ASCII snapshots.** `to_ascii` uses the same legend as `TestMap::from_ascii`, so a test can assert a whole Map at once and a failure shows a line-by-line diff. The snapshot shows only the Map layer (terrain, Walls, sites, Pawns, Item letters). Counts and Needs are asserted with normal code. It is hand-written, with no snapshot crate.

**Determinism is checked in lockstep.** All simulation state derives `PartialEq` and `Debug`. A determinism test builds two `Sim`s from the same seed and Scenario, feeds them the same Player actions, steps them side by side and compares them after every Tick. A failure names the first Tick where they differ and prints both with `Debug`. Two `HashMap`s in one process iterate in different orders, so this also catches the forbidden `HashMap` iteration (ADR 0003).

**Replay from the Action log.** `Replay::from_log(&defs, &log) -> Sim` rebuilds a game from the log alone (header seed + Scenario, then each recorded Player action at its Tick). A test runs it in lockstep against the original game. This proves the log is complete, including Debug actions and invalid actions recorded as sent. `Replay` lives in `sim` proper, not `testkit`, because `app` will use it later.

**Invariants.** `Sim::check_invariants() -> Result<(), Vec<Violation>>` is plain code in `sim`, not a `debug_assert!` inside `step()`, so the game doesn't pay for it. Slice invariants: no Thing or Tile reserved twice; a Pawn carries at most one stack; no stack above `stack_limit`; at most one Item per Tile; no Pawn on an impassable Tile; Item counts change only through eating, building and Debug actions.

**Soak test.** About 20 seeds × 1 Day, each applying random Player actions (Wall Designations, cancels, Debug actions) drawn from a test-only RNG sub-stream, checking invariants every Tick. A failure prints the seed and the Action log, so it can be replayed. It runs in normal `cargo test` while it takes under ~5 s in release mode; otherwise it is marked `#[ignore]` and run with `cargo test -- --ignored`.

**Still no test crates** (ADR 0001 stands): no `proptest` (the soak test covers it), no `insta` (ASCII snapshots), no `criterion` (the F8 readout covers performance in the slice).

## Considered options

- **Behaviour tests as unit tests inside `sim`**: they could reach private state, which makes them break on every refactor and lets the public read API stay incomplete.
- **`testkit` behind a Cargo feature or in its own crate**: features are unified across a workspace, so a feature would be on everywhere anyway; a separate crate adds a crate for a few hundred lines.
- **Fixed `step_n(N)` then assert**: brittle. Every Def tweak shifts the exact Tick something happens.
- **Test-only accessors**: tests would see a different game than the renderer and debug views do.
- **A hand-written `Sim::checksum()`** (ADR 0003 as first written): needed only when comparing across processes, and it is a list of fields to keep in sync by hand. Deferred to save/load or desync checks.
- **Comparing `format!("{:?}")` strings**: slow, and it hides which field differs.
- **Separate test Defs**: more stable, but tests would check data the game never loads.

## Consequences

- The public read API of `Sim` grows to cover everything tests assert. The renderer and debug views benefit from it.
- Every state type needs `#[derive(PartialEq, Debug)]`. A type that can't derive them, such as a closure or a handle to the outside world, doesn't belong in simulation state.
- Amends ADR 0003: "compares state checksums" becomes "compares two runs in lockstep with `PartialEq`, reporting the first differing Tick".
- A soak failure is a seed plus an Action log, so it reproduces exactly and can become a fixed regression test.
