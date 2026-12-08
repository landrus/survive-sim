# Pawn AI and Jobs in colony sims

Research for [How do colony sims structure Pawn AI and Jobs?](https://github.com/landrus/survive-sim/issues/3).
Terms follow `GLOSSARY.md` (Pawn, Colonist, Need, Job, Designation, Tick, Def). RimWorld class names (ThinkTree, JobGiver, WorkGiver, JobDriver, Toil) are RimWorld's own and are kept as-is when describing RimWorld.

## TL;DR

- RimWorld splits Pawn AI into two questions. **"What should I do next?"** is answered by a **ThinkTree**, a data-defined (Def) priority tree whose leaves (**JobGivers**) each try to produce a Job. **"How do I do it?"** is answered by a **JobDriver**, which turns one Job into a fixed list of small steps (**Toils**: walk there, pick up, work N Ticks, place) that run Tick by Tick.
- **Work** (hauling, building) is just one JobGiver (`JobGiver_Work`) in the tree. It walks the Colonist's **work types** in the player's priority order, and inside each work type its **WorkGivers** in a fixed Def order. Each WorkGiver scans for candidate targets (often things the player marked with a Designation) and turns the best one into a Job.
- **Needs mostly win at Job boundaries**, not mid-Job: when a Job ends, the tree is evaluated again and a sorter weighs "eat" / "sleep" / "work" by a numeric priority. Only real emergencies (starving, fire, threats) sit higher in the tree and can preempt work.
- **Reservations** stop two Pawns taking the same target: a JobDriver reserves its targets before its first Toil and the Job is aborted if reservation fails.
- **For the slice** (hunger, rest, hauling, building) the essentials are: a fixed priority list of "job givers", a numeric need-vs-work comparison, a handful of hand-written Job state machines (Toil lists), reservations, and "fail the Job if its target vanished". A data-driven ThinkTree, per-Colonist work priority grids, opportunistic hauling, job queues and fine-grained interruption flags are refinements.

## RimWorld in detail

Most claims below are checked against the game's own Def XML (`Data/Core/Defs`, RimWorld **1.7.5028**, a local Steam install). The C# class and method names were checked to exist as strings in `Assembly-CSharp.dll`. What those methods do comes from the modding wiki and is marked where it is inferred.

### 1. ThinkTree: choosing the next Job

- A ThinkTree is a Def (`ThinkTreeDefs/Humanlike.xml`). Its root is a `ThinkNode_Priority`: it tries its children **in order** and the first one that returns a Job wins. Children are conditionals (`ThinkNode_ConditionalColonist`, `ThinkNode_ConditionalStarving`, ...), subtree references (`<treeDef>Downed</treeDef>`), tagger nodes, and leaf **JobGivers**.
- Top-to-bottom order of the humanlike tree (abridged, as in the file): lying-down handling → `Downed` → `BurningResponse` → critical mental states → escape threats → react to melee → non-critical mental states → **queued/forced Job** (`ThinkNode_QueuedJob`) → drafted orders (`JobGiver_Orders`) → lord (group) duties → prisoner logic → **colonist emergencies**: seek allowed area, seek safe temperature, **emergency work** (`JobGiver_Work` with `<emergency>true</emergency>`), **food only if starving** (`ThinkNode_ConditionalStarving` → `JobGiver_GetFood`) → misc (apparel, inventory) → **`MainColonistBehaviorCore`** subtree → idle joy → wander → `JobGiver_IdleError` (fallback).
- `MainColonistBehaviorCore` (`ThinkTreeDefs/SubTrees_Misc.xml`) is a `ThinkNode_PrioritySorter` over `JobGiver_GetFood`, `JobGiver_GetRest`, drug/joy/learning givers, and `JobGiver_Work`. A PrioritySorter does **not** use list order; it asks each child for a numeric `GetPriority(pawn)` and tries the highest first. A modding example shows a JobGiver overriding `GetPriority` and returning 0 to opt out ([rjw-genes JobGiver_GetLifeForce](https://gitdab.com/AblativeAbsolute/rjw-genes/src/commit/7220accf4acd9a9283279c7ea7d128702994f565/Source/Genes/Life_Force/JobGiver_GetLifeForce.cs)). The actual priority values of GetFood/GetRest/Work live in C# and were **not verified** here. From memory of decompiled source they depend on the Need's level and the Colonist's schedule slot; treat that as unconfirmed.
- Two extra hooks matter for design: a separate `HumanlikeConstant` tree (flee explosions, hostility response) runs alongside the main tree. `ThinkNode_SubtreesByTag` insertion points let mods add behaviour without editing the tree. Both are refinements for us.

### 2. Work: work types → WorkGivers → Job

- **Work types** are Defs (`WorkTypeDefs/WorkTypes.xml`), e.g. `Hauling` with `naturalPriority` 300. The player gives each Colonist a priority per work type. In manual mode that's 1–4; blank means "never". Ties are broken left to right, and *all* available work at one priority is done before the next priority ([RimWorld Wiki, Work](https://rimworldwiki.com/wiki/Work)).
- **WorkGivers** are Defs (`WorkGiverDefs/WorkGivers.xml`) that link a C# `giverClass` to a `workType` with a `priorityInType` (higher = tried first within the type). Some examples:
  - Construction: `ConstructDeliverResourcesToBlueprints` (60) → `ConstructDeliverResourcesToFrames` (70) → `ConstructFinishFrames` (80), plus `Deconstruct` (50), `Repair` (40).
  - Hauling: `HaulCorpses` (90), `HaulGeneral` (15).
  - Flags like `scanThings` / `scanCells` say whether the giver scans things or Tiles. `requiredCapacities` (Manipulation) gates who can do it.
- Building is therefore a **three-stage pipeline** driven by Designation-like objects on the Map. Placing a build Designation creates a *blueprint*. Hauling materials to it turns it into a *frame*, and constructing finishes the frame. Each stage is a separate Job picked up by a separate WorkGiver. That is the key idea for "build a wall here".
- Scanning WorkGivers derive from `WorkGiver_Scanner` with `PotentialWorkThingsGlobal` / `PotentialWorkCellsGlobal` (candidates), `HasJobOnThing` (cheap filter), `JobOnThing` (build the Job) and `ShouldSkip` (early out). All of these names exist in the assembly. The overall flow "WorkGiver = the toggleable abstract work that decides which Jobs to run" is described by modders ([Survival Tools Reborn dev notes](https://steamcommunity.com/workshop/filedetails/discussion/2017675890/2265815747948515129)). Candidate lists for hauling come from a maintained index (`ListerHaulables`), not a full Map scan.

### 3. Job, JobDriver, Toils: doing the Job

From the RimWorld Wiki's [Example Mending Job](https://rimworldwiki.com/wiki/Modding_Tutorials/Code_MendingJob):
- "RimWorld's handling of Pawn behavior is all done through Jobs, regardless of whether that Pawn is a player colonist, a wild animal, or a hostile mechanoid."
- A **JobDef** (XML) names its `driverClass` and a `reportString` (UI text, e.g. "hauling TargetA."). A **Job** is an instance with targets (`TargetIndex.A/B/C`).
- "A JobDriver breaks down the Job into what are called Toils. A Toil represents a singular element, or subtask, of a Job." `MakeNewToils()` yields them in order, e.g. `Toils_Goto.GotoThing(TargetIndex.A, PathEndMode.Touch)` then a custom Toil with `initAction` (runs once when the Toil starts) and `tickAction` (runs every Tick). Completing all Toils completes the Job. If the goto fails (target destroyed, unreachable), the Job is cancelled.
- Fail conditions are attached declaratively (`FailOnDespawnedNullOrForbidden` and friends exist in the assembly), so every Toil re-checks "is my target still valid?".

### 4. Reservations

- `TryMakePreToilReservations` runs before the first Toil and "is responsible for reserving Things that are about to be worked on". If it returns false, "the Job is aborted before it begins" ([Mending Job](https://rimworldwiki.com/wiki/Modding_Tutorials/Code_MendingJob)). Example: `return pawn.Reserve(job.GetTarget(TargetIndex.A).Thing, job);`.
- A per-Map `ReservationManager` holds the claims. WorkGivers check them while scanning, so a second Pawn never even considers a reserved target. Reservations are released when the Job ends.
- Tynan once floated reserving *groups* of Jobs for large colonies but preferred to spend effort on small-colony story mechanics (Ludeon forum, 2013, [summary via search](https://ludeon.com/forums/index.php?topic=1073.0)).

### 5. How Needs interrupt work

From the tree structure (verified) plus JobDef flags (verified), with the exact Tick logic inferred:
- **At Job boundaries (the normal path):** when a Job finishes, the Pawn re-runs its ThinkTree. Inside `MainColonistBehaviorCore` the PrioritySorter compares GetFood / GetRest against Work by numeric priority, so a hungry Colonist eats *after* its current haul. Most work Jobs are short (one haul, one stretch of construction), so this gives fast enough reactions. This is the main lesson.
- **Preemption (emergencies):** nodes above the main core (starving → `JobGiver_GetFood`, burning, mental breaks, threats, emergency work) can replace a running Job. `Pawn_JobTracker.CheckForJobOverride` exists for this, and JobDefs have `checkOverrideOnExpire` / `expiryInterval`. The interval and comparison rule (presumably "only switch if the new Job comes from a higher-priority node") were **not verified**.
- **Per-Job interruptibility flags** in JobDefs (counts in Core 1.7): `casualInterruptible=false` ×50 (e.g. `LayDown`: sleeping isn't casually interrupted), `suspendable=false` ×23 (e.g. `HaulToCell`), `playerInterruptible=false` ×3. `allowOpportunisticPrefix=true` ×127 lets a Pawn grab a nearby haul "on the way". All refinements.
- Player-forced Jobs go into a **job queue** (`ThinkNode_QueuedJob` sits high in the tree; `jobQueue` exists in the assembly).

## Other colony sims

### Dwarf Fortress (Tarn Adams, primary: [DF Talk #22 transcript](https://bay12games.com/media/df_talk_22_transcript.html), section "Job Priorities")
- Old model: "the jobs pick the dwarves … The job will just snatch up the first, nearest qualified dwarf to do the job, regardless of whatever jobs that dwarf might want to do". Tarn adds that there is "a kind of symmetric problem if dwarves pick jobs. They'll pick jobs that another dwarf might be better suited for."
- Planned fix: "a system that merges it all together and has a delay incorporated so that things can work themselves out" (a short matching window). Also a **"Do This Now"** priority that "will just snatch up the nearest dwarf that can do the job … They'll drop what they're doing".
- Explicit design stance: "We are trying to stay away from spreadsheets and numbers approaches … because that is unmanageable when the number of dwarves get high."

### Oxygen Not Included (Klei; source: [ONI wiki, Priority](https://oxygennotincluded.wiki.gg/wiki/Priority_Overlay), community-maintained)
- Two-level priority: per-Duplicant **per-category** priority (very high … very low, or disabled), then per-**errand** sub-priority 1–9 set on the building/item (default 5). Remaining ties go to a hidden built-in order, or to **proximity** if "Enable Proximity" is on.
- **Yellow Alert** ("for when even Sub-Priority 9 and Very High Priority is not done fast enough") ignores the schedule except bedtime, the ONI version of DF's "Do This Now".
- Internally Klei uses a Chore / precondition model (`Chore.Precondition.Context.DoPreconditions` appears in mod crash traces ([Rational Priority comments](https://steamcommunity.com/sharedfiles/filedetails/comments/2632758219))). No first-party write-up was found.

### Going Medieval (Foxy Voxel)
- No developer write-up found. Community guides describe a RimWorld-like grid: settlers take the highest-priority available job, and ties go left to right ([Jobs guide](https://dev.gamebanshee.com/going-medieval/guides/jobs-going-medieval)). Treat it as "RimWorld model", nothing new to learn.

### Comparison

| | Who picks? | Priority input | Emergency override |
|---|---|---|---|
| RimWorld | Pawn picks (ThinkTree → WorkGivers) | per-Colonist work-type grid + fixed per-WorkGiver order | tree nodes above the main core; queued/forced Jobs |
| Dwarf Fortress (old) | Job picks nearest qualified dwarf | labour on/off per dwarf | "Do This Now" (planned) |
| ONI | Dupe picks | per-Dupe category priority + per-errand 1–9 + proximity | Yellow Alert |
| Going Medieval | Settler picks | RimWorld-style grid | — |

## Essential vs refinement for the slice (hunger, rest, hauling, building)

**Essential**
1. **A fixed, ordered list of "job givers" per Pawn**, evaluated when the Pawn has no Job: emergency (starving → eat) first, then a **numeric comparison** between Needs and work (eat if hunger is low, sleep if rest is low, else work), then idle/wander. It can be hard-coded in Rust for now. This is RimWorld's root `ThinkNode_Priority` + `PrioritySorter`, collapsed.
2. **Work scanning:** a short ordered list of work givers (build-finish, deliver-materials, haul). Each one asks: candidates → filter (reachable, not reserved) → pick nearest → build a Job. Candidate lists come from indexes kept up to date (designations, haulables), not full Map scans.
3. **Job = a small state machine of Toils** (go to target → act for N Ticks → effect), advanced once per Tick, with a "target still valid?" check that fails the Job cleanly.
4. **Reservations:** claim targets before starting a Job, release on end or failure. Without them, three Pawns walk to the same item.
5. **Build pipeline as separate Jobs:** blueprint (from the Designation) → deliver materials → construct. It falls out naturally from 2 + 3.
6. **Needs re-checked at Job boundaries**, plus one cheap periodic override check (every N Ticks) so a starving Pawn drops work.

**Refinements (later)**
- ThinkTree as data (Defs) with subtrees and mod insertion tags. Per-Colonist work-type priority grid (1–4) and schedules. Per-Job interruptibility flags. Opportunistic hauling "on the way". Player-forced Job queue. Constant-tree reactions (flee). Group/lord duties. ONI-style per-errand sub-priority, DF-style global matching with a delay. Scaling tricks (reserve groups of Jobs).

## Rust notes for the learner

- RimWorld uses class hierarchies (`ThinkNode` → `JobGiver_GetFood`, `JobDriver` → `JobDriver_HaulToCell`). In Rust, a **closed set** (eat, sleep, haul, build) is most naturally an `enum Job { Haul { item, dest }, Build { site }, ... }` plus a `match` in a `tick_job` function. That's like a Java sealed interface with a switch over records. Use a trait (≈ interface) only once Jobs must come from Defs or mods.
- A JobDriver's "list of Toils" can be a `step: u8` field inside each enum variant. That avoids C#-style `IEnumerable<Toil>` closures, which fight the borrow checker.
- Reservations: `HashMap<TargetId, PawnId>` owned by the simulation, not by the Pawn. Pass `&mut Sim` into systems instead of having Pawns hold references to each other.
- Determinism (map Notes): iterate Pawns in id order, break "nearest" ties by id, avoid `HashMap` iteration order in decisions (use `BTreeMap` or sorted `Vec`s), and run override checks on fixed Tick intervals.

## Gaps / unverified

- Exact `GetPriority` values for GetFood / GetRest / Work, and the `CheckForJobOverride` cadence and rule. These need decompiling `Assembly-CSharp.dll` (ILSpy/dnSpy, per the [wiki decompiling guide](https://mail.rimworldwiki.com/wiki/Modding_Tutorials/Decompiling_source_code)). That wasn't done, to avoid installing tooling.
- No first-party Klei or Foxy Voxel write-up on Chore/Job selection was found. Tynan's GDC 2017 talk ([GDC Vault](https://gdcvault.com/play/1024686/-RimWorld-Contrarian-Ridiculous-and)) is about design philosophy, not Pawn AI.
