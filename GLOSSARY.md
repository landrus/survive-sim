# Colony Engine

A from-scratch engine for a top-down, tile-based colony simulation game, in the style of RimWorld.

## World

**Map**:
The tile grid a colony lives on, and everything placed on it.
_Avoid_: Level, world, scene

**Tile**:
One square cell of the Map, with a terrain type.
_Avoid_: Cell, square

## Agents

**Pawn**:
Any simulated agent that takes Jobs.
_Avoid_: Unit, actor, NPC, character

**Colonist**:
A Pawn the player owns.
_Avoid_: Settler, citizen

**Need**:
A Pawn's meter that decays over time and drives behaviour when low (e.g. hunger, rest).

**Job**:
A single unit of work a Pawn performs, such as hauling an item, building a wall, eating or sleeping.
_Avoid_: Task, order, action

## Player

**Designation**:
A player's mark on the Map requesting work, such as "build a wall here", which Pawns pick up as Jobs.
_Avoid_: Order, command

## Time

**Tick**:
One fixed step of the simulation; all game time is counted in Ticks.
_Avoid_: Frame, turn

## Content

**Def**:
A data-file definition of a kind of thing (a terrain, an item, a building) that the engine loads rather than hard-codes.
_Avoid_: Template, prefab, blueprint
