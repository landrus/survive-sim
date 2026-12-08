# Deterministic fixed-Tick simulation, driven by logged Player actions

The simulation advances only through `Sim::step()`, which runs exactly one Tick and takes no `dt`; 60 Ticks make one game-second at 1×. Real time, pause and speed (Pause / 1× / 3× / 6×) exist only in the `app` crate: its clock keeps a fixed-step accumulator, calls `step()` as often as the speed demands, caps Ticks per frame (dropping leftover debt instead of spiralling), and the renderer draws the latest state without interpolation. Player intent enters as `Sim::apply(PlayerAction)`, a closed enum, called only between `step()` calls (so it works while paused); valid parts apply, invalid parts are skipped and reported, and every action is recorded *as sent* with its Tick in an input log. Same seed + same input log = same game.

## Rules for the `sim` crate

(The wall-clock and `HashMap`/`HashSet` rules are enforced as clippy errors by `clippy.toml`; see ADR 0013.)

- No wall-clock time (`Instant`, `SystemTime`).
- One seed per game, split into named RNG sub-streams (Map generation, simulation); `Sim` owns the simulation stream. (Amended by ADR 0010; first written as "one seeded RNG stream".)
- Never iterate `std::collections::HashMap`/`HashSet` (randomly seeded per process); use `Vec`, arenas or `BTreeMap`.
- Floats are allowed: determinism is promised for the same binary on the same machine, not bit-exact across platforms.
- A test runs the same seed and input log twice in lockstep and compares the two states with `PartialEq` after every Tick, reporting the first Tick where they differ. (Amended by ADR 0012; first written as "compares state checksums".)

## Tick structure

`step()` runs hand-written phases in a fixed order: Needs decay → each Pawn in id order (choose a Job if idle, else advance it, including movement) → advance the Tick counter. Each phase has a `Cadence { interval, offset }` and runs when `tick % interval == offset`; every interval is 1 in the slice. Rates are expressed per unit of game time and scaled by the interval, so a phase can later run every N Ticks (and per-Pawn work be staggered by `(tick + pawn_id) % interval`) without changing outcomes beyond granularity. One Day is 60,000 Ticks; Need rates are tuned to ~2–3 meals and one sleep per Day.

## Targets

Slice: a 128×128 Map, 3 Colonists, one Tick well under 1 ms (6× = 360 Ticks/s). 250×250 with ~20 Pawns should stay plausible later.

## Considered options

- **Variable timestep** (`update(dt)`): the default in many game tutorials, but breaks determinism and makes tests depend on timing.
- **Speed as simulation state**: would pull a real-time concept into the deterministic core for nothing.
- **Queue Player actions for the next Tick**: nothing would appear while paused without a special case.
- **Fixed-point maths**: cross-platform bit-exactness isn't needed (no lockstep multiplayer) and would make Needs and movement awkward.
- **Render interpolation**: unnecessary at 60 Ticks/s; a possible later exercise.

## Consequences

- The input log plus seed is a full replay, the foundation for replay tests and later save/load.
- Speed changes and pause never touch `sim`; tests drive the simulation by calling `step()` N times.
