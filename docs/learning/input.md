# Input: from mouse clicks to Player actions

Decision record: [ADR 0008](../adr/0008-pure-input-controller-and-app-side-tools.md). Related: [the game loop](game-loop.md) (when Player actions apply), [rendering](rendering.md) (the camera and overlays), [Pawn AI](pawn-ai.md) (what happens to a Designation).

## Not everything the player does is game state

A key press can mean very different things:

| The player… | Changes | Lives in | Logged for replay? |
|---|---|---|---|
| pans or zooms | the Camera | `app` | no |
| pauses, picks 3× | the Clock | `app` | no |
| picks the Wall tool, clicks a Pawn | Tool / selection | `app` | no |
| drags out a wall | the world | `Sim`, via `apply(PlayerAction)` | **yes** |

Only the last row touches the simulation. Panning while paused doesn't change the game, so it doesn't belong in a replay. Keeping the other three in `app` keeps the sim headless and the replay log small (ADR 0003).

## Two stages: translate, then decide

```
winit WindowEvent ──► InputEvent ──► Controller::handle(event, &camera, &sim) ──► Vec<Effect>
   (OS details)       (our small enum)     (pure: no window, no GPU)                  (what to do)
```

1. **Translate.** winit's events carry a lot of OS detail. The window code turns each one into our own small `InputEvent` enum: key down/up, button down/up, cursor moved, wheel.
2. **Decide.** The `Controller` looks at the event and its own state (current Tool, drag start, selection) and returns a list of **Effects**: `Camera(..)`, `Clock(..)`, `Select(..)`, `Action(PlayerAction)`. It changes nothing outside itself.
3. **Apply.** Once per frame the app carries out the Effects in a fixed order: camera and tool effects → `sim.apply` for each action → Ticks → extract → draw.

In Java terms, the Controller is a command-producing service with no side effects, and the window code is the thin adapter around it. This is the same trick as the renderer's pure `extract(&Sim)`: put the logic in a function you can call from `cargo test`, and keep the parts that need a window or GPU as thin as possible.

```rust
#[test]
fn wall_drag_makes_an_outline() {
    let mut c = Controller::new();
    // ...press B, press left at Tile (2,2), move to (4,4), release...
    // assert the last Effect is Action(DesignateWalls { tiles }) with the 8 outline Tiles
}
```

## Tools are a state machine, and Rust enums hold the state

```rust
enum Tool {
    Select,
    DesignateWall { def: WallDefId, drag: Option<TilePos> },
    Cancel        { drag: Option<TilePos> },
}
```

In Java you might write a `Tool` interface with `SelectTool`, `WallTool`, … and a mutable `dragStart` field somewhere. Here the drag start lives *inside* the variant that needs it, so "Select tool with a drag in progress" can't even be expressed. `match` on `(tool, event)` is the whole tool logic.

## From pixels to Tiles

`Camera::screen_to_world(cursor)` gives world coordinates (y up, 1 unit = 1 Tile). `floor()` gives the Tile. A drag remembers its first Tile. The current Tile is the opposite corner, and both corners are included. The **tool** decides the shape: Wall takes the outline (drag once, get a room), Cancel takes the filled rectangle.

The Player action carries the resulting **list of Tiles**, not "a rectangle in outline mode". The sim then never learns about shapes. A new shape (a line, a circle) is a change in `app` only, and the sim checks each Tile on its own.

## The preview tells the truth

While you drag, every Tile in the shape gets an overlay quad: green if the sim will accept it, red if it will skip it (a Wall, site or Designation is already there). The colour comes from the **same** query `apply` uses to validate. If the two used different rules, the preview would sometimes lie.

## Designation vs. Construction site

A Designation marks work that *hasn't started*. It isn't a Thing, just an entry in a `BTreeMap<TilePos, Designation>`, and cancelling it has no side effects. The first material delivered turns it into a Construction site, and from then on cancelling refunds the materials. See [Pawn AI](pawn-ai.md#the-build-pipeline-end-to-end).

## Selecting

With the Select tool, a click picks one Thing on the Tile (Pawn first, then Item, then Construction site). The selection is an `Option<ThingId>` in `app`. Because ids are generational (ADR 0002), a selected Pawn that no longer exists just fails to look up, and the selection clears itself: no dangling reference and no listener to unregister.

## Keys by position, not by letter

Bindings match **physical** keys (`KeyCode`), so WASD sits in the same place on QWERTZ, QWERTY and AZERTY keyboards. They are hard-coded in one `match`. Remapping them later means changing that one place.
