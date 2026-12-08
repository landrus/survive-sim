# Seeded Map generation from a Scenario Def, with one seed split into sub-streams

**Map generation** lives in `sim` and runs before a `Sim` exists: `generate(&defs, &scenario, seed) -> Map`, then `Sim::new(defs, map, seed)`, then start placement. The terrain comes from **fractal value noise** (fBm: value noise on a lattice, smoothstep interpolation, 2–4 octaves summed at halving scale and weight), hand-written with no crate. The height is cut into terrain bands, from low to high: `DeepWater` (`passable: false`), `ShallowWater` (high `move_cost`), `Sand`, `Soil`. Generation places no Walls: every Wall is player-built. After the noise, a circle of radius `start_radius` around the Map centre is forced to the start terrain (`Soil`), so every seed yields a usable start.

**The Scenario is a fifth Def kind**, `ScenarioDef` in `defs/scenarios.ron`, loaded through the usual pipeline (ADR 0004): Map size, noise settings (octaves, base scale, bands as `(threshold, Terrain Def name)`), `start_radius`, Colonist names (`colonists: ["Ada", "Bo", "Cy"]`), and starting Items (`[(Wood, 300), (SimpleMeal, 40)]`). The slice has one Scenario, found via `CoreDefs`.

**One seed, named sub-streams.** A game has one `u64` seed. Each consumer gets its own RNG, derived by a fixed mixing function (SplitMix64 over `seed ^ SALT`): one for Map generation, one for the running `Sim`. Changing the generator therefore never shifts the simulation's random choices. The app takes `--seed N`, or else derives one from the clock; the seed is always logged and written, with the Scenario name, at the head of the input log.

**One way Things come into existence before play.** `Sim` offers a setup API, `spawn_pawn(tile, name)` and `spawn_item(tile, def, count)`, usable only before the first Tick and not recorded in the input log (seed + Scenario recreate it). **Start placement** walks outward from the centre in a fixed spiral over walkable, empty Tiles: Colonists first, then each starting Item in Scenario order, split into stacks of at most `stack_limit` (one stack per Tile, ADR 0002). It uses no randomness. Running out of room inside the start circle is a Scenario validation error.

**Tests build Maps from ASCII.** `TestMap::from_ascii(&defs, "...")` reads a grid through a legend (terrain characters, `#` Wall, `P` Colonist, Item letters), and builder methods set details (Item counts, Need values, names). It calls the same setup API.

## Considered options

- **Hand-authored Map files for the game**: every run looks the same and teaches nothing about generation. Kept only as `TestMap` ASCII for tests.
- **Starting setup as code constants**: simpler, but contradicts "content is data-driven".
- **Map generation drawing from `Sim`'s single RNG stream** (ADR 0003 as first written): strictly one stream, but any generator change reshuffles every later random choice and breaks replays.
- **Retrying the next seed until a start check passes, or rejecting bad seeds**: retry is slower and less obvious; rejecting makes some seeds unusable. Flattening the start circle always works in one pass.
- **Natural rock Walls on the highest band**: good obstacles, but with no mining they are dead weight and blur "Walls are player-built Map structures" (ADR 0002).
- **Single-octave value noise / Perlin or simplex**: single octave looks blobby; Perlin/simplex look better but teach the same idea with more maths.
- **The generator building the whole `Sim`**: a second path for creating Things that `TestMap` would have to mirror.

## Consequences

- Amends ADR 0003 (the RNG rule becomes "one seed, named sub-streams"), ADR 0004 (adds `ScenarioDef`) and ADR 0009 (Colonist names come from the Scenario, not a hard-coded list).
- A test over ~100 seeds checks that the start circle can reach a minimum share of the Map, using the reachability index (ADR 0005).
- A replay needs seed + Scenario + input log; all three are in the log's header and body.
- New sub-streams (e.g. later for weather or events) are added by salt, without disturbing existing ones.
