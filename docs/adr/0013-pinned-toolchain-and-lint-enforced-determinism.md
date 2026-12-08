# Pinned toolchain and lint-enforced determinism

The compiler version and the determinism rules of ADR 0003 are enforced by tooling, not by memory. A `rust-toolchain.toml` at the root pins the exact toolchain (`channel = "1.100.1"`, components `rustfmt` and `clippy`), and the workspace `Cargo.toml` states `rust-version = "1.100"`. The pin is bumped deliberately, in its own commit, which also fixes whatever new clippy warnings the bump brings.

## Lints

- One `[workspace.lints]` table, inherited by every crate (`[lints] workspace = true`).
- `unsafe_code = "forbid"` for the whole workspace. `bytemuck` covers the GPU byte casts; a crate that truly needs `unsafe` lifts the ban in its own `Cargo.toml` with a comment saying why.
- Clippy's default set at `warn`. `clippy::pedantic` stays off; single pedantic lints may be switched on one by one when they prove useful.
- A root `clippy.toml` turns the `sim` rules of ADR 0003 into lint errors:
  - `disallowed-types`: `std::collections::HashMap`, `std::collections::HashSet`.
  - `disallowed-methods`: `std::time::Instant::now`, `std::time::SystemTime::now`, and any OS-seeded randomness.
- `clippy.toml` applies to the whole workspace, so `render` and `app` (which may use `HashMap` and wall-clock time) opt out with a crate-level `#![allow(clippy::disallowed_types, clippy::disallowed_methods)]`. `sim` never does.
- CI runs `cargo clippy --all-targets -- -D warnings`, so warnings are quiet while typing and errors at the gate.

## Considered options

- **Floating `stable` channel:** every `rustup update` silently changes the compiler, its lints and possibly float codegen; a test that passed yesterday can fail with no code change.
- **Determinism rules as documentation only:** a `HashMap` iterated in `sim` produces bugs that show up only as a rare lockstep mismatch (ADR 0012). Catching it at compile time costs one config file.
- **`clippy::pedantic` on:** too noisy for someone learning the language; it buries the useful warnings.

## Consequences

- A fresh clone builds with the same compiler on any machine; rustup installs the pinned version automatically.
- Adding a new forbidden API to `sim` means adding a line to `clippy.toml`, next to the rule in ADR 0003.
- Toolchain bumps are visible in history as `build: bump toolchain to …` commits.
