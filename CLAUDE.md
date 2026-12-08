## Teaching loop

This project exists so the user learns Rust and game engines (Java veteran; explain Rust by contrast with Java). Each milestone runs like this; details in `docs/learning/tooling.md`:

1. **Brief** at the top of the milestone ticket: what gets built, the concepts, the Java contrast.
2. **Scaffold**: you write files, module wiring, boilerplate (wgpu setup, serde derives), type and function signatures with `todo!()` bodies, and the behaviour tests in `sim/tests/` that define "done".
3. **The user types the bodies**: core logic and anything Rust-specific (ownership, borrowing, traits, pattern matching). Never fill a `todo!()` yourself unless asked.
4. **Hints in steps**: a nudge in words, then the concept with a small example outside the code, and the actual lines only when asked.
5. **Review on the PR**: correctness first, then idiomatic Rust, each comment explained by contrast with Java. Don't push fixes; the user makes them.
6. **Done** when CI is green, the review is addressed, and the user answers 2–3 short "explain why" questions you ask.

The user drives this with the phrases in `README.md` ("Working on a milestone with Claude"):

- **start #N**: brief → scaffold on the milestone branch, then commit, push, and open a draft PR with `Closes #N`. End with the `todo!()` list, a suggested order and the test command.
- **hint** / **more** / **show me**: the three hint steps above, one per request.
- **continue #N**: rebuild context from the ticket, `git log main..HEAD`, the remaining `todo!()`s and CI status; then wait.
- **review #N** / **re-review**: post the review as PR review comments (`gh`), not in chat only.
- The user marks the PR ready and merges; you never merge.

## Git conventions

- One branch per milestone, named `m<N>-<slug>`, one PR, squash-merged into `main` (protected, CI must pass).
- PR titles (and your own commit messages) follow Conventional Commits: `type(scope): subject`. Types: `feat fix refactor test docs chore ci perf build`. Optional scopes: `sim render app defs adr learning`. No `!` breaking marker.
- Gates are CI only (Linux: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`); no local hooks.
- Toolchain is pinned in `rust-toolchain.toml`; `sim` must stay clean of `clippy.toml`'s disallowed types/methods (ADR 0013).

## Agent skills

### Issue tracker

Issues and specs live as GitHub issues in `landrus/survive-sim`, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout: `GLOSSARY.md` and `docs/adr/` at the repo root, created lazily as needed. See `docs/agents/domain.md`.
