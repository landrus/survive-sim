# Map generation: from a seed to a Map

Decision record: [ADR 0010](../adr/0010-seeded-map-generation-and-scenario-def.md). Related: [defs](defs.md) (the Scenario is a Def), [game-loop](game-loop.md) (determinism and the input log), [pathfinding](pathfinding.md) (reachability, used to check generated Maps).

## The pipeline

```rust
let map = mapgen::generate(&defs, scenario, seed);   // terrain only
let mut sim = Sim::new(defs, map, seed);              // empty: no Things yet
mapgen::place_start(&mut sim, scenario);              // Colonists + starting Items
```

Everything is in `sim`, so it runs headless and in tests. Same seed + same Scenario = same Map, same start.

## Seeds and sub-streams

In Java, `new Random(42)` always produces the same sequence. Our hand-written RNG works the same way. The catch: if Map generation and the running simulation drew from *one* sequence, adding a single noise sample to the generator would shift every later draw, so a Pawn would wander to a different Tile in a replay recorded before the change.

So one game seed is **split**: each consumer gets its own RNG, seeded by mixing the game seed with a fixed constant ("salt") per consumer:

```rust
let mapgen_rng = Rng::new(splitmix64(seed ^ MAPGEN_SALT));
let sim_rng    = Rng::new(splitmix64(seed ^ SIM_SALT));
```

SplitMix64 is a tiny function that scrambles bits well, so two nearby inputs give unrelated outputs. The streams are independent, and both are still fully determined by the seed.

## Value noise: random, but smooth

Picking a random terrain per Tile gives static, like an untuned TV. We want lakes and coasts: values that are random *across* the Map but change smoothly *between* neighbours.

**Value noise** does that in two steps:

1. **A lattice of random values.** Imagine a coarse grid laid over the Map, say every 16 Tiles. Each lattice point gets a random number in 0..1. It must be *the same* number whenever we ask, so it comes from a hash of `(x, y, seed)`, not from calling the RNG in order. Think `Objects.hash(x, y, seed)`, scrambled well.
2. **Interpolate between them.** For a Tile between four lattice points, blend their values by distance. Linear blending shows visible creases at the lattice lines, so we bend the blend weight with **smoothstep**, `t * t * (3 - 2 * t)`, which eases in and out.

## fBm: several sizes at once

One layer of value noise gives smooth, blobby shapes, all the same size. Real coastlines have big bays *and* small inlets. **Fractal noise (fBm)** sums several layers ("octaves"), each with half the lattice spacing and half the weight of the one before:

```
height = 1.0 × noise(spacing 32) + 0.5 × noise(spacing 16) + 0.25 × noise(spacing 8)
```

then divides by the total weight (1.75) to stay in 0..1. Big shapes come from the first octave, detail from the later ones. It's a loop of about ten lines.

## From height to terrain

The Scenario lists bands, from low to high: below 0.30 `DeepWater`, below 0.38 `ShallowWater`, below 0.45 `Sand`, otherwise `Soil`. Each Tile looks up its band. Thresholds are data, so you can reshape the Map by editing `scenarios.ron` without recompiling.

## Making every seed playable

Some seeds put the centre in a lake. Instead of retrying seeds, generation **flattens** a circle around the centre to `Soil` after the noise. Then **start placement** walks outward from the centre in a spiral, putting Colonists down first and then Item stacks (split at `stack_limit`, one per Tile). The spiral is a fixed order with no randomness, so editing the starting Items never disturbs the RNG.

A test generates ~100 Maps from different seeds and checks, with the reachability index, that the start area connects to a decent share of the Map.

## Tests don't generate: they draw

A unit test wants a specific, tiny situation, not a random Map. `TestMap` reads ASCII art:

```rust
let sim = TestMap::from_ascii(&defs, "
  . . # . .
  . P . ~ .
  . . w . f
").item_count('w', 20).build();
```

`.` and `~` are terrain, `#` a Wall, `P` a Colonist, `w`/`f` Items. Both `TestMap` and start placement create Things through the same setup API (`spawn_pawn`, `spawn_item`), so tests exercise the real code path.
