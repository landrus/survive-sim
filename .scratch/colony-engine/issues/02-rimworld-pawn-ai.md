# How do colony sims structure Pawn AI and Jobs?

Type: research
Status: resolved
Blocked by: 
Map: [Colony engine: first playable slice](../map.md)

## Question

How does RimWorld structure Pawn decision-making and work: ThinkTree, JobGiver, WorkGiver, JobDriver/Toils, reservations, and how Needs interrupt work? How do other colony sims (Dwarf Fortress, Oxygen Not Included, Going Medieval) compare? Which parts are essential for a slice with hunger, rest, hauling and building, and which are refinements?

## Answer

RimWorld splits Pawn AI into *choosing* a Job (a Def-defined ThinkTree: ordered priority nodes, a numeric PrioritySorter weighing eat/sleep/work, and `JobGiver_Work` walking work types → WorkGivers in priority order) and *doing* it (a JobDriver that runs a fixed list of Toils Tick by Tick, after reserving its targets).
Needs mostly win at Job boundaries; only emergencies such as starving sit higher in the tree and preempt work. Building is a three-Job pipeline: blueprint → deliver materials → construct.
DF moved from "jobs pick the nearest dwarf" towards a merged matching model plus "Do This Now". ONI uses per-Dupe category priority + per-errand 1–9 + Yellow Alert. Going Medieval copies RimWorld.
Slice essentials: a hard-coded priority list with a need-vs-work comparison, a few scanning work givers, Jobs as enum state machines of Toils, reservations, and fail-on-invalid-target. A data-driven ThinkTree, priority grids, opportunistic hauling, job queues and interruption flags are refinements.

Details: [colony-sim-pawn-ai.md](../research/colony-sim-pawn-ai.md)
