# Tooling and the daily workflow

Decision record: [ADR 0013](../adr/0013-pinned-toolchain-and-lint-enforced-determinism.md) (toolchain pin, lints). Related: [the game loop](game-loop.md) (the determinism rules the lints enforce), [testing](testing.md) (what `cargo test` runs).

## The toolchain, pinned

In Java you pick a JDK per project with `toolchains.xml`, `.sdkmanrc` or the Gradle toolchain block. Rust's equivalent is a `rust-toolchain.toml` at the repo root:

```toml
[toolchain]
channel = "1.100.1"
components = ["rustfmt", "clippy"]
```

`rustup` reads it whenever you run `cargo` inside the repo and installs that exact version if it's missing. Without it, `rustup update` would swap the compiler under you, and with it the lints and possibly the generated float code. We bump the pin on purpose, in its own commit, and fix any new clippy warnings in that commit.

## rustfmt: formatting is not a topic

`rustfmt` is like google-java-format with no options: the whole Rust ecosystem uses its defaults, so we have no `rustfmt.toml`. RustRover runs it on save; CI checks it with `cargo fmt --check`.

## Clippy: the compiler's opinionated colleague

Clippy is Rust's SpotBugs plus Checkstyle, shipped with the toolchain. It knows hundreds of patterns ("this `match` could be `if let`", "this `clone()` is unnecessary"). Read its messages; they're one of the best ways to learn idiomatic Rust.

Lints are configured once in the workspace `Cargo.toml` and inherited by every crate:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
# default set, at warn level
```

`forbid` is stronger than `deny`: code can't switch it back off with an `#[allow]`. There's no `unsafe` in Java because the JVM does the checking; in Rust `unsafe` lets you tell the compiler "trust me", and we never need to.

### Lints that keep the game deterministic

[The game loop](game-loop.md) explains why `sim` must not iterate a `HashMap` or read the clock: either would make the same seed play out differently. Instead of remembering that, a `clippy.toml` at the root lists the forbidden types and methods, and clippy reports any use as an error. `render` and `app` are allowed to use them and say so with one `#![allow(...)]` line at the top of their `lib.rs`/`main.rs`.

## Build profiles

A **profile** is a set of compiler settings, a bit like a Maven profile that only changes how the compiler optimises. `cargo build` uses `dev` (fast compile, slow code, full debug info); `cargo build --release` uses `release` (slow compile, fast code).

Debug builds of `wgpu`, `image` decoding or A\* can be ten or more times slower than optimised ones. So we optimise **dependencies** in dev builds and leave our own crates unoptimised, so RustRover's debugger can still show every local variable:

```toml
[profile.dev.package."*"]
opt-level = 3
```

Dependencies compile once and are cached, so this costs only the first build. The soak test runs in release mode: `cargo test --release`.

## The gate: CI on every pull request

Nothing stops you from committing locally; half-finished commits on a branch are fine. GitHub Actions runs on every pull request and every push to `main`, on Linux:

1. `cargo fmt --check`
2. `cargo clippy --all-targets -- -D warnings` (`-D warnings` turns warnings into errors; `--all-targets` includes tests)
3. `cargo test`

Your Windows machine covers Windows; the Linux runner catches anything that only builds on Windows. The renderer's tests need no GPU, so they run there too. `main` is protected: a pull request merges only when CI is green.

## Branches, PRs and conventional commits

Each milestone gets a branch named `m<N>-<slug>` (e.g. `m3-pathfinding`) and one pull request. PRs are **squash-merged**: the whole branch becomes one commit on `main`, and its message is the PR title. So branch commits may be messy, but the PR title must follow [Conventional Commits](https://www.conventionalcommits.org/), which a CI check enforces:

```
type(scope): subject
feat(sim): add A* pathfinding with travel-time costs
```

- **Types:** `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `ci`, `perf`, `build`.
- **Scopes (optional):** `sim`, `render`, `app`, `defs`, `adr`, `learning`.

`git log --oneline main` then reads like a list of milestones.

## How a milestone runs

1. **Brief.** The milestone ticket says what you'll build, the concepts behind it, and what's different from Java.
2. **Scaffold.** Claude creates the files, module wiring and boilerplate, the type and function signatures with `todo!()` bodies, and the behaviour tests that define "done". `todo!()` compiles but panics when reached, like `throw new UnsupportedOperationException()`.
3. **You type the bodies:** the core logic and anything that teaches Rust. Add unit tests where you like.
4. **Hints in steps** when you're stuck: first a nudge in words, then the concept with a small example outside the code, and only if you ask, the actual lines.
5. **Review** on the PR: correctness first, then idiomatic Rust, each point explained by contrast with Java. You make the fixes.
6. **Done** when CI is green, the review is addressed, and you can answer two or three "explain why" questions about what you built.
