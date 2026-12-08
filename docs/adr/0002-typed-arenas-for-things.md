# Typed generational arenas for Things, not an ECS or a trait-object hierarchy

The simulation stores each kind of Thing (Pawns, Items, Construction sites) in its own hand-written generational arena, `Arena<T>`, holding plain structs. Things refer to each other only by typed ids (`Id<Pawn>`, `Id<Item>`; a `ThingId` enum where any kind fits), never by Rust references, `Rc` or `RefCell`. A lookup returns `Option`, so "the target vanished" is an ordinary `None` a Job handles. Systems are free functions over `&mut Sim`; each Tick, Pawns update one after another in id order, taking short borrows by id, so later Pawns see earlier Pawns' changes and reservations.

Walls are not Things: they are part of the Tile (`Tile { terrain, wall: Option<WallDefId> }`), and the Map (one row-major `Vec<Tile>`, private fields) changes only through its "Tile changed" method, which keeps the movement cache, per-Tile Item index and reachability index current. A carried Item is moved out of the arena into `Pawn::carrying` by value.

## Considered options

- **Hand-rolled ECS** (entities as ids, components in tables): how most modern engines work, but building one well is its own project, drags generics and type erasure in before any game logic, and 3 Pawns give no performance reason. A possible later milestone if typed arenas start to hurt as kinds multiply.
- **Trait-object hierarchy** (`Vec<Box<dyn Thing>>`, RimWorld's shape): familiar from Java, but forces downcasting in every Job and fights the borrow checker whenever one Thing changes another.
- **Ever-increasing ids + `BTreeMap`**: simpler than generations, but the arena is a better Rust exercise (generics, `Option`, iterators, `PhantomData`) and gives O(1) lookup.
- **Edge walls** (walls on the borders between Tiles): richer building, but every movement check becomes "can I cross from A to B". Movement goes through one `can_step(from, to)` function so this stays switchable.

## Consequences

- Plain data with ids keeps the simulation deterministic and makes save/load possible later.
- A carried Item has no id, so it can't be targeted or reserved while carried; the renderer draws it from the Pawn.
- Adding a Thing kind means a new arena and a new `ThingId` variant: cheap at this size, the pressure point that would motivate an ECS.
