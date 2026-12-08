# Pawn AI: choosing a Job and carrying it out

Decision record: [ADR 0006](../adr/0006-ordered-job-choice-and-enum-jobs.md). Background: [colony-sim Pawn AI research](../research/colony-sim-pawn-ai.md).

## Two questions, two halves of the code

Every colony-sim AI splits into two parts:

- **"What should I do next?"** This runs only when a Pawn has no Job. It's one function, `choose_job`, that returns `Option<Job>`.
- **"How do I do it?"** This runs every Tick while a Pawn has a Job. It's one function, `tick_job`, that advances the Job by a step, finishes it, or fails it.

Keeping them apart is the main idea. Choosing can be as clever as you like (RimWorld uses a tree of priority nodes), and doing stays dumb: a fixed list of steps.

## Choosing: an ordered list

```
1. urgent Need?            -> Eat / Sleep
2. carrying an Item?       -> PutDown
3. Need below seek?        -> Eat / Sleep
4. work givers, in order:  build -> clear site -> deliver
5. otherwise               -> Wander
```

Think of a Java *chain of responsibility*: each entry gets a chance to return a Job, and the first non-empty answer wins. In Rust that reads naturally as a chain of `Option`s: `urgent_need(..).or_else(|| put_down(..)).or_else(|| ...)`. `or_else` takes a closure, so later entries aren't even computed once one has answered (like Java's `Optional.or(Supplier)`).

A **work giver** asks: *what are the candidates* (sites, Items on sites)? *Which are allowed* (not reserved, reachable)? *Which is nearest* (`find_nearest`, ties to the lowest id)? It then builds the Job.

## Doing: a Job is an enum with a step counter

```rust
enum Job {
    Eat     { food: Id<Item>, step: u8 },
    Sleep,
    Deliver { item: Id<Item>, site: Id<ConstructionSite>, step: u8 },
    Build   { site: Id<ConstructionSite>, step: u8 },
    Clear   { item: Id<Item>, step: u8 },
    PutDown { step: u8 },
    Wander  { wait_left: u32, step: u8 },
}
```

In Java this would be a `sealed interface Job` with `record`s and a `switch` over them. Rust enums *are* that, built into the language, and `match` makes you handle every variant. Forget one and it won't compile.

Each variant is a tiny **state machine**. `Deliver` goes: 0 = walk to the Item → 1 = pick up → 2 = walk to the site → 3 = unload. Every Tick, `tick_job` matches on `(variant, step)`, does a little work, and either stays put, bumps `step`, or reports `Done` / `Failed`.

**Why not a list of closures, like RimWorld's Toils?** Closures that capture parts of `Sim` and change them later fight the borrow checker. A plain number plus a `match` holds no borrows between Ticks: each Tick borrows `&mut Sim` fresh.

## Walking is its own component

A Job never moves the Pawn itself. A "go to" step sets `pawn.movement = Some(path)` and, on later Ticks, just asks: arrived? failed? still walking? The movement code ([pathfinding](pathfinding.md)) handles steps, re-pathing and giving up. Every Job reuses it. That's composition over inheritance, the same advice you know from Java.

## Things vanish: every lookup is an `Option`

Arenas return `Option` (ADR 0002). An Item eaten by someone else, or a site the player cancelled, comes back as `None`. Each step starts by looking up its targets. If one is gone, the Job fails. There is no null-pointer exception waiting three calls later, because the type made you decide up front.

## Reservations

```rust
reservations: BTreeMap<ThingId, Id<Pawn>>
```

Before a Job's first step it reserves every Thing it will touch. If any is taken, the Job isn't started. Work givers skip reserved Things, so two Pawns never walk to the same stack. When a Job ends, whether done or failed, its Reservations are removed. Put that release in *one* place ("end Job"), so no code path can forget it.

`BTreeMap` rather than `HashMap`: Rust's `HashMap` is seeded randomly per process, so iterating it gives a different order on each run and breaks determinism (ADR 0003). `BTreeMap` iterates in key order, like Java's `TreeMap`.

## Interrupting

Each Tick the Pawn checks: is any Need urgent, and is my current Job *not* already satisfying an urgent Need? If so, it fails the Job (releasing Reservations) and chooses again. A Pawn holding an Item keeps it. It can eat or sleep with it in hand, then the "put down" entry tidies up afterwards.

## The build pipeline, end to end

1. The player drags a Wall Designation. Each free Tile gets a **Construction site** (Tiles with an Item are allowed; Walls and sites are skipped).
2. **Deliver** carries materials (splitting stacks up to `stack_limit`) until the site's counter reaches `WallDef.cost`.
3. **Clear** carries any Item lying on the site's Tile to the nearest Tile that fits.
4. **Build** stands next to the site, adding work each Tick until `work_to_build`. Then the Map's "Tile changed" method places the Wall, but only once no Item and no Pawn is on the Tile.

Each stage is a separate, short Job. A hungry Pawn therefore gets to eat between them, without any special code.

## Rust lessons along the way

- **Enums with data plus exhaustive `match`**: the main tool for closed sets of behaviour.
- **`Option` chaining** (`or_else`, `?`, `let Some(x) = .. else { return Failed }`) for "maybe there's a Job" and "maybe the target still exists".
- **Short borrows by id**: look up, change, let go. Never keep `&mut Pawn` while also reaching for `&mut Item`. Copy the ids out first, then look up each one when you need it.
- **Moving a value**: picking up removes the `Item` from its arena and moves it into `pawn.carrying: Option<Item>`. Putting down moves it back. `Option::take()` is the tool.
