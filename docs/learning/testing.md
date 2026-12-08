# Testing the simulation: from unit tests to Replays

Decision record: [ADR 0012](../adr/0012-public-api-behaviour-tests-and-lockstep-replay.md). Related: [the game loop](game-loop.md) (why the simulation is deterministic), [map generation](map-generation.md) (`TestMap` and the setup API), [debugging](debugging.md) (the same read-only view of `Sim`, used by people instead of tests).

## Why a game can be tested at all

Most games are hard to test because their logic depends on frame timing, a window and real input. Ours doesn't. `sim` has no window, advances in whole Ticks and takes input only as Player actions. A test can do anything the game does: build a world, send actions, call `step()`, look at the result. It runs faster than real time and gives the same answer every time.

## Two places for tests in Rust

Java keeps tests in `src/test/java`, usually in the same package so they can reach package-private members. Rust has two places, each stricter than Java in one direction:

| | Unit test | Integration test |
|---|---|---|
| Where | `#[cfg(test)] mod tests { ... }` at the bottom of the source file | its own file in `sim/tests/` |
| Compiled as | part of the crate, only under `cargo test` | a **separate crate** that depends on `sim` |
| Can see | everything, private items too | only `pub` items |
| We use it for | algorithms: A\*, noise, RNG, Def resolution | **behaviour tests**: build a world, run Ticks, assert outcomes |

Putting behaviour tests outside the crate is deliberate. They can only use the API `app` uses, so if a test can't see something, the renderer probably can't either, and the fix is to add a proper read query.

The name: these are *behaviour* tests, not "scenario tests", because **Scenario** already means the starting conditions of a game.

## Why the helpers are not `#[cfg(test)]`

`#[cfg(test)]` code exists only when *that crate's own* unit tests are compiled. An integration test in `sim/tests/` is a different crate, and so is `render`. Neither can see it. So the helpers live in a normal `pub mod testkit` in `sim`:

- `testkit::defs()` loads the real `defs/*.ron`. Tests check the data the game actually ships.
- `TestMap::from_ascii(&defs, "...")` builds a small world from a picture; builder methods adjust it (`.need(pawn, Hunger, 0.1)`).
- `to_ascii(&Sim)` turns a world back into the same kind of picture.

## Anatomy of a behaviour test

```rust
// sim/tests/construction.rs
use sim::testkit::{self, TestMap, Budget};

#[test]
fn colonist_builds_a_designated_wall_within_a_day() {
    let defs = testkit::defs();
    let mut sim = TestMap::from_ascii(&defs, "
        .......
        .P..w..
        .......")
        .designate_wall((5, 0))
        .build();

    sim.run_until(|s| s.wall_at((5, 0)), Budget::days(1))
       .expect("the Wall should be finished within a Day");
}
```

Note **`run_until`**, not "step 3,412 times". If you assert on an exact Tick, every change to walk speed or build work breaks the test. "Within a Day" states the behaviour you care about. When the budget runs out, the error prints a state dump (the Map as ASCII, each Pawn's Job and Needs, the Reservations), so you see *why* without a debugger.

For a whole-Map check there is a snapshot:

```rust
testkit::assert_ascii!(sim, "
    ..###..
    ..#P#..");
```

## Determinism: two worlds side by side

The promise is: same seed + same Player actions = same game. The test builds **two** `Sim`s, feeds them the same actions, steps them together and compares them after every Tick:

```rust
for tick in 0..ticks {
    a.step();
    b.step();
    assert_eq!(a, b, "runs diverged at Tick {tick}");
}
```

`assert_eq!` needs `PartialEq` (Java's `equals()`) and `Debug` (roughly `toString()` for developers). In Java you would write or generate `equals()` for every class. Here, `#[derive(PartialEq, Debug)]` makes the compiler write both, and it refuses to compile if any field can't be compared. That's a useful check: something that can't be compared, like a closure or a file handle, doesn't belong in simulation state.

Why compare after *every* Tick rather than only at the end? Because "they differ at Tick 18,203" points you to the cause, while "they differ after a Day" just says something is wrong.

It also catches the classic mistake. Rust's `HashMap` seeds its hashing randomly **per instance**, so two maps holding the same keys can iterate in different orders, even in one process. Iterate one in `sim` and the two runs drift apart.

## Replay: proving the log is complete

Running twice proves `step()` is deterministic. It doesn't prove the **Action log** holds everything needed. `Replay::from_log` rebuilds a game from the log alone (seed and Scenario from the header, then each Player action at its Tick), and the test compares that rebuilt game with the original in lockstep. If someone adds a way to change the game that skips the log, such as a Debug action applied directly, this test fails.

## Invariants and the soak test

Some things must *always* be true, whatever happens:

- no Thing or Tile reserved by two Pawns
- a Pawn carries at most one stack
- no stack above its `stack_limit`, at most one Item per Tile
- no Pawn on an impassable Tile
- Items appear and disappear only through eating, building and Debug actions

`Sim::check_invariants()` checks them, and `run_until` calls it after every Tick, so every behaviour test also checks them. The **soak test** then runs ~20 seeds for one Day each while throwing random Player actions at the game. It's poor man's property testing, with no crate. When it fails, it prints the seed and the Action log. That pair reproduces the failure exactly, so you can paste it into a normal test and keep it as a regression test.

## Running them

```
cargo test                      # everything, including the soak test while it stays fast
cargo test -p sim --test needs  # one integration-test file
cargo test -- --ignored         # slow tests, if the soak test ever gets #[ignore]
```
