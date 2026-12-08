# How do winit and wgpu work today for 2D tile rendering?

Research for [ticket 01](https://github.com/landrus/survive-sim/issues/2). Researched 2026-12-08.

Written for a Java developer new to Rust and to GPUs. Each claim cites its source. Where something is general GPU practice and not a claim made by a specific doc, it says so.

## TL;DR

- **Use `wgpu = "31"` (31.0.1) and `winit = "0.30"` (0.30.13).** winit 0.31 is still in beta and changes the API a lot. The official wgpu 31 example and the learn-wgpu tutorial both use winit 0.30.
- **Skeleton:** an `App` struct that implements winit's `ApplicationHandler` trait. It holds `Option<State>`. The window and all GPU objects are created in `resumed()`. Drawing happens on `WindowEvent::RedrawRequested`. Each frame: get the surface texture, record a render pass, `queue.submit`, then `queue.present`.
- **Tiles and sprites:** draw one quad (4 corners) many times with **instancing**. Every tile or sprite is one small record in an **instance buffer** (position plus which picture to use). All pictures live in one **texture atlas** or a **2D texture array**. The camera is a single uniform matrix. That gives about one draw call per layer (terrain, walls, items, pawns, overlays). The terrain buffer is rebuilt only when the map changes. The sprite buffer is rewritten every frame.
- **Main traps:** async adapter/device setup (use `pollster::block_on`). Window creation must wait for `resumed`. Calling `Surface::configure` with a width or height of 0 panics (this happens when the window is minimized on Windows). Handle every `CurrentSurfaceTexture` variant. Watch sRGB versus linear colour. Atlas edges bleed into each other. Debug builds are slow. The wgpu API changes in breaking ways about every 3–5 months, so tutorials from older versions will not compile.

## 1. Current versions (as of 2026-12-08)

Source: crates.io API (`/api/v1/crates/<name>/versions`).

| Crate | Latest stable | Notes |
|---|---|---|
| `wgpu` | **31.0.1** (2026-12-05) | MSRV (minimum supported Rust version) 1.87. 30.0.0 came out 2026-07-01 and 29.0.0 on 2026-03-18, so a major version arrives every few months. |
| `winit` | **0.30.13** (2026-03-02) | 0.31.0-beta.4 (2026-10-24) is a pre-release. Avoid it for now. |
| `pollster` | 1.0.3 | Tiny "run this async function to completion" helper. |
| `bytemuck` | 1.25.2 | Safely views a `#[repr(C)]` struct as `&[u8]` so you can upload it to the GPU. |
| `glam` | 0.34.3 | Vector and matrix maths. |
| `image` | 0.25.10 | PNG decoding for textures. |
| `env_logger` / `log` | 0.11.12 / 0.4.35 | wgpu reports problems through `log`. |

Do they fit together? wgpu 31.0.1 depends on `raw-window-handle ^0.6.2`. winit 0.30.13 provides raw-window-handle 0.6, so a winit `Window` can be passed straight to wgpu (crates.io dependency lists). The official wgpu 31 example's `Cargo.toml` uses `wgpu = "31.0.0"`, `winit = "0.30.8"`, `pollster = "1.0"`, `env_logger = "0.11"` ([examples/standalone/02_hello_window/Cargo.toml @ v31.0.1](https://github.com/gfx-rs/wgpu/blob/v31.0.1/examples/standalone/02_hello_window/Cargo.toml)). learn-wgpu (updated 2026-12-05) uses `wgpu = "31.0"` and `winit = "0.30"` ([learn-wgpu Cargo.toml](https://github.com/sotrh/learn-wgpu/blob/master/Cargo.toml)).

Suggested `[dependencies]` (the final list is decided in ticket 05):

```toml
wgpu = "31"
winit = "0.30"
pollster = "1"
bytemuck = { version = "1", features = ["derive"] }
log = "0.4"
env_logger = "0.11"
```

### What changes in winit 0.31, so you recognise it later

From the [winit 0.31 changelog](https://github.com/rust-windowing/winit/blob/master/winit/src/changelog/v0.31.md):

- `Window` and `ActiveEventLoop` become traits. `create_window` returns `Box<dyn Window>`.
- Surfaces are created in a new `ApplicationHandler::can_create_surfaces()` method. `resumed()` is no longer the place for that.
- `user_event` becomes `user_wake_up`.
- `run_app` takes the handler by value.

Moving from 0.30 later is mechanical. It touches only the ~50 lines of window glue.

### wgpu breaking changes that make older tutorials fail to compile

All from the [wgpu CHANGELOG @ v31.0.1](https://github.com/gfx-rs/wgpu/blob/v31.0.1/CHANGELOG.md):

- **v29:** `Surface::get_current_texture()` now returns a `CurrentSurfaceTexture` enum instead of `Result<_, SurfaceError>`. `InstanceDescriptor::default()` was removed. Use `InstanceDescriptor::new_with_display_handle(Box::new(event_loop.owned_display_handle()))`. `PipelineLayoutDescriptor::bind_group_layouts` items are now `Option<&BindGroupLayout>`. "Push constants" were renamed "immediates" (`immediate_size`, `set_immediates`) in v28.
- **v30:** `SurfaceTexture::present()` was replaced by `queue.present(surface_texture)`. `SurfaceConfiguration` gained `color_space` (use `SurfaceColorSpace::Auto`). `VertexState::buffers` items are now `Option<VertexBufferLayout>`.
- **v31:** `DeviceDescriptor` gained `default_queue`. `Queue::submit` returns `Option<SubmissionIndex>`. The `parking_lot` feature was removed. Vulkan-on-Windows can optionally present through DXGI.

**Lesson:** when a snippet from a blog won't compile, check its wgpu version first. Use docs.rs for the exact version you depend on.

## 2. The mental model (for a Java developer)

- **winit** is the windowing layer, roughly like AWT/Swing's `Frame` plus the event dispatch thread. It opens an OS window and gives you events (resize, mouse, keys, close). It does not draw anything.
- **wgpu** is the GPU API, a Rust implementation of the WebGPU standard. Under the hood it calls Vulkan, DirectX 12, Metal or OpenGL ([crate description](https://docs.rs/wgpu)). Think of it as JDBC: one API, many drivers.
- **The GPU is a separate computer.** It has its own memory. You don't call it method by method. You:
  1. upload data into **buffers** (arrays of bytes) and **textures** (images);
  2. describe once, in a **render pipeline**, how to turn that data into pixels. A pipeline is a compiled shader program plus fixed settings such as blending;
  3. each frame, record commands into a **command encoder**, then **submit** the whole batch to the **queue**.

  It works like building a SQL batch and executing it in one round trip, not issuing 10,000 single-row queries. That is why "fewer draw calls" matters.
- **Shaders** are small programs written in WGSL (WebGPU Shading Language) that run on the GPU. The **vertex shader** runs once per corner (vertex) and decides where it lands on screen. The **fragment shader** runs once per pixel covered and decides its colour.
- **Core wgpu objects**, created once at startup:
  - `Instance`: the entry point.
  - `Adapter`: a physical GPU.
  - `Device`: your logical connection, used to create resources.
  - `Queue`: where you submit work.
  - `Surface`: the window's drawable area.
  - `SurfaceConfiguration`: its size and pixel format.

## 3. Minimal app skeleton (wgpu 31 + winit 0.30)

This is adapted from the official [`02_hello_window` example @ v31.0.1](https://github.com/gfx-rs/wgpu/blob/v31.0.1/examples/standalone/02_hello_window/src/main.rs). I added two safety fixes, marked `// ADDED`. It clears the window to a colour every frame.

```rust
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window, WindowId},
};

struct State {
    instance: wgpu::Instance,
    window: Arc<Window>,          // shared ownership: the Surface also holds a clone
    device: wgpu::Device,
    queue: wgpu::Queue,
    size: winit::dpi::PhysicalSize<u32>,
    surface: wgpu::Surface<'static>,
    surface_format: wgpu::TextureFormat,
}

impl State {
    async fn new(display: OwnedDisplayHandle, window: Arc<Window>) -> State {
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle(Box::new(display)));
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default()).await.unwrap();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default()).await.unwrap();
        let size = window.inner_size();
        let surface = instance.create_surface(window.clone()).unwrap();
        let surface_format = surface.get_capabilities(&adapter).formats[0];
        let state = State { instance, window, device, queue, size, surface, surface_format };
        state.configure_surface();
        state
    }

    fn configure_surface(&self) {
        self.surface.configure(&self.device, &wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: self.surface_format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            view_formats: vec![self.surface_format.add_srgb_suffix()],
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            width: self.size.width,
            height: self.size.height,
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::AutoVsync,
        });
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 { return; } // ADDED: minimised window
        self.size = new_size;
        self.configure_surface();
    }

    fn render(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Timeout => return,          // skip this frame
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => { drop(t); self.configure_surface(); return; }
            wgpu::CurrentSurfaceTexture::Outdated => { self.configure_surface(); return; }
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self.instance.create_surface(self.window.clone()).unwrap();
                self.configure_surface();
                return;
            }
            wgpu::CurrentSurfaceTexture::Validation => unreachable!("no error scope registered"),
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.surface_format.add_srgb_suffix()),
            ..Default::default()
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.2, b: 0.1, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            // pass.set_pipeline(..); pass.set_bind_group(..); pass.set_vertex_buffer(..); pass.draw(..);
            let _ = &mut pass;
        } // pass dropped here = render pass ends (Rust's scope-based cleanup, like try-with-resources)
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}

#[derive(Default)]
struct App { state: Option<State> }   // None until the window exists

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() { return; } // ADDED: resumed may fire more than once
        let window = Arc::new(event_loop.create_window(Window::default_attributes()).unwrap());
        let state = pollster::block_on(State::new(event_loop.owned_display_handle(), window.clone()));
        self.state = Some(state);
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size), // a redraw follows automatically
            WindowEvent::RedrawRequested => { state.render(); state.window.request_redraw(); }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();                                  // RUST_LOG=wgpu=warn to see wgpu messages
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);      // game-style: loop continuously
    event_loop.run_app(&mut App::default()).unwrap();
}
```

What each part does, in plain terms:

- **`ApplicationHandler`** is a Rust trait, the equivalent of a Java interface. winit owns the main loop. You hand it your `App`, and it calls your methods back, much like a Swing `WindowListener`. `run_app` does not return until the app exits.
- **Why `Option<State>`:** in winit 0.30 you cannot create a window before the loop starts. The docs say: "It's recommended that applications should only initialize their graphics context and create a window after they have received their first `Resumed` event". Desktop platforms send `Resumed` once at startup. Android may send it again ([winit 0.30.13 `application.rs`](https://github.com/rust-windowing/winit/blob/v0.30.13/src/application.rs)). So `App` starts empty (`None`) and fills itself in. It is like a lazily initialised field, except Rust makes you handle the "not yet" case explicitly.
- **Why `Arc<Window>`:** `Surface<'static>` must not outlive the window. Passing an owned value (here a reference-counted `Arc`) to `create_surface` makes the surface keep the window alive ([wgpu CHANGELOG, "Safe & unified Surface Creation"](https://github.com/gfx-rs/wgpu/blob/v31.0.1/CHANGELOG.md)). `Arc` is Rust's reference-counted shared pointer. It is the closest thing to a normal Java object reference.
- **Why `async` and `pollster::block_on`:** `request_adapter` and `request_device` are `async` because on the web they really are asynchronous. On native they finish quickly. Rust's `async fn` does nothing until an "executor" drives it, and winit's callbacks are ordinary synchronous functions. `pollster::block_on` is the smallest possible executor: it just waits for the result. The official example does exactly this. Compare it to `CompletableFuture.join()`.
- **The render loop:** `RedrawRequested` → render → `request_redraw()` again. With `ControlFlow::Poll` the loop never sleeps, as games usually want. `ControlFlow::Wait` would save CPU when idle (comments in the official example).

## 4. Drawing a large 2D tile map and many sprites efficiently

### The core idea: one quad, many instances

A tile or a sprite on screen is a textured rectangle, made of 2 triangles and 4 corners. The naive approach (one draw call per tile) costs CPU time per call. A 200×200 map is 40,000 calls per frame, far too many. Instead:

- Upload one quad. Then upload an **instance buffer**: an array with one small struct per tile, e.g. `{ pos: [f32; 2], atlas_index: u32 }`.
- Mark that buffer's layout with `step_mode: VertexStepMode::Instance`. Then call `pass.draw(0..6, 0..tile_count)` (or `draw_indexed`). The GPU runs the vertex shader for every (corner, instance) pair, in parallel ([`VertexStepMode` docs](https://docs.rs/wgpu/latest/wgpu/enum.VertexStepMode.html)).
- The vertex shader computes each corner's world position as `instance.pos + corner_offset`. It then multiplies by the **camera matrix** (a uniform buffer: a small read-only constant block shared by every instance) to get the screen position. It also picks the texture coordinates from `atlas_index`.

This is exactly what [learn-wgpu's Instancing tutorial](https://sotrh.github.io/learn-wgpu/beginner/tutorial7-instancing/) teaches (in 3D, but the mechanism is identical). The learn-wgpu tutorial series is updated for wgpu 31 and is the best step-by-step companion.

Rust detail: the instance struct is `#[repr(C)]` with `#[derive(bytemuck::Pod, bytemuck::Zeroable)]`. `bytemuck::cast_slice(&instances)` then gives a `&[u8]` for `queue.write_buffer(&buf, 0, bytes)`, with no manual serialisation. `#[repr(C)]` fixes the field layout in memory, which Java never lets you control.

### Textures: atlas or array

All tile and sprite images should come from one texture bound once. Otherwise you would need a separate draw call for every texture switch. There are two options:

| | Texture atlas (one big image) | 2D texture array (`TextureViewDimension::D2Array`) |
|---|---|---|
| What | Many small images packed into one big PNG. The shader picks a sub-rectangle by UV coordinates. | A stack of same-sized images ("layers"). The shader picks a layer index. |
| Pros | Works for mixed sprite sizes. The classic approach. | No edge bleeding. Indexing is trivial (`layer = atlas_index`). |
| Cons | **Bleeding:** neighbouring images leak in at the edges when filtering or mipmapping. Fix with `FilterMode::Nearest` for pixel art, 1–2 px padding (extruded edges), or half-texel UV insets. | All layers must have the same size. There is a cap on the number of layers (`Limits::max_texture_array_layers`). |

For a colony sim whose tiles all share one size (e.g. 32×32), a **texture array for terrain** plus an **atlas or array for sprites** is a reasonable choice. Both are core WebGPU features, available everywhere wgpu runs. (Trade-off analysis is general GPU practice. The limit names come from `wgpu::Limits`. Check `adapter.limits()` at runtime rather than hard-coding numbers.)

### Structure: one draw call per layer

1. **Terrain layer.** One instance per tile. The buffer is built once when the map loads and rewritten only when a tile changes (`queue.write_buffer` of the changed range, or the whole buffer: 40k × 12 bytes ≈ 480 KB, which is cheap). Camera pan and zoom only change the camera uniform, never the tile buffer.
2. **Static objects** (walls, items): same approach, a separate buffer, rebuilt when a Designation or Job changes them.
3. **Dynamic sprites** (Colonists): a small instance buffer rewritten every frame from simulation state.
4. **Overlays** (selection box, debug paths): another instanced layer, or simple coloured quads.

The draw order inside one render pass is the stacking order: later draws paint over earlier ones. With alpha blending (`BlendState::ALPHA_BLENDING`) on, draw back to front, so no depth buffer is needed for 2D. This is general GPU practice.

Buffers have a fixed size once created. Allocate them with spare capacity. When the count exceeds it, create a bigger one, the way `ArrayList` grows. Buffers need `BufferUsages::VERTEX | BufferUsages::COPY_DST` to be written by `queue.write_buffer`.

### Scaling further (later, not needed for the slice)

- **Chunking:** split the map into e.g. 32×32-tile chunks, each with its own instance buffer. This allows skipping chunks that are off-screen (culling) and rebuilding only the chunk that changed. The step after that is a "tilemap shader": store tile IDs in a texture and draw one big quad, with the fragment shader looking up which tile each pixel falls in. It is very fast but harder to debug, so a poor first choice for learning. (General technique, no single primary source.)
- A 200×200 or 250×250 map drawn as one instanced draw call is well within any GPU's budget. Start simple.

### Coordinates (needed for camera and mouse-to-tile mapping)

- wgpu's clip space follows WebGPU: x and y run from -1 to 1 with **y pointing up**, and depth runs from 0 to 1. Texture coordinates and framebuffer pixels have their origin at the **top-left with y pointing down** (WebGPU spec coordinate systems; also wgpu's `CoordinateSystem` docs).
- winit reports window size and mouse position (`WindowEvent::CursorMoved`) in **physical pixels, top-left origin, y down**. To turn a mouse click into a tile: pixel → normalised screen coordinate (flip y) → inverse camera matrix → world → `floor()` to get the tile index. Keep this function pure and unit-test it.
- `Resized` gives physical pixels. On a 150 %-scaled Windows display that is not the "logical" size. Use physical pixels consistently.

## 5. Beginner traps, with fixes

1. **Copying old tutorials.** wgpu breaks its API in every major release (see §1). Pin `wgpu = "31"` and read [docs.rs/wgpu/31](https://docs.rs/wgpu/31.0.1/wgpu/) plus the official [examples at the v31.0.1 tag](https://github.com/gfx-rs/wgpu/tree/v31.0.1/examples).
2. **Creating the window too early.** In winit 0.30 you create it in `resumed()`, not in `main()`. `EventLoop::create_window` is deprecated or removed. Guard against `resumed()` being called twice. In 0.31 the place moves to `can_create_surfaces()`.
3. **Async setup.** `request_adapter` and `request_device` return futures. Use `pollster::block_on`. Don't pull in tokio for this.
4. **Zero-sized surface panics.** `Surface::configure` panics if `config.width` or `config.height` is zero ([`Surface::configure` docs](https://docs.rs/wgpu/latest/wgpu/struct.Surface.html)). Minimising a window on Windows produces `Resized(0×0)`. The official hello_window example does *not* guard against this. Skip resize, and skip rendering, while the size is zero.
5. **Surface loss and resize.** Since v29, `get_current_texture()` returns `CurrentSurfaceTexture`. Each variant needs handling:
   - `Occluded` and `Timeout`: skip the frame.
   - `Outdated` and `Suboptimal`: reconfigure.
   - `Lost`: recreate the surface.
   - `Validation`: only appears if you installed an error handler.

   Also: `configure()` panics if an old `SurfaceTexture` is still alive. That is why the example `drop`s it first ([wgpu CHANGELOG v29](https://github.com/gfx-rs/wgpu/blob/v31.0.1/CHANGELOG.md); `Surface::configure` docs).
6. **Present order.** The order is `queue.submit(...)`, then `window.pre_present_notify()`, then `queue.present(frame)`. `frame.present()` no longer exists (v30).
7. **sRGB colours look washed out or too dark.** The surface format may or may not be sRGB. The official example renders through an sRGB view (`format.add_srgb_suffix()` in both `view_formats` and the view descriptor). Shader output is then treated as linear and converted on write. Load colour textures as `Rgba8UnormSrgb` to match.
8. **Validation errors panic.** By default wgpu panics with a descriptive message on API misuse. Read the message: it is usually precise. Run with `RUST_LOG=wgpu=warn` (`env_logger`) for more detail.
9. **Uniform and struct layout.** WGSL has alignment rules (e.g. `vec3` takes 16 bytes). Use `#[repr(C)]` plus bytemuck, and prefer `vec2`/`vec4`/`mat4x4` in uniforms to avoid padding surprises.
10. **Debug builds are slow.** wgpu, naga (the shader compiler) and image decoding are heavy. Optimising dependencies while keeping your own crate in debug mode is a standard Cargo setting: `[profile.dev.package."*"] opt-level = 2` ([Cargo book: profile overrides](https://doc.rust-lang.org/cargo/reference/profiles.html#overrides)).
11. **Mixing rendering and simulation timing.** Render whenever winit asks. Advance the deterministic simulation in fixed Ticks from an accumulator of elapsed time, and render whatever state exists. That decision belongs to the simulation-loop ticket. The renderer should only *read* the simulation state.
12. **Rust borrow fights in `window_event`.** Take `let Some(state) = self.state.as_mut() else { return };` once at the top, then pass `&mut state` around. Don't try to hold references to `State` fields inside other long-lived structs. Rebuild them, or index them, instead.

## Sources

- crates.io API: version lists for wgpu, winit, pollster, bytemuck, glam, image, env_logger, log; dependency lists for wgpu 31.0.1 and winit 0.30.13.
- wgpu CHANGELOG @ v31.0.1: https://github.com/gfx-rs/wgpu/blob/v31.0.1/CHANGELOG.md
- wgpu official example `02_hello_window` @ v31.0.1: https://github.com/gfx-rs/wgpu/tree/v31.0.1/examples/standalone/02_hello_window
- wgpu API docs (via Context7, docs.rs): `Surface::configure`, `SurfaceConfiguration`, `Surface::get_current_texture`, `VertexStepMode`, `VertexBufferLayout`, `RenderPass::draw`/`draw_indexed`.
- winit 0.30.13 `ApplicationHandler` source and docs: https://github.com/rust-windowing/winit/blob/v0.30.13/src/application.rs
- winit 0.31 changelog: https://github.com/rust-windowing/winit/blob/master/winit/src/changelog/v0.31.md
- learn-wgpu (targets wgpu 31 / winit 0.30): https://sotrh.github.io/learn-wgpu/ (The Surface; Instancing)
- Cargo book, profiles: https://doc.rust-lang.org/cargo/reference/profiles.html
