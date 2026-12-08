# How do winit and wgpu work today for 2D tile rendering?

Type: research
Status: resolved
Blocked by: 
Map: [Colony engine: first playable slice](../map.md)

## Question

What are the current stable versions of `winit` and `wgpu`, and what does a minimal app skeleton look like (event loop, surface, render pass)? What are the established approaches for drawing a large 2D tile map plus many sprites efficiently (instancing, texture atlases, one draw call per layer), and what are the common traps for a beginner, such as async adapter setup, surface resize/loss, and the winit ApplicationHandler model? Capture explanations a Java developer new to GPUs can follow.

## Answer

Use `wgpu = "31"` (31.0.1) with `winit = "0.30"` (0.30.13). winit 0.31 is still beta. The official wgpu 31 example and learn-wgpu both use 0.30.
Skeleton: an `App` implementing `ApplicationHandler` holds `Option<State>`. The window and GPU objects are created in `resumed()` via `pollster::block_on`. Each frame on `RedrawRequested`: `get_current_texture` (handle every `CurrentSurfaceTexture` variant), render pass, `queue.submit`, `queue.present`.
Tiles and sprites: one quad drawn with instancing (one instance per tile or sprite), all images in one texture atlas or 2D texture array, camera as a uniform matrix, about one draw call per layer. Terrain buffers are rebuilt only when tiles change; sprite buffers are rewritten every frame.
Key traps: old tutorials (wgpu breaks its API every few months), configuring a 0×0 surface panics (minimised window), sRGB views, atlas edge bleeding, slow debug builds.
Details: [research/wgpu-winit-2d-rendering.md](../research/wgpu-winit-2d-rendering.md)
