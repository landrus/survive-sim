# Colony engine: first playable slice

Label: wayfinder:map

## Destination

A build-ready spec for the **first playable slice** of a from-scratch RimWorld-style colony-sim engine in Rust: every architecture decision made, and the slice cut into ordered learning milestones (see [In what order is the slice built, and what does each step teach?](issues/12-milestone-plan.md)).

The slice: a tile Map with a few terrain types, 3 Colonists, Needs (hunger, rest), Jobs (haul, build a wall, eat, sleep), pathfinding, Designations (drag to order a wall), camera pan/zoom, pause and speed controls.

## Notes

- **Learning first.** The goal is to learn Rust properly and learn how game engines work; the game will likely never ship. Prefer understanding over speed; rewriting is fine.
- **Learner profile:** 25+ years of Java, C basics from long ago, a little Rust. Explain Rust by contrast with Java (traits vs. interfaces, ownership vs. GC, enums vs. class hierarchies). Explain every crate and engine concept in plain terms; assume no prior game-engine knowledge.
- **Teaching mode:** mixed. Claude scaffolds boilerplate; the learner types core logic and anything Rust-specific (ownership, borrowing, traits, pattern matching).
- **From scratch on winit + wgpu.** Foundational crates are allowed (windowing, GPU, maths, byte casting, image decoding, logging); no engine, ECS or pathfinding crates. The exact list and the rule for additions live in [ADR 0001](../../docs/adr/0001-crate-allowlist-and-workspace.md).
- **Simulation is headless and deterministic:** runs without a window, advances in fixed Ticks, same seed + inputs = same result, unit-tested with `cargo test`.
- **Content is data-driven (Defs)** for testability and moddability.
- **Platform:** Windows as dev target; don't break cross-platform; no web/wasm.
- **Docs:** domain terms in `GLOSSARY.md`; hard-to-reverse calls in `docs/adr/`; durable explanations for the learner in `docs/learning/`.
- **Skills:** for grilling tickets, call the Skill tool for "grilling" and "domain-modeling".
- **Research findings** live in `.scratch/colony-engine/research/` (the repo has no commits or remote yet, so no throwaway research branches).

## Decisions so far

<!-- one line per closed ticket: [title](link): gist -->

- [What pathfinding do grid colony sims need?](issues/03-grid-pathfinding.md): slice = plain A* + flood-fill reachability index + multi-target Dijkstra for "nearest X"; RimWorld-style regions later for scale; skip JPS (needs uniform cost). Route all Map edits through one "Tile changed" choke point.
- [How should Defs be stored and loaded in Rust?](issues/04-def-data-formats.md): serde + RON; Defs reference each other by name, resolved post-load into typed ids in a DefDatabase; validation collects all errors and runs as a test; skip ParentName inheritance (serde defaults) and hot reload for the slice.
- [How do winit and wgpu work today for 2D tile rendering?](issues/01-wgpu-winit-2d-rendering.md): wgpu 31 + winit 0.30 (`ApplicationHandler`, GPU setup in `resumed()` via `pollster`); tiles/sprites as instanced quads from one atlas, camera as a uniform, ~1 draw call per layer; guard 0×0 surface on minimize. learn-wgpu is current and a good companion. Adds `pollster` to the allowlist question.
- [How do colony sims structure Pawn AI and Jobs?](issues/02-rimworld-pawn-ai.md): two halves — *choosing* a Job (priority list + Need-vs-work comparison + scanning work givers) and *doing* it (reserve targets, then step through a fixed sequence across Ticks; fail cleanly if a target vanishes). Needs mostly win between Jobs; only emergencies interrupt. Slice: hard-coded priorities, Jobs as Rust enum state machines, reservations.
- [Which crates are allowed, and how is the code split into crates/modules?](issues/05-crate-allowlist-and-layout.md): workspace of `sim` (headless; serde/ron/log only, hand-written RNG) / `render` / `app` (winit, wgpu, pollster, bytemuck, glam, image, env_logger); renderer reads `&Sim` only in an extract step; plain `cargo test`, no test crates yet. ADR 0001.

## Not yet specified

- **UI in the slice:** how much is needed (text rendering/fonts, selection, an info panel for a Pawn, speed buttons) and how it's built. Hangs on the rendering architecture.
- **Input & Designation tools:** mouse/keyboard handling, drag-box selection, turning a drag into Designations. Hangs on the simulation loop (how input reaches the sim) and rendering (screen-to-tile mapping).
- **Map creation:** hand-authored test maps vs. simple generation (noise); where Map data comes from in tests.
- **Debug tooling:** overlays (paths, reservations), a Pawn inspector, a dev console, logging conventions. Probably valuable early for learning.
- **Testing strategy for the simulation:** beyond unit tests, e.g. scenario tests that run N Ticks and assert outcomes.
- **Assets:** placeholder art, building an atlas, where textures live relative to Defs.
- **Dev workflow:** rustfmt, clippy, profiles (debug builds of wgpu are slow), how code review/teaching loops work in practice.

## Out of scope

- Combat, temperature, rooms, mood, skills, research, trading, animals: beyond the first playable slice.
- Multithreading the simulation: deferred; determinism rules keep it possible later.
- Save/load: deferred; the headless, deterministic simulation keeps it possible later.
- Web/wasm target.
- Shipping a game.
