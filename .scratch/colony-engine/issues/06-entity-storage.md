# How are Pawns, items and buildings stored in memory?

Type: grilling
Status: open
Blocked by: 05
Map: [Colony engine: first playable slice](../map.md)

## Question

Choose the entity storage model for the simulation: a hand-rolled ECS (components in arrays, entities as ids), generational arenas of typed structs, or something closer to RimWorld's class hierarchy. How does each fit Rust's ownership and borrowing rules, Java habits that won't carry over, determinism, and future save/load? How do things refer to each other (ids, not references)?
