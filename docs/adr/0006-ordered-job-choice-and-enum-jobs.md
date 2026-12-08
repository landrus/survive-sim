# Ordered Job choice, enum Jobs with separate movement, exclusive Reservations

An idle Pawn chooses its next Job in one function, `choose_job(&Sim, Id<Pawn>) -> Option<Job>`, by walking a hard-coded ordered list. The first entry that produces a Job wins:

1. An **urgent** Need (level below the NeedDef's urgent threshold), lowest level first.
2. **Put down** a carried Item.
3. A Need below its **seek** threshold, lowest level first.
4. **Work givers**, in this fixed order: build a fully supplied site → clear Items off a designated or site Tile → deliver materials to a Designation or site.
5. **Wander**: walk to a random reachable Tile nearby (seeded RNG), then wait about 2 game-seconds.

Targets are the nearest by travel time from the Pawn (`find_nearest`), skipping anything already reserved. Ties go to the lowest id. There are no per-Colonist work priorities and no schedules. Only an urgent Need interrupts a running Job, unless that Job already satisfies an urgent Need. Needs below seek wait for the Job to end.

A Job is a Rust enum variant holding its targets and a `step` counter (`Deliver { item, tile, step }`). Walking is not part of any Job: the Pawn has its own `movement: Option<Path>`, which follows ADR 0005's re-path and failure rules. A "go to" step starts a path and waits for "arrived" or "failed". Each step first checks its targets still exist; a `None` from an arena fails the Job.

`Sim` holds one exclusive Reservation table, `BTreeMap<ReservationTarget, Id<Pawn>>`, where `enum ReservationTarget { Thing(ThingId), Tile(TilePos) }`. A Job reserves everything it uses before its first step: the food stack for Eat; the source stack and the construction Tile for Deliver; the construction Tile for Build; the Item for Clear. Construction Jobs target and reserve the **Tile**, not the site, because a Deliver Job usually starts at a Designation and creates the site partway through; each step looks up whatever is on the Tile now. All of a Job's Reservations are released when it ends, whether it finished or failed. A failed Job does **not** drop a carried Item. The Pawn keeps it, and the "put down" entry then walks it to the nearest Tile that fits: empty, or a same-kind stack with room, never a designated or site Tile.

## Designations come before Construction sites

A build Designation is the player's mark of future work; nothing has happened yet. It is not a Thing: `Sim` keeps `BTreeMap<TilePos, Designation>` with `enum Designation { BuildWall(WallDefId) }`, at most one per Tile. The **first material delivery** turns it into a Construction site: the Designation is removed and a site is created with that delivery already counted. Clearing an Item off a designated Tile does not. Cancelling a Designation has no side effects; cancelling a site refunds its materials (below). Either way, Jobs aimed at the Tile fail at their next step.

## Slice rules this relies on

- Need levels run from 0 to 1; at 0 nothing happens. Pawns eat in place at a food stack (one unit per meal) and sleep on the spot until rested.
- Food and materials are placed at Map creation. Hauling means only delivering to sites or clearing them; there are no stockpiles.
- A `WallDef.cost` names an Item and a count. Deliveries split stacks up to `stack_limit`; delivered materials go into the site's counter and stop being Items. A site is built only when fully supplied, with no Item and no Pawn on its Tile.
- Build Designations may cover Items, but not Walls, sites or other Designations. Cancelling a site refunds its delivered materials as an Item, put down on the nearest Tile that fits.

## Considered options

- **RimWorld's numeric PrioritySorter** (eat, sleep and work each score themselves; highest wins): more flexible, but needs tuning before anything works. Everything lives inside `choose_job`, so switching later is a local change.
- **Data-driven ThinkTree / JobDefs**: behaviour is code (ADR 0004); a tree in data only pays off with mods.
- **Trait objects per Job** (`Box<dyn JobDriver>`): the Java/C# shape. A closed set of Jobs is clearer as an enum and `match`, and avoids borrowing trouble.
- **Movement inside each Job variant**: would repeat path following and failure handling in every Job.
- **Drop or teleport the carried Item on failure**: simpler, but an Item appearing out of nowhere breaks the physical model. Walking it to a free Tile reuses the same steps as clearing a site.
- **Shared Reservations** (several Pawns per site, counting promised materials): faster building of one large site, but over-delivery bookkeeping. With exclusive Reservations, the three Colonists spread over different sites of a wall line.
- **Create the site when the Designation is placed** (this ADR's first version): one fewer concept, but a site then exists before anything happened, and removing a mark would look like undoing work.
- **Reserve the site by `ThingId` and hand the Reservation over when a Designation becomes a site**: keeps one key type, but moves a Reservation in the middle of a Job.
- **Forbid designating over Items**: avoids the clear-site Job, but the player would have to move Items by hand.

## Consequences

- Only one Pawn eats from a stack at a time; with a single stack left, Pawns queue for food.
- A Pawn may eat or sleep while carrying an Item, which lives inside the Pawn.
- Adding a Job means one enum variant, its steps, and an entry in `choose_job`'s list.
