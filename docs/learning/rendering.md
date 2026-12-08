# Rendering: how the game gets onto the screen

Decision record: [ADR 0007](../adr/0007-instanced-layers-with-chunk-versions.md). Background: [wgpu/winit research](../research/wgpu-winit-2d-rendering.md). Step-by-step companion: [learn-wgpu](https://sotrh.github.io/learn-wgpu/).

## The GPU is a separate machine

Think of the GPU as a remote server with its own memory. You don't call it per pixel. You **upload data** into buffers and textures, then send it a small **command list** ("use this shader, these buffers, draw N things"). Each draw call has a fixed CPU cost, so the whole game aims to make few draw calls that each draw a lot.

## One square, many copies (instancing)

Every picture on screen is a textured square: 2 triangles, 6 corners. We upload that square once. For each layer, we upload an **instance buffer**, an array with one small record per picture:

```rust
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Instance { pos: [f32; 2], layer: u32, tint: [u8; 4] }
```

`draw(0..6, 0..n)` makes the GPU run the vertex shader for every (corner, instance) pair, in parallel. The shader places the corner at `instance.pos + corner`, then multiplies by the camera matrix. One call draws a whole layer.

Rust lesson: `#[repr(C)]` fixes the field order and padding in memory, which Java never lets you control. `bytemuck::cast_slice(&instances)` then reinterprets a `&[Instance]` as `&[u8]` for upload, with no copying and no `unsafe` in your code.

## Layers and draw order

There is no depth buffer. Later draws paint over earlier ones, like layers of paint. The order is fixed: terrain → Walls → Construction sites → Items → Pawns → overlays. Alpha blending lets a Construction site be a see-through, tinted Wall.

## Textures: a stack of 32×32 pictures

All pictures live in one **texture array**, a stack of same-sized images. An instance's `layer` says which one to use. Because the GPU only needs one texture bound, every layer can share one shader. `Nearest` sampling keeps pixel art crisp instead of blurry. Missing pictures become a loud magenta checkerboard, so you notice them without the game crashing.

## Only redraw what changed: chunks and versions

The Map is cut into 32×32-Tile **chunks**. Each chunk has a version number, which the Map bumps whenever one of its Tiles changes. The renderer keeps one terrain buffer and one Wall buffer per chunk, plus the version each was built from. Each frame it compares versions and rebuilds only the chunks that changed. It also skips drawing chunks the camera can't see.

Why polling, not events? In Java you might reach for an observer (`map.addListener(renderer)`). Then the sim holds a reference to its consumer, and in Rust that also means shared mutable state and borrow fights. Instead, the sim just keeps its own books (a counter), and the renderer asks "did this change since I last looked?" The dependency stays one-way: `render` → `sim`, never back.

Pawns, Items and the rest are rebuilt every frame. There are few of them, and Pawns move constantly anyway.

## Extract, then draw

Rendering is two steps:

1. **Extract** (`&Sim` → plain `Vec<Instance>`s). Pure CPU code, unit-testable: "a Pawn halfway through a step to the east produces an instance at x = 3.5". Like turning a domain model into a DTO.
2. **Draw** (instance data → GPU). Never sees `Sim`.

## The camera

`Camera { center, zoom, viewport }` lives in `render`, but `app` owns the value. It is view state: panning while paused doesn't touch the sim or the replay log. Two pure functions carry all the maths:

- `view_proj()`: world → screen, sent to the shader as a uniform (a small constant block every instance shares).
- `screen_to_world()`: the reverse, for the mouse. Flip y (screen y points down, world y points up), undo the zoom and centre, then `floor()` to get a Tile.

**Zoom towards the cursor** is the classic exercise: remember the world point under the mouse, change `zoom`, then shift `center` so that point is under the mouse again.
