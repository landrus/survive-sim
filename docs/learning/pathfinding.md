# Pathfinding: how a Pawn gets from here to there

Decision record: [ADR 0005](../adr/0005-pathfinding-travel-time-costs.md). Background: [grid pathfinding research](../research/grid-pathfinding.md).

## The grid is a graph

Every Tile is a node. Every legal step to one of its 8 neighbours is an edge. A step is legal if `can_step(from, to)` says yes: the target can be walked on, and a diagonal also needs both of the Tiles it squeezes between to be open (no corner-cutting). The edge's weight is the **Ticks it takes to make that step**, so the "shortest" path is the *fastest* one.

You don't build this graph as objects. In Java you might reach for `Node` objects holding `List<Edge>`. Here the graph is implicit: a Tile's index into the Map's flat `Vec<Tile>` is its node id, and the neighbours are computed on the fly from `(x ± 1, y ± 1)`.

## One family, three algorithms

Build them in this order. Each one adds a single idea to the previous one ([Red Blob Games](https://www.redblobgames.com/pathfinding/a-star/introduction.html) is the companion).

1. **BFS (breadth-first search)**: explore outward ring by ring with a plain queue (`VecDeque`). Finds the path with the fewest *steps*, and ignores cost.
2. **Dijkstra**: swap the queue for a priority queue (`BinaryHeap`) ordered by *cost so far* (`g`). It now finds the *cheapest* path, so it walks around mud.
3. **A\***: order the priority queue by `f = g + h` instead, where `h` is an estimate of the remaining cost (the *heuristic*). The search leans toward the goal instead of spreading evenly.

The heuristic must never *overestimate*, or A\* can return a non-optimal path. On an 8-way grid the right estimate is the **octile distance**: walk diagonally as far as you can, then straight (`max(dx,dy) - min(dx,dy) + √2·min(dx,dy)`), multiplied by the cheapest possible step cost.

**Check for the goal when you pop a Tile, not when you push it.** With uneven costs, the first time you *see* the goal may not be via the cheapest route.

## Two helpers that make it practical

- **Reachability index.** A\* is slowest when there is *no* path: it searches everything before giving up. So we label every Tile you can walk on with a component number using a flood fill (the BFS from step 1, run from each unlabelled Tile). If start and goal have different numbers, there's no path, and we don't search. The whole Map is relabelled whenever any Tile's passability changes.
- **`find_nearest`.** "Find the nearest food" doesn't run A\* to every Meal. It runs Dijkstra *outward from the Pawn* and stops at the first Tile that matches, which returns the target and its path in one search.

## Rust lessons along the way

- **`BinaryHeap` is a max-heap, and `f32` isn't `Ord`.** You want the *smallest* `f` first, and floats can be `NaN`, so Rust refuses to sort them by default. Write a small struct with your own `Ord` impl using `f32::total_cmp` and reversed ordering, then break ties by `h`, then by Tile index, so results are deterministic. (Java's `PriorityQueue` with a `Comparator` would hide both issues. Rust makes you state them.)
- **Reusing buffers through `&mut`.** The `g` and `came_from` arrays and the heap live in a `PathScratch` owned by `Sim`. Each search clears and reuses them instead of allocating. The borrow checker makes sure two searches never share them at once.
- **Closures as parameters.** `find_nearest` takes `is_target: impl Fn(TilePos) -> bool`. That's like passing a Java `Predicate<TilePos>`, but it's resolved at compile time with no boxing.

## How a Pawn walks a path

A path is a `Vec<TilePos>`. The Pawn starts a `Step` toward the next Tile, checking `can_step` first, then counts that step's Ticks down. It is logically on its old Tile until the step finishes. The renderer draws it partway between the two Tiles using the progress fraction. If the next step is suddenly blocked (a Wall just finished there), the Pawn searches again from where it stands. If that also fails, the Job fails, and the Pawn picks something else to do.

Pawns walk through each other. Only the Map matters to pathing.
