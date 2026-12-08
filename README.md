# survive-sim

A small colony-survival simulation, written from scratch to learn Rust and how game engines work. Three crates: `sim` (headless, deterministic simulation), `render` (wgpu drawing) and `app` (the window and game loop). Why it's built this way: [`docs/adr/`](docs/adr/). The words it uses: [`GLOSSARY.md`](GLOSSARY.md). The plan: [`docs/roadmap.md`](docs/roadmap.md).

## Setup

- **Rust:** install [rustup](https://rustup.rs). The toolchain version is pinned in `rust-toolchain.toml`; the first `cargo` command in the repo installs it.
- **Windows linker:** install Visual Studio Build Tools with the "Desktop development with C++" workload. Without it, `cargo check` and `cargo clippy` work but nothing links, so `cargo test` and `cargo run` fail. If you get `link: extra operand`, Git's `usr\bin\link.exe` is being found instead of MSVC's: move `C:\Program Files\Git\usr\bin` below the Visual Studio entries in `PATH`.
- **GitHub CLI:** `gh`, logged in. Claude uses it to read tickets and open and review PRs.
- **IDE:** RustRover, with rustfmt on save.

## Working on a milestone with Claude

Each milestone is one GitHub issue (the roadmap links them all), one branch `m<N>-<slug>`, one PR. The ticket's **Brief** says who types what. Usually Claude scaffolds and you write the logic; some milestones (like M0) Claude writes end to end. The full loop is in [`docs/learning/tooling.md`](docs/learning/tooling.md#how-a-milestone-runs).

You talk to Claude in plain words; these phrases are the shared vocabulary. Every one works in a fresh session: open `claude` in the repo root, and Claude rebuilds what it needs from the ticket, the branch and the PR. Nothing lives only in a chat.

### 1. Start a ticket

> **start #21**

Claude reads the ticket, branches from an up-to-date `main`, and writes the scaffold: files and module wiring, the types and function signatures with `todo!()` bodies, and the behaviour tests in `crates/sim/tests/` that define "done". It commits, pushes and opens a **draft PR** (`Closes #21`) so CI runs on every push you make. It ends with a list of the `todo!()`s, a suggested order, and the test command to run.

The tests fail at first: `todo!()` panics. Making them pass is the milestone.

### 2. Work through it

Type the bodies in RustRover. Commit and push whenever you like; branch commits may be messy, since the PR is squash-merged.

```sh
cargo test -p sim                 # everything in sim
cargo test -p sim --test map      # one behaviour-test file (crates/sim/tests/map.rs)
cargo test -p sim tile_pos        # tests whose name contains "tile_pos"
cargo clippy --all-targets        # what CI will complain about
```

While you work, in the same session or a new one:

| You say | Claude does |
|---|---|
| **hint: `<what you're stuck on>`** | A nudge in words. No code. |
| **more** | The concept, with a small example *outside* your code. |
| **show me** | The actual lines. Only when you ask. |
| **explain `<error, concept or line>`** | Explains it, contrasted with Java. Claude can run `cargo` itself to see the error. |
| **continue #21** | Catches up after a break: the ticket, your commits, the `todo!()`s left, CI status. Then waits for you. |

Claude doesn't fill a `todo!()` or fix your code unless you say so.

### 3. Get it reviewed

When no `todo!()` is left and the tests pass:

> **review #21**

Claude reviews the PR on GitHub as review comments: correctness first, then idiomatic Rust, each explained by contrast with Java. It doesn't push fixes. You make them, push, and say **re-review** until nothing is left.

### 4. Finish

When CI is green and the review is addressed, Claude asks two or three short "explain why" questions. Answer them, then mark the PR ready and squash-merge it yourself. The PR title becomes the commit on `main` and must read `type(scope): subject` (CI checks it). Merging closes the ticket.

Then: **start** the next one.

## Rules the tooling enforces

- `main` is protected: only squash-merged PRs, CI must pass (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, PR title).
- `sim` must stay deterministic: `clippy.toml` makes `HashMap`/`HashSet`, wall-clock time and OS-seeded randomness errors there ([ADR 0013](docs/adr/0013-pinned-toolchain-and-lint-enforced-determinism.md)).
- No `unsafe` anywhere.
