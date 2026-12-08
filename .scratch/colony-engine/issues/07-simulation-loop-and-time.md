# How does the simulation loop advance time, and how does player input reach it?

Type: grilling
Status: open
Blocked by: 05
Map: [Colony engine: first playable slice](../map.md)

## Question

Define the Tick: rate per second, pause and speed controls, decoupling the fixed-step simulation from the variable-rate render loop (accumulator, interpolation or not). Fix the determinism rules (seeded RNG, ordered iteration, no wall-clock time in the simulation). Decide how player input enters the simulation, e.g. as commands applied at a Tick boundary. Set target Map size and Pawn count for the slice.
