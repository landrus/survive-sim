# UI: a separate screen-space pipeline, rebuilt every frame from a `UiFrame`

UI has **its own pipeline and shader**. It is drawn in the same render pass after the world pipeline (ADR 0007), which stays unchanged. Each instance is `#[repr(C)] UiInstance { pos: [f32; 2], size: [f32; 2], layer: u32, tint: [f32; 4] }` in **physical pixels, y down**. The only uniform is the viewport size, and the shader maps pixels to clip space. The UI has **its own texture array**: native-size glyphs (e.g. 8×16) cut at startup from one CC0 monospace bitmap-font PNG (ASCII only), plus one white layer that panels and bars tint. A character is just a `layer`.

**Immediate mode.** `render::ui::build(&Sim, &UiFrame, &Camera) -> UiOutput { instances, panel_rects }` is a pure function that runs every frame. Layout is fixed rectangles anchored to screen corners, with no layout engine. It is unit-tested like `extract`.

**`UiFrame` keeps the crate arrows one-way.** The tool, the selection and the clock live in `app` (ADR 0003, ADR 0008), but `render` can't depend on `app` (ADR 0001). `render::ui` therefore defines a plain `UiFrame { tool_label, selected: Option<ThingId>, paused, speed, ui_scale }`. `app` fills it each frame, and `build` hands back `panel_rects`, which `app` passes to the Controller. **A press that starts inside a panel is ignored.** A drag that started on the Map may continue under one.

**What the slice shows:** a clock readout (`Day 2, 14:30 · ▶ 3×` / `PAUSED`), the current tool label, and an **Inspector** panel for the selection. For a Pawn it shows the name, one bar per Need and the current Job. For an Item it shows kind and count. For a Construction site it shows materials delivered/needed and work done. Item stack counts above 1 are also shown. The slice has no buttons, since tools stay on hotkeys (ADR 0008). Colonist names come from the Scenario (amended by ADR 0010; first written as a hard-coded list).

**Stack counts are UI text placed in the world.** `build` places them in the Tile's bottom-right corner with a pure `Camera::world_to_screen`. Their size follows the zoom in whole-number steps, and they are hidden below about 24 px per Tile. They are drawn after all world layers, so they never hide under a Pawn.

**Scale.** UI sizes are given in "UI pixels" and multiplied by a whole-number `ui_scale` (winit's `scale_factor` rounded, at least 1), so pixel fonts stay crisp.

**Wording comes from `sim`.** `impl Display` for `Job`, `Need` and similar types. It is plain text, so `sim` stays headless, and a new Job variant can't be forgotten in the inspector.

## Considered options

- **Same pipeline with a wider instance** (`size` added, second camera uniform): less code, but it mixes world and screen concerns in one shader and one vertex format. Separation was preferred, and a second pipeline is mostly a description.
- **Glyphs padded into the world's 32×32 array**: one fewer texture, but couples UI sizes to world sprite sizes.
- **An immediate-mode UI crate (egui etc.)**: engine-level dependency, ruled out by ADR 0001, and it hides what this project is meant to teach.
- **TTF rasterising (`fontdue`, `ab_glyph`)**: smooth fonts at any size, but an allowlist change and variable-width layout. A bitmap font teaches the same "text is textured quads" idea with no new crate.
- **Retained mode** (a widget tree kept in sync, like Swing): pays off with many interactive widgets, not with a handful of labels.
- **UI drawing code in `app`**: would let it read `Tool` directly, but scatters rendering across two crates.
- **Job wording built in `render` with a `match`**: keeps all text out of `sim`, but splits a variant from its description.
- **Clickable tool buttons**: need hit-testing and hover/pressed states. ADR 0008 already lets them set `Tool` later.

## Consequences

- Two pipelines, two texture arrays, two instance types. Their shaders are small and nearly identical.
- The UI is rebuilt every frame. That is cheap at slice size, and `build` stays the one place to optimise.
- The text system (glyph quads, panels, `world_to_screen`) is the base for later debug overlays and tool buttons.
- Wording is English and lives in `sim`. Localisation would move it out, which nobody plans.
