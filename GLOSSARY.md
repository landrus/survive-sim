# Colony Engine

A from-scratch engine for a top-down, tile-based colony simulation game, in the style of RimWorld.

## World

**Map**:
The tile grid a colony lives on, and everything placed on it.
_Avoid_: Level, world, scene

**Map generation**:
Building a new Map's terrain from a seed, so the same seed always yields the same Map.
_Avoid_: Worldgen, level generation

**Scenario**:
The starting conditions of a game: the Map's size, how its terrain is generated, and which Colonists and Items it begins with.
_Avoid_: Preset, setup, level

**Tile**:
One square cell of the Map, with a terrain type.
_Avoid_: Cell, square

**Chunk**:
A fixed square block of Tiles that the Map is divided into, so changes can be tracked per area instead of per Map.
_Avoid_: Region (reserved for the pathfinding concept), sector, block

**Wall**:
A solid structure filling a whole Tile that Pawns can't walk through. Part of the Map, not a Thing.

**Construction site**:
A Thing marking a Tile where building a Wall has begun; it comes into being with the first work done there, collects delivered materials and work, and becomes part of the Map when finished. Unlike a Designation, removing it has consequences, such as refunding delivered materials.
_Avoid_: Blueprint, frame

**Thing**:
Anything on the Map with its own identity that isn't part of a Tile, such as a Pawn or an Item. Jobs and reservations target Things.
_Avoid_: Entity, object, actor

**Item**:
A Thing that can be picked up, carried and stored, such as a stack of wood or a meal. An Item has a kind and a count; at most one Item lies on a Tile.
_Avoid_: Resource, object

## Agents

**Pawn**:
Any simulated agent that takes Jobs.
_Avoid_: Unit, actor, NPC, character

**Colonist**:
A Pawn the player owns.
_Avoid_: Settler, citizen

**Need**:
A Pawn's meter that decays over time and drives behaviour when low (e.g. hunger, rest). Each kind of Need is a Def and is satisfied by one kind of activity, such as eating or sleeping. Below its seek threshold a Pawn attends to the Need once its current Job ends; below its urgent threshold the Pawn abandons its current Job for it.

**Job**:
A single unit of work a Pawn performs, such as hauling an item, building a wall, eating or sleeping.
_Avoid_: Task, order, action

**Work giver**:
A source of work Jobs, such as "build a supplied Construction site", "clear Items off a Construction site" or "deliver materials to a Construction site". An idle Pawn asks the work givers in a fixed order for a Job.
_Avoid_: Work type, job provider

**Reservation**:
A Pawn's exclusive claim on a Thing for the duration of a Job, so no other Pawn takes the same Thing. Released when the Job ends, whether it finished or failed.
_Avoid_: Lock, claim

## Player

**Designation**:
A player's mark on a Tile requesting future work, such as "build a wall here", which Pawns pick up as Jobs. Nothing has happened yet: a Designation can be removed without side effects. Once the first work is done on a build Designation, it gives way to a Construction site.
_Avoid_: Order, command

**Player action**:
A message from the player to the simulation, such as "designate walls in this area" or "cancel these Designations"; placing one may create or remove Designations. Takes effect between Ticks, even while paused.
_Avoid_: Command, order, input, event

**Action log**:
The record of a game's history: its seed and Scenario, then every Player action exactly as sent, with the Tick it arrived at.
_Avoid_: Input log, replay file, history

**Replay**:
Recreating a game from its Action log alone. A Replay reaches exactly the same state as the original game.
_Avoid_: Playback, recording

**Inspector**:
The on-screen panel describing the one selected Thing, such as a Pawn's Needs and current Job. It only shows; it never changes the game.
_Avoid_: Info panel, tooltip, details

**Debug overlay**:
An optional drawing over the Map that reveals hidden simulation state, such as Pawn paths, Reservations or which Tiles are reachable. It only shows; it never changes the game.
_Avoid_: Gizmo, debug layer

**Debug action**:
A Player action that bends the rules for testing, such as spawning Items or making a Pawn hungry. Like any Player action it is part of a game's history and is replayed.
_Avoid_: Cheat, console command

## Time

**Tick**:
One fixed step of the simulation; all game time is counted in Ticks.
_Avoid_: Frame, turn

**Day**:
One game day, a fixed number of Ticks; the time of day is read from the Tick count.
_Avoid_: Cycle

## Content

**Def**:
A data-file definition of a kind of thing (a terrain, an item, a building) that the engine loads rather than hard-codes.
_Avoid_: Template, prefab, blueprint
