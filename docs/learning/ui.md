# UI: text and panels on top of the world

Decision record: [ADR 0009](../adr/0009-separate-immediate-mode-ui-pipeline.md). Related: [rendering](rendering.md) (the world pipeline this builds on), [input](input.md) (tools, selection, and why clicks on panels are ignored).

## World space vs. screen space

The world is drawn through the **Camera**: 1 unit = 1 Tile, and panning or zooming moves everything. UI must not move. A clock in the top-left corner stays there wherever you look. So UI uses a different coordinate system, **screen space**: physical pixels, (0,0) top-left, y down.

On the GPU, the only difference is the matrix in the uniform. The world uniform is `camera.view_proj()`, and the UI uniform is just the viewport size, which the shader uses to turn pixels into clip space (−1..1). In Java terms it's one `Graphics2D` with two different `AffineTransform`s. We still give the UI **its own pipeline** (its own shader, instance type and texture array) so world and UI can change without touching each other.

Both pipelines draw in the **same render pass**: bind world pipeline, draw world layers; bind UI pipeline, draw UI. Last drawn is on top, so UI covers the world.

## Text is just more textured quads

A **bitmap font** is one PNG with every character drawn in a grid. At startup we cut it into a texture array, one layer per character. Drawing `"Day 2"` means emitting five quads side by side, each with `layer` = that character's layer. Because the font is monospace, character *n* sits at `x + n * glyph_width`, so layout is simple arithmetic. Panels and bars use one plain white layer, tinted to any colour: a 40% hunger bar is a white quad 40% wide, tinted orange.

Pixel fonts only look right at whole-number scales (1×, 2×, 3×), so the UI scale is rounded from the OS's display scale.

## Immediate mode: rebuild every frame

Swing and JavaFX are **retained mode**. You build a tree of components once and keep it in sync (`label.setText(..)` when the value changes). Forgetting an update gives a stale UI.

We use **immediate mode**: every frame, one function looks at the current state and produces the whole UI from scratch:

```rust
let out = ui::build(&sim, &ui_frame, &camera);   // pure: no GPU, no window
```

Nothing can go stale, because nothing is kept. With a handful of labels, the cost is tiny. And since `build` is a pure function, a test can say "a selected Pawn with hunger at 0.4 gives a bar 40% full" without opening a window.

## Why `UiFrame` exists

The crates depend one way: `app → render → sim`. The UI needs facts from `app` (current tool, selection, paused/speed), but `render` can't import `app`, which would be a cycle, and Cargo refuses those. So `render` defines a small plain struct, `UiFrame`, with only the facts it needs. `app` fills it every frame and passes it down. It's the Java habit of handing a view a DTO instead of the controller, except here the compiler enforces it.

Information also goes back up: `build` returns the panel rectangles, and `app` gives them to the input Controller, so a click that starts on the inspector doesn't designate the Tiles behind it.

## Stack counts: world position, screen drawing

An Item stack's count belongs to a Tile, but it's text, so the UI pipeline draws it. `Camera::world_to_screen` (the reverse of `screen_to_world`) turns the Tile's corner into a pixel position. When zoomed out so far that the digits would be unreadable, they're skipped.

## Where the words come from

"Hauling wood to (12,4)" comes from `impl Display for Job` in `sim`. `Display` is Rust's `toString()`, but it's a trait you implement only when you want it, and it writes into a formatter instead of returning a new `String`. `format!("{job}")` and `job.to_string()` both use it. Because it's a `match` over the Job enum, adding a variant without wording won't compile.
