# What pathfinding do grid colony sims need?

Type: research
Status: resolved
Blocked by: 
Map: [Colony engine: first playable slice](../map.md)

## Question

What are the options for pathfinding on a tile grid with walls built and removed at runtime: plain A*, Jump Point Search, hierarchical/region-based approaches, reachability checks, path caching and invalidation? What does RimWorld do (regions, rooms, reachability cache)? What's enough for a slice with 3 Pawns on a ~100x100 Map, and what would scale to hundreds of Pawns later?

## Answer

- **Slice:** plain A\* on the Tile grid (8-way, octile heuristic, terrain move costs from Defs, deterministic tie-break). A 100x100 Map is trivial for 3 Pawns.
- **Also needed now:** a reachability index (flood-fill connected components, rebuilt on each wall change) so unreachable Jobs are rejected without a failing A\*. This is RimWorld's original 2013 fix. Use multi-target Dijkstra with early exit for "nearest X" searches. Re-path when the Map changes on a Pawn's remaining path.
- **Scaling:** RimWorld-style ~12x12 regions, updated locally on Tile changes, serve reachability, nearest-thing search and a hierarchical (HPA\*/Factorio-style) heuristic. Add a per-Tick path budget and flow fields for crowds.
- **Skip JPS:** it needs uniform-cost grids. Keep Map mutations behind one "Tile changed" choke point.

Details: [research/grid-pathfinding.md](../research/grid-pathfinding.md)
