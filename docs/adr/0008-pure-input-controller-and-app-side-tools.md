# Input: a pure Controller returning Effects, Tools and selection in `app`, Player actions carrying Tile lists

Input handling lives in the `app` crate, in two stages. The winit handler only turns each `WindowEvent` into a small `InputEvent` (key down/up by physical `KeyCode`, mouse button down/up, cursor moved, wheel). A pure `input::Controller` then handles it: `controller.handle(event, &camera, &sim) -> Vec<Effect>`, where

```rust
enum Effect { Camera(CameraChange), Clock(ClockChange), Select(Option<ThingId>), Debug(DebugChange), Action(PlayerAction) }
```

The Controller owns the current `Tool`, the selection and the hover Tile. It reads `&Sim` only through queries and never changes it. Effects collect as events arrive. Once per frame the app applies them in a fixed order: camera and tool/selection effects → `sim.apply(..)` for each `Action` → the clock's Ticks → `extract` → draw. Player actions therefore land between Ticks (ADR 0003), even while paused.

**Five destinations, one logged.** Camera (ADR 0007), Clock (ADR 0003), Tools/selection and debug toggles (ADR 0011) are view state. They live only in `app`, and none of them is in `Sim` or the input log. Only `PlayerAction`s reach the simulation and are logged. (Amended by ADR 0011; first written with four destinations, without `Debug`.)

**Tools.** `enum Tool { Select, DesignateWall { def, drag: Option<TilePos> }, Cancel { drag: Option<TilePos> } }`. Select is the default. A tool stays active after a drag, and right-click or Esc returns to Select. A drag starts on left button down at `Camera::screen_to_world(cursor).floor()`. The current Tile is the other corner. The rectangle includes both corners and is clamped to the Map, and a click without moving gives 1×1. **The tool decides the shape**: Wall uses the rectangle's outline (one drag builds a room), Cancel uses the filled rectangle.

**Player actions carry Tile lists, not shapes:** `DesignateWalls { def, tiles: Vec<TilePos> }`, `CancelDesignations { tiles: Vec<TilePos> }`. Cancel removes Designations (no side effects) and Construction sites (with refund) on those Tiles (ADR 0006). The sim validates per Tile and skips invalid ones.

**Preview matches the result.** While dragging, each Tile in the shape gets an overlay quad, tinted green if it will be accepted and red if skipped. The tint comes from the same read-only query `apply` uses to validate (e.g. `sim.can_designate_wall(tile, def)`). Without a drag, the hovered Tile gets a faint outline.

**Selection** is `Option<ThingId>`, set by a left click with the Select tool: Pawn > Item > Construction site on the clicked Tile, and empty ground clears it. It is for looking only: the selected Thing gets a highlight on the overlay. If the generational id stops resolving, the selection clears itself.

**Bindings** are hard-coded in one `match`, by physical key: WASD/arrows pan, Space pauses, 1/2/3 set the speed to 1×/3×/6×, B = Wall tool, X = Cancel tool, Esc = Select. Mouse: left = use tool, right = back to Select, middle drag = pan, wheel = zoom towards the cursor.

## Considered options

- **Match on winit events directly in `ApplicationHandler`**: what most tutorials do, but it can only be tested with a window, and tool logic gets tangled with windowing.
- **Raw clicks as Player actions** ("clicked Tile (4,7) with tool X"): would put UI details into the sim and the replay log, and changing a tool would change what old logs mean.
- **Shape in the Player action** (`rect + shape`): smaller logs, but every new drag shape would be a sim change. Tile lists keep shapes in `app` and validation per Tile.
- **Remappable bindings from a settings file**: not needed to learn input; the single `match` is the one place to change later.
- **Selecting several Pawns and giving them orders (drafting)**: outside the slice.

## Consequences

- `cargo test` in `app` can check things like "drag (2,2)→(5,2) with the Wall tool gives this `DesignateWalls`" without a GPU, using a `Camera` value and a test `Sim`.
- UI buttons (none in the slice, ADR 0009) would only set the same `Tool`. They don't need a second input path.
- The Controller also receives the UI's panel rectangles each frame and ignores a press that starts inside one (ADR 0009).
- Tile lists make the input log grow with the dragged area. That is fine at slice scale, and it can be compressed later without touching the sim.
