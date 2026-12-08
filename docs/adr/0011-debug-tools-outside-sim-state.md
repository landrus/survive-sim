# Debug tools: read-only views in `render::debug`, toggled as view state, cheats as logged Player actions

Debug tools are part of the slice, not an afterthought. **`sim` holds no debug state.** Every debug view reads `&Sim` through ordinary read-only queries, the same rule as `extract` (ADR 0007). Anything a view needs beyond the live state is **recomputed on demand by a pure function**. For example, the path probe calls `pathfinding::find_path_traced(&map, from, goal)`, which returns the path and the explored Tiles with their costs. The real Tick never records anything for debugging. There is no cargo feature and no `#[cfg]`: debug code is always compiled in.

**One pure module.** `render::debug::build(&Sim, &DebugView, &Camera) -> DebugOutput` returns world-overlay instances (drawn on the overlay layer, ADR 0007) and UI instances (ADR 0009). It is separate from `extract` and `ui::build` and unit-tested like them.

**Toggles are view state.** The Controller gains a fifth Effect, `Effect::Debug(DebugChange)`, which changes a `DebugView { overlays, pawn_details, perf }` owned by `app`. Like Camera, Clock and selection, it is never logged and never reaches `Sim` (amends ADR 0008). Keys: **F1** help panel (every debug key and whether it is on), **F2–F6** overlays, **F7** detailed Pawn view, **F8** performance readout. Everything starts off. **`.`** steps exactly one Tick while paused; this is a Clock effect.

**What the slice builds:**

- **Overlays:** Pawn paths and targets; Reservations (Pawn → reserved Thing or Tile); reachability components (one tint per component); Chunk rebuilds (a short flash when a Chunk's version moves); Tile grid lines with a hover readout (coordinates, terrain, `move_cost`); a **path probe** (hold a key: A\* from the selected Pawn to the hovered Tile, explored Tiles shaded by cost, plus the path).
- **Detailed Pawn view** below the Inspector: raw Need values with seek/urgent thresholds, the Job's variant and step via `Debug` formatting, Reservations held, remaining path length and next Tile, Ticks spent in the current Job.
- **Performance readout** (`app` measures with `Instant`): frame time, Ticks this frame and the last Tick's duration, instances per layer, Chunks rebuilt this frame, Player-action log size.

**Cheats go through the log.** `PlayerAction::Debug(DebugAction)` with `SpawnItem { def, count, tile }`, `SetNeedsNearUrgent { pawn }`, `FinishSite { tile }`, triggered by **Shift+F9/F10/F11** on the hovered Tile or selected Pawn. They are applied and logged like any other Player action, so replay stays exact.

**Logging conventions.** `log` facade, `env_logger` set up only in `app`. Levels: `error` broken invariant, `warn` recovered surprise (failed re-path, missing texture), `info` lifecycle (Defs loaded, Map generated, Wall finished), `debug` one line per sim decision (Job chosen with the work giver or Need behind it, Job finished, Job failed with reason), `trace` per-Tick detail. Targets are the default module path (`RUST_LOG=sim::ai=debug`). Every `sim` line starts with `t=<tick>` and names the Pawn where there is one. Logging is output only and never feeds back into state, so it is allowed in `sim`. The log is how you find out why a Pawn chose a Job; the detailed Pawn view only shows the current state.

**When each tool is built:** in the same milestone as the system it reveals. Logging comes first. Grid and hover go with Map rendering, the Chunk flash with Chunk caching, paths, reachability and the probe with pathfinding, and Reservations, the detailed Pawn view and the debug actions with Jobs. One-Tick stepping goes with the clock and the perf readout with UI text. Overlays without text don't wait for the UI milestone.

## Considered options

- **Debug data recorded inside `sim` behind a cargo feature** (`#ifdef DEBUG` style): richer traces such as a record of every job choice, but it adds state that can differ between builds, and the code is easy to break unnoticed when the feature is off.
- **Overlays inside `extract` / `ui::build`**: fewer modules, but mixes debug views into the code paths the game relies on.
- **A text dev console**: flexible, but needs text input, a parser and its own way into the log. It's a side project, out of scope for the slice.
- **Cheats that change `Sim` directly**: simpler, but break exact replay (ADR 0003).
- **A job-choice trace shown in the UI**: the `debug` log already says why, without new state.
- **An in-game log panel**: needs a custom logger backend in place of `env_logger`. Deferred.

## Consequences

- Debug views cost nothing when off, and they can't make `sim` behave differently.
- Pathfinding exposes a traced variant. Both variants share one search so they can't drift apart.
- The Player-action log can contain debug actions. A replay reproduces them, which is what you want when chasing a bug.
- Each milestone ships with a way to see the system it adds.
