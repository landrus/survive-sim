# Debug tools: making the invisible visible

Decision record: [ADR 0011](../adr/0011-debug-tools-outside-sim-state.md). Related: [input](input.md) (where debug keys enter), [UI](ui.md) (the text and panels debug views reuse), [pathfinding](pathfinding.md) and [Pawn AI](pawn-ai.md) (the systems the overlays reveal), [the game loop](game-loop.md) (why cheats must be logged).

## Why a game needs its own debugger

In Java you debug a service with breakpoints and log lines. That still works here, but a game has a problem a service doesn't: most of what matters is **spatial and changes over time**. "Why did Bob walk around the lake?" is hard to answer from a breakpoint in A\*, with 400 nodes in the open set. It's easy to answer if the explored Tiles are painted on screen, shaded by cost.

So game engines grow **debug overlays**: extra drawings over the world that show internal state, such as paths, claims, regions and rebuilds. Every serious engine has them. We build ours alongside each system, so you can see a system while you write it.

## Rule 1: debug views only read

Our `sim` is deterministic: same seed + same Player actions = same game. A debug tool must never break that. So:

- **`sim` stores nothing for debugging.** No "last explored set" field and no trace buffers.
- Debug views read `&Sim` through ordinary queries, exactly like the renderer's `extract`. A shared borrow (`&Sim`) is the compiler's guarantee that they can't change anything. In Java you'd hope nobody calls a setter; in Rust it doesn't compile.
- When a view needs more than the live state, it **recomputes** it with a pure function. The path probe runs `pathfinding::find_path_traced(&map, from, goal)` on the spot. It's the same search the Pawns use, but it also returns which Tiles it explored. A pure function can be called as often as you like without changing anything.

All of it lives in one module, `render::debug::build(&Sim, &DebugView, &Camera)`, which returns quads like everything else.

## Rule 2: toggles are view state, cheats are Player actions

Two kinds of debug input look alike but are very different:

| You press… | It changes | Logged? | Why |
|---|---|---|---|
| F3 (show paths) | `DebugView` in `app` | no | Like the Camera: it changes what you *see*, not the game |
| `.` (step one Tick) | the Clock | no | Pausing and stepping are real-time concerns |
| Shift+F10 (make Bob hungry) | `Sim` | **yes** | It changes the game, so a replay must contain it |

Cheats are just more `PlayerAction` variants (`PlayerAction::Debug(..)`). Replaying a bug report then reproduces the cheat too, so the bug comes back every time.

## Logging: the "why" channel

Overlays show **now**. Logs show **history**, such as "why did Bob drop the wood?". The `log` crate is the facade (like SLF4J) and `env_logger` the backend (like Logback), set up only in `app`.

```rust
log::debug!("t={} {}: chose {} (work giver: {})", tick, pawn.name, job, giver);
```

Turn one area on with `RUST_LOG=sim::ai=debug cargo run`. Targets default to the module path, the same way SLF4J loggers are usually named after the class. Levels: `error` broken invariant, `warn` recovered surprise, `info` lifecycle, `debug` one line per decision, `trace` per-Tick noise.

Logging inside `sim` is fine, even though it's a side effect: it is output only, and nothing ever reads it back into the game.

## The keys

| Key | Shows |
|---|---|
| F1 | help panel: every debug key and whether it is on |
| F2–F6 | overlays: paths, Reservations, reachability, Chunk rebuilds, grid + hover readout |
| hold (probe key) | A\* from the selected Pawn to the hovered Tile, explored Tiles shaded |
| F7 | detailed Pawn view: raw Needs, Job step, Reservations, path, Ticks in Job |
| F8 | performance: frame time, Tick time, instances, Chunks rebuilt |
| `.` | one Tick while paused |
| Shift+F9/F10/F11 | cheats: spawn Item, Needs near urgent, finish site |
