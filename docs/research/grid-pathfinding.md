# Grid pathfinding for a colony sim

Research for [What pathfinding do grid colony sims need?](https://github.com/landrus/survive-sim/issues/4).
Constraint: no pathfinding crate; we write it ourselves. Terms follow `GLOSSARY.md` (Map, Tile, Pawn, Job, Tick).

## TL;DR

- **Slice (3 Pawns, ~100x100 Map):** plain **A\*** on the Tile grid (8-way, octile heuristic, per-Tile move cost from the terrain Def) plus a **reachability check** using a connected-component ("zone") index rebuilt by flood fill when a wall is built or removed. Recompute a Pawn's path when the Map changes along it. That is enough by a wide margin: a 100x100 Map has 10,000 Tiles, and one A\* over it is well under a millisecond.
- **"Find the nearest X" Jobs** (nearest food, nearest item to haul) should use **Dijkstra/BFS with early exit**, not A\* to each candidate.
- **Later, hundreds of Pawns / big Maps:** add a **region layer** (RimWorld-style ~12x12 Tile regions with links between them, updated locally when a Tile changes) and use it for reachability, nearest-thing searches and as a hierarchical heuristic (HPA\*/Factorio-style). **Jump Point Search** is attractive on paper but assumes uniform move cost, which a colony sim with terrain costs breaks.

## Options

### Plain A\* (and its family)

Red Blob Games presents BFS, Dijkstra and A\* as one family: BFS "explores equally in all directions", Dijkstra "takes into account movement costs", A\* "explores more towards a single destination"; adding early exit, weighted edges and a heuristic to BFS gives you A\* ([RBG intro](https://www.redblobgames.com/pathfinding/a-star/introduction.html), [RBG tower defense](https://www.redblobgames.com/pathfinding/tower-defense/)).
- Check for the goal when **removing** a node from the frontier, not when adding it; the add-time shortcut only works without movement costs ([RBG intro, "Early exit"](https://www.redblobgames.com/pathfinding/a-star/introduction.html#early-exit)).
- Red Blob's [implementation page](https://www.redblobgames.com/pathfinding/a-star/implementation.html) gives Python/C++ code that translates directly to Rust (`BinaryHeap` with `Reverse`, flat `Vec` arrays indexed by Tile index instead of hash maps).
- Grids allow "fine variation in movement costs" (terrain, penalties) and use little memory for edges, but have many nodes, so pathfinding can be slow on large maps ([Amit Patel, Map representations](https://theory.stanford.edu/~amitp/GameProgramming/MapRepresentations.html)).

Fit: the right first implementation. It is the thing every other option speeds up, and it is what RimWorld uses at its core (Tynan: "the A\* pathfinding algorithm that Rimworld (and nearly every other remotely similar game) uses" ([Ludeon blog, 2013](https://ludeon.com/blog/2013/07/reachability-at-last/))).

### Reachability check (connected components)

A\*'s worst case is a destination with no path: it searches everything it can reach before giving up. Tynan describes the RimWorld symptom: a colonist trying to path into a closed closet "fail[s], and fail[s], and fail[s], and the game grinds to a halt" ([Ludeon blog, "Reachability at last"](https://ludeon.com/blog/2013/07/reachability-at-last/)).

His fix: "Every walkable square in the map is marked with a zone index number. We use an optimized flood-fill algorithm ... As long as we keep our region indices updated, all a colonist has to do is check that the region index where they're standing matches the one where they want to go. If they don't, don't try to path." (same source).

Fit: essential, even for the slice. It is cheap (one flood fill of 10,000 Tiles on each wall change) and it is also what lets the Job system reject unreachable work before assigning it. Doors (later) complicate this; a door is passable for some Pawns and not others.

### Region layer (what modern RimWorld does)

RimWorld later evolved the whole-map zone index into **regions**. RimWorld's source is not public; what follows is from a community reverse-engineering of the decompiled code (`Verse/Region.cs`, `Verse/RegionAndRoomUpdater.cs`), not first-party docs ([RW Internals: Region System](https://devizomb.github.io/Rimworld-Internals/themen-en/ri-11-region-system.html)):
- Region = up to 12x12 cells, the building block. District = connected regions of the same type. Room = districts joined through portal regions (doors).
- When a wall or door is built or removed: cell dirty -> regenerate new regions -> flood and set region index -> attach to districts -> combine districts into rooms.

Why regions over one global zone index: a wall change only rebuilds the regions it touches, not the whole Map. Regions also give a small graph (regions plus the links between them) that is cheap to search. RimWorld uses it for reachability, for "closest thing" searches (walk outward region by region), and for rooms (temperature, beauty). Rooms are out of scope for the slice, but the same data serves them later. The claim that region-graph search is used for nearest-thing queries comes from general knowledge of the decompiled `RegionTraverser`; it is not confirmed by a source fetched here.

Fit: not needed for the slice. Worth designing toward: keep "is Tile passable?" and "Map changed at Tile T" as narrow functions, so a region layer can subscribe to changes later.

### Hierarchical pathfinding (HPA\*, Factorio)

- **HPA\*** (Botea, Müller, Schaeffer, *Journal of Game Development* 1(1), 2004): split the grid into clusters, put abstract nodes at cluster entrances, precompute intra-cluster distances, search the small abstract graph, then refine. The paper reports up to 10x faster than optimized A\* with paths within 1% of optimal ([paper record](https://papersdb.cs.ualberta.ca/~papersdb/view_publication.php?pub_id=585); [author PDF](https://webdocs.cs.ualberta.ca/~mmueller/ps/hpastar.pdf)). These figures come from the abstract; the PDF text could not be extracted.
- **Factorio** (FFF #317) faced the same "map changes constantly" problem: "We don't want to recalculate the simplification each time an entity is added or removed." They split each 32x32 chunk into *components* (areas where any tile reaches any other), use those as abstract nodes, and use the abstract search as the heuristic for the real A\* ([Factorio Friday Facts #317](https://factorio.com/blog/post/fff-317)). This is very close to RimWorld regions: local, incrementally updatable clusters.

Fit: the scaling path. RimWorld-style regions and Factorio-style chunk components are the same idea, so building regions first gives you both reachability and a hierarchical heuristic.

### Jump Point Search (JPS)

Harabor & Grastien (AAAI 2011). An "online symmetry breaking algorithm which speeds up pathfinding on uniform-cost grid maps by 'jumping over' many locations". It "can consistently speed up A\* search by over an order of magnitude", "requires no preprocessing and has no memory overheads" ([Harabor's blog](https://harablog.wordpress.com/2011/09/07/jump-point-search/); [paper PDF](https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-aaai11.pdf)).

Catch: **uniform-cost** grids only. A colony sim where terrain Defs carry move costs (mud, floors, furniture) breaks the symmetry JPS relies on. You can still use it for a passable/impassable-only layer, but it is a poor match for the slice's "few terrain types" if those have different costs. Skip it.

### Many Pawns, one goal: flow fields / Dijkstra maps

When "many enemies ... are all headed to the same place", run BFS/Dijkstra once **from the goal** and have every unit follow the resulting distance/flow field ([RBG, Flow field pathfinding](https://www.redblobgames.com/pathfinding/tower-defense/)). Running BFS from **multiple start points** at once gives distance to the nearest of them, plus which one is nearest ([RBG, multiple start points](https://www.redblobgames.com/pathfinding/distance-to-any/)), and early exit can stop at the first match ([RBG, early exits](https://www.redblobgames.com/pathfinding/early-exit/)).

Fit: colonists rarely share a destination, so full flow fields are a raid/enemy feature. The **multi-source/early-exit Dijkstra** idea is directly useful now for "nearest food" and "nearest haulable item".

### Path caching and invalidation

Amit Patel lists recompute triggers: every N steps, when spare CPU exists, at waypoints, or "whenever the world near the unit has changed". Recomputing a path of length M every few steps costs roughly M² steps over time ([Amit Patel, Moving obstacles](https://theory.stanford.edu/~amitp/GameProgramming/MovingObstacles.html)). Better: "divide the map into regions, and every unit can express an interest in certain regions"; a region that changes notifies (or is polled by) interested units, and changes can be batched (same source). **Path splicing** repairs only the next M steps, but can produce bad detours (same source).

Fit for the slice: keep it simple and deterministic. Keep a Map "version" counter, or per-Tile change events. When a Pawn's next Tile becomes impassable, or the Map changed on its remaining path, re-run A\* from where it stands. With 3 Pawns, no cache is needed.

## Recommendation

**Slice:**
1. `Map::passable(tile)` and `Map::move_cost(tile)` (from terrain Defs), stored as flat arrays.
2. A\* with an 8-way octile heuristic and no corner-cutting past walls, using a `BinaryHeap` and flat arrays reused between calls. Tie-break deterministically (for example by Tile index) so the same seed gives the same paths.
3. A reachability component index, rebuilt by flood fill on every wall change (whole Map; fine at 100x100). Check it before A\* and before handing out a Job.
4. Dijkstra with early exit (multi-target) for "nearest X" Job searches.
5. Path invalidation: re-path when the next step is blocked, or when a change event hits the remaining path.

This is also a good learning sequence: BFS -> Dijkstra -> A\* follows Red Blob's own teaching order.

**Later (hundreds of Pawns, 250x250+ Maps):**
1. Replace the global flood fill with ~12x12 **regions** updated locally (RimWorld). Reachability becomes a region-graph lookup.
2. Use the region graph for nearest-thing searches and as an HPA\*/Factorio-style heuristic.
3. Spread path requests over Ticks (a budget per Tick) and cache paths by region-interest invalidation (Amit Patel).
4. Flow fields for crowds sharing a goal (raids).
5. Skip JPS unless move costs become uniform.

Nothing in the slice design blocks these, provided Map mutations go through one choke point that emits "Tile changed" events.

## Sources

- Red Blob Games: [Introduction to A\*](https://www.redblobgames.com/pathfinding/a-star/introduction.html), [Implementation](https://www.redblobgames.com/pathfinding/a-star/implementation.html), [Flow fields](https://www.redblobgames.com/pathfinding/tower-defense/), [Multiple start points](https://www.redblobgames.com/pathfinding/distance-to-any/), [Early exits](https://www.redblobgames.com/pathfinding/early-exit/)
- Amit Patel: [Map representations](https://theory.stanford.edu/~amitp/GameProgramming/MapRepresentations.html), [Moving obstacles](https://theory.stanford.edu/~amitp/GameProgramming/MovingObstacles.html)
- Tynan Sylvester (Ludeon): [Reachability at last (2013)](https://ludeon.com/blog/2013/07/reachability-at-last/)
- RimWorld internals (third-party, decompiled): [Region System](https://devizomb.github.io/Rimworld-Internals/themen-en/ri-11-region-system.html)
- Harabor & Grastien 2011: [JPS blog post](https://harablog.wordpress.com/2011/09/07/jump-point-search/), [paper](https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-aaai11.pdf)
- Botea, Müller, Schaeffer 2004: [HPA\* record](https://papersdb.cs.ualberta.ca/~papersdb/view_publication.php?pub_id=585)
- Factorio: [Friday Facts #317](https://factorio.com/blog/post/fff-317)

**Unverified:** current RimWorld pathfinder internals (exact heuristic, region-graph use in `PathFinder` and `RegionTraverser`). Ludeon publishes no source. Treat the region details above as reverse-engineered.
