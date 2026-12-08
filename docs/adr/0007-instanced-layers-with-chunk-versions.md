# Rendering: one instanced pipeline, per-chunk version polling, pure extract

The renderer draws everything with **one pipeline and one shader**: one shared quad, plus one instance buffer per layer. Each instance is `#[repr(C)] { pos, layer, tint }`. `pos` is in world units, `layer` is a texture-array layer and `tint` is an RGBA multiplier. Layers are drawn back to front with alpha blending and no depth buffer: terrain chunks → Wall chunks → Construction sites → Items → Pawns (a carried Item is drawn on top of its Pawn) → overlays (Designations, the drag box). A Construction site is its target `WallDef`'s picture with a translucent tint; a build Designation is the same picture with a faint blueprint-blue tint on the overlay layer (ADR 0006, ADR 0008). Overlays tint a built-in white layer.

**World space** is 1 unit = 1 Tile, y up. Tile `(x, y)` covers `(x, y)`–`(x+1, y+1)`. The only y-flip is in `Camera::screen_to_world`.

**Textures** are one 2D texture array of 32×32 layers, built at startup from the PNGs named by each Def's `texture` (ADR 0004), plus a constant Pawn picture in `render` (no `PawnKindDef` until Pawn kinds differ in behaviour). Sampling uses `Nearest`. A missing or wrongly sized file logs a warning and uses a generated magenta/black checkerboard layer. A `TextureTable` maps each `DefId` to its layer and is built once.

**The sim never knows the renderer, but keeps change counters the renderer polls.** The Map is divided into fixed 32×32-Tile chunks (the size is a `sim` constant). The Map's "Tile changed" choke point (ADR 0002) bumps the version of the chunk containing the Tile. The renderer keeps per-chunk terrain and Wall instance buffers, remembers the version it last built each one from, and rebuilds only chunks whose version moved. It issues draw calls only for chunks that overlap the camera's view rectangle. Things (Pawns, Items, Construction sites, Designations) are rebuilt every frame from the arenas and the Designation map, because their cost grows with activity, not with Map area.

**Extract is pure.** `render::extract` reads `&Sim` (plus the `TextureTable` and the per-chunk cache) and produces plain instance `Vec`s. It needs no GPU and is unit-tested with `cargo test`. `Renderer` (which owns the wgpu `Instance`/`Surface`/`Device`/`Queue`) only uploads that data and draws. It never sees `Sim`, and `render` does not depend on winit: it accepts anything wgpu can make a surface from. Adding winit to `render` is the allowed fallback (ADR 0001).

**The camera is view state, not game state.** `Camera { center, zoom /* px per Tile */, viewport }` is a plain struct in `render` with pure, tested `view_proj()` and `screen_to_world()`. `app` owns it and changes it from input. It is never in `Sim`, never a Player action and never logged. Pan with keys at a constant screen speed or with a middle-mouse drag. Zoom with the wheel towards the cursor, continuous, clamped to about 8–128 px per Tile. The centre is clamped to the Map. Frames are paced by vsync (`PresentMode::Fifo`), with a redraw requested every frame.

## Considered options

- **Rebuild every layer every frame**: simplest, and fine at 128×128, but cost grows with Map area even when nothing changes. Rejected so the design holds for bigger Maps.
- **One Map-wide version**: one finished Wall would rebuild the whole Map.
- **Dirty lists or change events pushed to the renderer**: draining a list needs `&mut Sim`, and events would make the sim know its consumer. Polling version counters keeps `&Sim` read-only and the dependency one-way. The same counters can serve path invalidation (ADR 0005).
- **Versioning Things too**: every Item, site and Designation change would have to bump a chunk version, a sim-wide discipline for little gain at slice scale.
- **Sprite batcher (immediate mode, like libGDX `SpriteBatch`)**: rebuilds all geometry every frame, so it can't cache chunks.
- **One pipeline per layer, depth buffer, tilemap shader**: more code or harder debugging for no slice need. A tilemap shader for terrain is a possible later exercise.
- **Texture atlas**: needed only for mixed sprite sizes, and brings edge bleeding. Arrays are enough while everything is 32×32.

## Consequences

- Every change to terrain or Walls must go through "Tile changed", or it won't be drawn. That choke point now serves movement, reachability and rendering.
- Chunk buffers are per-chunk GPU allocations. A 512×512 Map is 256 chunks × 2 layers.
- Continuous zoom with `Nearest` sampling shimmers slightly at non-integer zoom levels. Snapping is a local change in `Camera`.
- Text (Item stack counts, labels) and panels are drawn by a separate UI pipeline (ADR 0009). Selection highlights stay on the overlay layer.
