# Pathfinding: travel-time costs, pass-through Pawns, eager reachability, check-on-step invalidation

Pawns move 8 ways on the Tile grid, without cutting corners: a diagonal step is allowed only if both orthogonal neighbours can be stepped on, and every movement check goes through `can_step(from, to)` (ADR 0002). Path cost **is travel time**: a step costs the Ticks needed to enter the destination Tile, which is a base walk speed (a code constant in tiles/second, converted to Ticks at resolve time) × the destination's `TerrainDef.move_cost` multiplier, × √2 on a diagonal. Costs are `f32`, which ADR 0003 allows. Terrain a Pawn can't walk on has `passable: false`, never an "infinite" cost. Pawns ignore each other: pathing sees only the Map.

`sim::path` provides `find_path(map, from, PathGoal)` (A\*, octile heuristic scaled by the cheapest `move_cost`) and `find_nearest(map, from, is_target)` (multi-target Dijkstra that returns the winning target and its path from one search). `PathGoal` is `OnTile(t)` or `Touch(t)` (t or any of its 8 neighbours a Pawn can step onto); a search checks the goal when it *pops* a Tile. Ties break on `(f, h, tile index)` and neighbours are expanded in a fixed order, so the same seed gives the same paths. Search buffers (`PathScratch`) are owned by `Sim` and reused between calls.

A **reachability index** (every Tile a Pawn can step onto gets a connected-component number from a whole-Map flood fill using the same movement rule) is rebuilt eagerly inside the Map's "Tile changed" method whenever a Tile's passability changes, whatever the cause. `find_path` returns early when start and goal are in different components, and the Job chooser skips unreachable targets before reserving them.

A Pawn holds `pos` plus an optional `Step { to, ticks_left, ticks_total }`. Logically it stays on `pos` until the step completes, and the renderer draws the progress it reads from the sim, which is not interpolation. Paths are invalidated by checking `can_step` when each step **starts**: if the check fails, the Pawn re-paths once from where it stands, and if that fails the Job fails cleanly. A Wall finishes only when no Pawn is on its Tile or stepping into it, so nobody is ever left standing inside one.

## Considered options

- **Move cost as an abstract weight, with Pawn speed kept separately**: two numbers to keep consistent. Travel time lets A\* minimise exactly what a Pawn experiences.
- **4-way movement**: simpler, but paths look robotic. Corner-cutting past Walls looks wrong and lets Pawns slip through diagonal gaps.
- **Pawn collision / local avoidance**: deadlocks and dynamic obstacles that 3 Colonists don't need.
- **Re-path when a Map change touches a Pawn's remaining path**: catches paths that became *slower* without becoming blocked, but in the slice the only change is a Wall finishing, which is a block. Deferred (see Consequences).
- **Lazy reachability rebuild (a dirty flag)**: queries would need `&mut`. An eager rebuild over 16k Tiles takes microseconds and happens rarely.
- **Pushing a Pawn off a finishing Wall**: a bigger rule for no gain, since builders already stand next to the Tile.
- **Deferred**: RimWorld-style regions / HPA\*, a per-Tick path budget, path caching, flow fields, doors, path smoothing. Jump Point Search is skipped because it needs uniform costs. See [grid pathfinding research](../research/grid-pathfinding.md).

## Consequences

- One cost number drives both pathing and movement speed. Retuning walk speed changes both together.
- Changes that make a path slower without blocking it (digging, a river becoming shallow water) leave Pawns on a correct but slower route. The upgrade happens in "Tile changed": a Map version or a per-Tick list of changed Tiles that Pawns check against their remaining path, and later region-interest subscriptions. Movement code doesn't change.
- Costs are read from the Tile's current terrain at query time, so terrain changing mid-game needs no cache invalidation.
- Pass-through Pawns mean two Pawns can be drawn on one Tile.
- `f32` isn't `Ord`, so the open list needs a small wrapper using `total_cmp`.
