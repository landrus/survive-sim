# How is the game drawn on screen?

Type: grilling
Status: open
Blocked by: 01, 05, 06
Constraint (from 05): the renderer reads `&Sim` only in an extract step that produces plain instance data; drawing never touches `Sim`. See ADR 0001.
Map: [Colony engine: first playable slice](../map.md)

## Question

Using the wgpu/winit research, design the render side: tile map rendering, sprite batching, the camera (pan, zoom), placeholder art and atlases, and how the renderer reads simulation state without the simulation knowing the renderer exists.
