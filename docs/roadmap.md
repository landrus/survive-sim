# Roadmap: the first playable slice

The slice is built in 14 milestones, in this order. Each is one GitHub issue (with its Brief: what gets built, the concepts, the Java contrast), one `m<N>-<slug>` branch and one squash-merged PR. How a milestone runs: [tooling](learning/tooling.md#how-a-milestone-runs). Why this order: [In what order is the slice built, and what does each step teach?](https://github.com/landrus/survive-sim/issues/13).

| # | Milestone | Ends in |
|---|---|---|
| M0 | [Workspace, toolchain, lints and CI](https://github.com/landrus/survive-sim/issues/20) | green CI on the empty `sim`/`render`/`app` workspace (Claude writes it, you review) |
| M1 | [Map and Tiles](https://github.com/landrus/survive-sim/issues/21) | `TestMap` ASCII round-trip tests |
| M2 | [Defs replace the terrain enum](https://github.com/landrus/survive-sim/issues/22) | Def loading and validation test |
| M3 | [Window and first quad](https://github.com/landrus/survive-sim/issues/23) | a window showing one textured quad |
| M4 | [Tile rendering, Camera and input Controller](https://github.com/landrus/survive-sim/issues/24) | the Map on screen, pan and zoom |
| M5 | [RNG, Map generation and Scenario](https://github.com/landrus/survive-sim/issues/25) | different seeds give different Maps |
| M6 | [Tick loop, Clock and Player actions](https://github.com/landrus/survive-sim/issues/26) | pause, speed, single-step; lockstep determinism test |
| M7 | [UI text pipeline](https://github.com/landrus/survive-sim/issues/27) | clock and speed on screen |
| M8 | [Arena and Pawns](https://github.com/landrus/survive-sim/issues/28) | 3 Colonists drawn, selectable, in the Inspector |
| M9 | [Pathfinding and movement](https://github.com/landrus/survive-sim/issues/29) | Pawns wander along visible paths |
| M10 | [Needs, Items, eat and sleep Jobs](https://github.com/landrus/survive-sim/issues/30) | Colonists eat and sleep on their own |
| M11 | [Designations and Tools](https://github.com/landrus/survive-sim/issues/31) | drag a wall outline, cancel it |
| M12 | [Construction](https://github.com/landrus/survive-sim/issues/32) | Colonists haul materials and build Walls |
| M13 | [Hardening: replay, invariants, soak](https://github.com/landrus/survive-sim/issues/33) | replay and soak tests pass; slice complete |

## Principles behind the order

- **Interleaved.** Rust basics come first in pure sim code (M1–M2), the first pixels at M3, then sim and rendering alternate: never more than two milestones without something new on screen.
- **Rewrite to learn.** Terrain starts as a hard-coded `enum` (M1) and is replaced by Defs (M2), so the refactor shows what data-driven content buys.
- **Each Def kind arrives with the code that reads it:** `TerrainDef` M2, `ScenarioDef` M5, `NeedDef`/`ItemDef` M10, `WallDef` M12.
- **Test and debug tools ship with the system they reveal:** `TestMap` M1, lockstep determinism M6, `run_until` M10, Replay and the soak test M13 (once Player actions and Jobs exist to exercise).
- **The input Controller exists from M4** and gains one `Effect` variant per milestone that needs it (Camera M4, Clock and Debug M6, Select M8, Tools M11).
- **UI text early (M7)**, so the clock and the Inspector help while building Pawns, Needs and Jobs.
