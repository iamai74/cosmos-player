# Development guide

This document describes the repository workflow. It does not redefine the public API or architecture; those contracts live in [`Architecture/CosmosPlayer_Architecture_and_API.md`](Architecture/CosmosPlayer_Architecture_and_API.md).

## Prerequisites

- Rust stable toolchain.
- Rust components declared by `rust-toolchain.toml` (currently `rustfmt`, `clippy`, and `rust-analyzer`).
- Git.
- Platform-native development tools only when working on a platform backend (for Apple targets, the relevant Apple SDK and Xcode toolchain are required).

Use the repository's toolchain file rather than installing an unrelated Rust version.

## Initial checkout

```bash
git clone https://github.com/iamai74/cosmos-player.git
cd cosmos-player
rustup show
cargo metadata --no-deps --format-version 1
```

Do not assume that a successful workspace metadata query means the media engine is implemented.

## Baseline checks

Run these from the repository root:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Run the narrowest relevant test while iterating, then run all applicable workspace checks before submitting a change. If a command is not applicable because a feature, target, or module does not exist yet, record that fact; do not silently omit a failing check.

For platform-specific work, also record the exact target triple, SDK/toolchain version, backend, media fixture, and device/simulator environment used.

## Implementation workflow

For each non-trivial task:

1. Read `Agents.md`.
2. Read the relevant normative architecture sections and decision identifiers.
3. Inspect the current implementation and all affected callers.
4. Identify the smallest coherent implementation slice and its dependencies.
5. State the observable behavior and tests that will prove it.
6. Implement without changing unrelated contracts or modules.
7. Add/update tests at the same time as the implementation.
8. Run formatting, tests, lints, and any relevant platform checks.
9. Review the diff for accidental public API changes, unsafe code, dependency creep, and unrelated edits.
10. Report changed files, behavior, test evidence, and known limitations.

## Dependency policy

Before introducing a dependency, document:

- The concrete requirement it satisfies.
- Why the standard library or an existing dependency is insufficient.
- Platform and target support.
- Maintenance and licensing considerations.
- Binary-size and build implications.
- Whether it affects public API, runtime choice, or architecture.

Do not select an async runtime, decoder, media framework, or platform binding merely because it is popular. The choice must fit the architecture and the scoped implementation task.

## Rust design practices

- Keep `Player` as the public facade and `Engine` private.
- Keep internal executor, scheduler, backend, generation, and native-resource types private.
- Make ownership and cancellation boundaries explicit.
- Avoid blocking work on the per-Player control executor.
- Do not hold locks across blocking/native work or arbitrary awaits.
- Prefer narrow traits at real boundaries over broad abstractions created only for tests.
- Do not add `unsafe`; the workspace policy denies it. Any proposed change requires explicit approval and a documented safety argument.
- Preserve typed errors and error causes; do not flatten failures into strings.
- Keep secrets, credentials, private paths, and unapproved diagnostics out of public errors and logs.

## Documentation changes

- Public API or behavioral changes require an approved architecture amendment first.
- Implementation progress belongs in code, tests, PR descriptions, and `ImplementationPlan.md`.
- Keep `README.md` concise and user-facing.
- Keep agent workflow in `Agents.md`; do not duplicate it in every document.
- Never describe a planned capability as supported until the relevant conformance evidence exists.
