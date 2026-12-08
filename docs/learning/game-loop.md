# The game loop: fixed Ticks, a variable frame rate

Decision record: [ADR 0003](../adr/0003-deterministic-fixed-tick-simulation.md).

## Two clocks that don't agree

A game has two rhythms:

- **Frames**: how often the screen is redrawn. This depends on the monitor (60 Hz, 144 Hz), on vsync, and on how busy the machine is. It varies.
- **Ticks**: how often the simulation advances. We fix this at 60 per game-second, always.

A beginner's loop ties them together: "each frame, update the world by `dt` seconds, then draw". That makes the simulation's results depend on the frame rate: a Pawn on a 144 Hz monitor would take different steps than one on a 60 Hz monitor. It also breaks determinism and makes the simulation hard to test.

Instead, the simulation only ever moves in whole Ticks, and the app decides how many Ticks each frame owes.

## The accumulator

Think of it as a bank account of "simulation time we owe":

```text
each frame:
    elapsed = now - last_frame        // real time, std::time::Instant
    if not paused:
        debt += elapsed * speed       // 1×, 3× or 6×
    ticks_this_frame = 0
    while debt >= TICK_DURATION and ticks_this_frame < MAX_TICKS_PER_FRAME:
        sim.step()
        debt -= TICK_DURATION
        ticks_this_frame += 1
    if ticks_this_frame == MAX_TICKS_PER_FRAME:
        debt = 0                      // give up on the backlog
    render(&sim)
```

At 1× on a 60 Hz screen, this usually runs one Tick per frame. At 6×, about six. When paused, none, but the window keeps redrawing and Player actions still apply.

In Java you might write this with `System.nanoTime()` and `long`s. In Rust, `Instant::now()` gives an opaque timestamp, and subtracting two of them gives a `Duration`, a type that can't be confused with a plain number. Most of the loop is arithmetic on `Duration`.

## The spiral of death

Suppose one Tick takes longer to compute than the real time it represents. Each frame then adds more debt than it pays off, the next frame tries to catch up by running even more Ticks, and the game freezes. That's the **spiral of death**. The cap (`MAX_TICKS_PER_FRAME`) together with dropping leftover debt means the game runs slower than requested instead of locking up.

## Why there's no interpolation

Many engines draw a blend of the last two simulation states so that motion looks smooth between Ticks. We draw only the latest state: at 60 Ticks per second, the steps are already finer than the eye notices. Interpolation can be added later as an exercise.

## Why `step()` has no `dt`

The simulation doesn't know about seconds, pausing or speed: it only knows "one more Tick". The same calls to `step()` in the same order always produce the same world. That's what lets a test run 10,000 Ticks in milliseconds and assert the outcome, and what lets a seed plus a list of Player actions replay a whole game.
