# AGENTS.md

## Hard rules
- Never commit secrets, tokens, keys, passwords or `.env` contents. Credentials live in environment variables or a secret store.
- Ask before irreversible or external actions: force-push, history rewrite, `reset --hard`, deleting branches or data, releases, publishing, destructive migrations, CI or repository settings, production calls.
- Do not change license, compatibility guarantees, published public API or major dependency versions as part of another task.

## Workflow
1. **Read** the project's configs, nearby code, tests and docs.
2. **Find the gate** — the project's documented check, test and format commands. Do not invent them.
3. **Plan** at most five steps and list the paths you expect to change.
4. **Clarify** always ask - never guess.
5. **Implement** the smallest correct change.
6. **Verify** with the project's gate and read the real output.
7. **Report** changed paths, why, verification, risks and open questions.


## Index
- Keep context small: read the files the task needs, not the whole repository, exploiting information from `Cargo.toml` or `lib.rs`/`main.rs` to understand which crates are affected by the task.
- Short description for each crate must be provided in workspace `Cargo.toml`. Read it to understand project structure and keep it up to date.
- Short description for each module must be provided in crate's `lib.rs` or `main.rs`. No glob exports (except in tests), each export has a comment-description. Read it to understand crate structure and keep it up to date.

## Git
- Keep credentials out of the repository and its history.
- Write commit subjects as Conventional Commits.
- Keep one logical change per commit.
- Keep every commit buildable and green.
- Name branches <type>/<short-kebab-description>.
- Never bypass hooks with --no-verify.
- Treat every remote hub as an optional mirror.
- Require the local gate, never remote checks.

## Rust
- Keep configuration files at repository root
- Do not reformat code outside the task's change. Use `cargo.fmt`.
- Inherit version, edition, rust-version and lints from the workspace.
- Reference dependencies only through workspace.dependencies.
- Keep each crate small, single-purpose and loosely coupled.
- Keep `lib.rs` to module declarations and re-exports. `lib.rs` must contain only exports and comment-descriptions.
- Each `lib.rs` and `mains.rs` doc must be `#![doc = include_str!("../README.md")]`.
- Keep main.rs to wiring and I/O.
- Push invariants into types where the language allows; validate at boundaries; do not swallow errors.
- Keep lints as warnings and deny them at the gate.
- Suppress a lint with #[expect] and a reason.
- Do not unwrap outside tests.
- Make every expect state why the call cannot fail.
- Do not panic in a function that returns Result.
- Do not use glob imports outside tests.
- Log from libraries and print only at the binary edge.
- Replace bool parameters with an enum or two methods.
- Use thiserror in libraries and anyhow at the binary edge.

### API
- Crates must have "flat" API. All internal modules must be hidden and `lib.rs` must reexport eveyrthing.
- Do not reexport items from different crates.
- Do not define module-level functions. Put every function in an `impl` block of a type that owns the behavior.

## Docs
- Update the docs in the same change as the behavior.
- Document errors, panics and safety in dedicated sections.
- Keep doc examples compiled and tested.
- Keep documentation loosely coupled and next to the code it describes.
- Explain each thing once and link to it.
- Comments explain why, not what.

## Tests
- Keep unit tests in a cfg(test) module next to the code.
- Put integration tests in the crate's tests/ directory.
- Name tests after the behavior and condition they check.
- Check one behavior per test.
- Keep tests free of network, clock and environment.
- Add a regression test for every fixed bug.
- Keep test fixtures in the repository.
- Do not widen the public API for tests.
- Give every assertion a message.
