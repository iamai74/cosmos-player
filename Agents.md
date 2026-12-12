# Agents.md

## Purpose

This file defines how AI coding agents must work in the CosmosPlayer repository.

CosmosPlayer is a Rust media playback library. Its priorities are a stable public API, deterministic lifecycle and concurrency behavior, explicit resource ownership, and reliable platform/backend boundaries.

Agents implement and verify approved work. They do not independently redesign the product or change accepted architectural decisions.

## 1. Repository baseline

The repository is intentionally at an early stage. Treat the checked-in code as scaffolding, not as evidence that an architectural choice has been made.

Current baseline:

- Cargo workspace at the repository root.
- Workspace member: `crates/cosmos-player`.
- Rust Edition 2024 and Cargo resolver 3.
- Stable Rust toolchain, with `rustfmt`, `clippy`, and `rust-analyzer` components.
- Workspace Rust and Clippy lints are configured in the root `Cargo.toml`.
- The crate currently has no declared dependencies or feature flags.

Do not infer design decisions from the starter `lib.rs`, its example function/tests, empty dependency sections, or the current directory layout. Remove or replace starter code only as part of an explicitly scoped task.

Do not invent additional workspace members, crates, CI workflows, platform targets, or directory conventions without a task or approved plan that calls for them.

## 2. Sources of truth

Use this precedence order:

1. The latest approved CosmosPlayer architecture and API specification at `docs/Architecture/CosmosPlayer_Architecture_and_API.md` (or a newer explicitly approved amendment).
2. Explicitly approved decisions and amendments to that specification.
3. This `Agents.md`, for agent workflow and repository rules.
4. The current implementation and tests, as evidence of what is implemented—not authority to override the specification.
5. Task descriptions and implementation plans, for the scope and sequencing of work.

### Architecture specification

The normative architecture and public API specification is checked in at:

`docs/Architecture/CosmosPlayer_Architecture_and_API.md`

Read the relevant normative sections before implementing behavior that they govern. The document is revision 119 (2026-12-11). Its normative sections take precedence over its historical decision log and open-question register.

If a task supplies a newer explicitly approved revision or amendment, use that revision and update the checked-in copy as a separately scoped documentation change. If the specification is unavailable in a task environment, do not reconstruct requirements from guesses or starter code.

When sources conflict, stop at the affected boundary and report the exact conflict and references. Do not silently choose an interpretation.

### Normative decisions and open questions

- Current normative sections of the architecture specification take precedence over historical discussion or decision logs.
- A decision explicitly marked as closed must not be reopened during implementation.
- Open Questions must be treated as unresolved only within their stated scope.
- Historical gaps must not be filled with invented answers.
- Do not turn an implementation preference into a public API or product contract without approval.

Do not duplicate the architecture specification in this file or in implementation documents. Reference its sections and decision identifiers instead.

## 3. Non-negotiable architectural constraints

The following summarizes established project direction. The authoritative specification remains the source for exact signatures and behavior.

### Public boundary

- `Player` is the public, black-box entry point.
- `Engine` is private implementation detail.
- `Player` must satisfy `Send + Sync`.
- Public commands use `&self`.
- Commands that start asynchronous work return `Result<OperationHandle, CommandError>` where specified.
- Internal engine, executor, and backend types must not leak into the public API.

Do not add public API surface merely to simplify internal implementation.

### State, lifecycle, and operations

Follow the specified public state model, transition rules, command acceptance rules, shutdown behavior, and event semantics.

The established public states are:

- `Idle`
- `Loading`
- `Ready`
- `Playing`
- `Paused`
- `Failed(PlayerError)`

Internal modes (including recovery) must not be exposed as additional public states unless the specification is explicitly amended.

Follow the specified `OperationId`, `OperationHandle`, repeatable `wait()`, completion/cancellation, and error semantics. Do not add handle cancellation or make operation completion depend on whether a caller awaits the handle.

### Concurrency

Concurrency behavior is part of the contract, not an implementation detail.

Preserve the specified control-executor model, worker execution, generation domains, last-wins rules, deferred-command ordering, cancellation/commit serialization, and native-call admission/serialization.

Do not replace these mechanisms with a simpler mutex, queue, or task-cancellation scheme unless conformance with the specification is demonstrated and the change is approved.

Concurrency-sensitive tests must verify observable outcomes and ordering, not merely that operations eventually finish.

### Native resource ownership

Follow the canonical resource-domain identity, registry, owner/call lease, admission, teardown, quarantine, and incarnation-identity rules in the architecture specification.

In particular:

- Different adapters do not automatically imply independent native resources.
- Do not invent adapter-local identities in place of canonical resource-domain identity.
- Do not bypass resource admission or teardown coordination.
- Do not reuse process-unique incarnation identifiers.
- Unknown or ambiguous resource scope must follow the specified fail-closed behavior.

### Backends and capabilities

Follow the approved backend selection, capability reporting, and fallback policy.

Do not infer format or capability support from compilation, platform names, or a successful smoke test. Record empirical support only when it has been verified for the relevant backend, platform, and format.

Do not introduce backend-specific types into the public API.

### Sources and HTTP

Follow the specified source identity and HTTP contracts, including header identity, redirects, retries, timeouts, compression, cancellation, request scheduling, response limits, and cache rules.

Do not simplify source identity to URL equality or introduce extra normalization/caching behavior without approval.

## 4. Decisions that are not yours to make

Unless an approved specification amendment or explicit user decision says otherwise, agents must not independently choose or change:

- Public API signatures, visibility, trait bounds, or error semantics.
- Public state/event behavior or command acceptance rules.
- Async runtime or executor architecture.
- Backend libraries, decoder integrations, or fallback policy.
- Codec/container support guarantees.
- Local-file semantics that remain an open question.
- Audio output device lifecycle behavior that remains an open question.
- Metadata extraction/normalization policy that remains an open question.
- Resource identity, ownership, lease, or teardown semantics.
- Dependency versions or features that materially constrain the architecture.

An agent may investigate alternatives and report trade-offs. Investigation is not approval to adopt one.

## 5. Rust implementation guidelines

- Prefer straightforward, idiomatic, maintainable Rust.
- Make ownership, lifetimes, synchronization, and error propagation explicit.
- Use `Arc` and synchronization primitives only where justified by the specified concurrency/ownership model.
- Avoid unnecessary generics, traits, macros, indirection, and premature optimization.
- Keep public API modules separate from private implementation modules.
- Avoid adding dependencies when existing dependencies or the standard library suffice.
- Do not add an async runtime, media framework, codec library, or platform binding until the relevant design/task authorizes it.
- Do not use `unsafe` to work around an abstraction or ownership problem. The workspace currently denies unsafe code; any change to that policy requires explicit approval and a documented safety design.

### Errors

Use the specified error types and classifications. Preserve error causes; do not replace typed errors with strings or silently discard failures. Follow the specification's requirements for public diagnostics, `Display`, `Debug`, source chains, and redaction.

### Async and blocking work

Do not perform blocking I/O or native work on the control executor. Follow the approved executor/worker model. Do not introduce nested runtimes or block while holding locks needed by other operations. Cancellation and shutdown must remain safe under concurrent activity.

### Dependencies

Before adding a dependency, report:

- Why it is needed and which task requires it.
- Whether existing dependencies or the standard library can provide the functionality.
- Platform/target support and maintenance status.
- Relevant licensing and binary-size implications.
- Whether it constrains public API or architecture.

Do not add a dependency solely because it is common in similar projects.

## 6. Repository workflow

For each task:

1. Read this file and the task description.
2. Locate and read the relevant architecture specification sections and decision identifiers.
3. Inspect the current files and tests that the task may affect.
4. Identify dependencies, scope boundaries, and unresolved questions.
5. Write a concise implementation plan before making non-trivial changes.
6. Implement only the approved scope.
7. Add or update tests for the behavior changed.
8. Run applicable checks.
9. Review the final diff for unrelated changes and accidental public API changes.
10. Report exactly what changed and what was verified.

### Scope discipline

- Do not perform opportunistic refactoring.
- Do not reformat unrelated files.
- Do not rename or reorganize unrelated modules.
- Do not remove or weaken tests to make a change pass.
- Do not modify CI gates or lint levels to hide failures.
- Do not edit generated files when their source/generator is available.
- Do not update architecture documents as a side effect of implementation. Propose specification amendments separately for approval.

If the task cannot be completed without expanding its scope, explain why and request a decision rather than silently expanding it.

## 7. Testing and verification

Tests are part of the implementation, not an optional follow-up.

Use the narrowest useful tests during development, then run the applicable workspace and platform checks before reporting completion.

The repository currently configures Rust and Clippy lints in the workspace manifest. The following are baseline checks when the workspace is in a state where they apply:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

If a command is not applicable or cannot run, state why. Do not claim it passed.

For concurrency-sensitive work:

- Prefer deterministic barriers, channels, and controlled test fixtures over sleeps or timing assumptions.
- Assert operation results, state/event order, generation behavior, stale-completion rejection, and relevant backend/resource call order.
- Use the scenario IDs and assertion-level traceability defined by the architecture specification.
- Do not claim full matrix coverage from a few happy-path tests.

A test written but not executed is unverified. A test passing on one target does not prove support on another target.

Every verification report must identify the command and its actual result. Include relevant warnings, failures, skipped tests, and unavailable platform checks.

## 8. Documentation

Update documentation when a change affects public API, module responsibilities, build/test procedures, supported platforms, backend behavior, configuration, or known limitations.

Documentation must distinguish:

- Specified behavior.
- Implemented behavior.
- Behavior actually verified on a target.

Never describe planned or unverified behavior as implemented and supported.

Keep normative architectural decisions in the architecture specification. Other documents should link to it rather than create competing copies.

## 9. Definition of Done

A task is complete only when all applicable items are satisfied:

- [ ] The implementation stays within the approved task scope.
- [ ] Relevant architecture requirements are met.
- [ ] No unapproved public API or behavioral change was introduced.
- [ ] Required tests were added or updated.
- [ ] Applicable tests and quality checks were actually executed.
- [ ] Failures, warnings, and platform limitations are reported.
- [ ] Relevant documentation was updated.
- [ ] The final diff contains no unrelated changes.
- [ ] Remaining limitations and unresolved decisions are explicit.

If any applicable condition is unmet, report the task as incomplete or partially complete.

## 10. Required final report

At the end of a task, provide:

1. **Result** — completed, partially completed, or blocked.
2. **Changes** — concise summary and changed file paths.
3. **Specification references** — relevant sections/decision IDs followed.
4. **Tests** — tests added/updated and commands actually executed.
5. **Verification** — pass/fail/blocked result for each check.
6. **Open items** — limitations, unresolved questions, and required decisions.

Do not claim success before tools or commands confirm it.

## 11. Architecture change protocol

If the specification is missing, contradictory, incomplete, or impossible to implement as written:

1. Stop at the affected boundary.
2. Identify the exact missing or conflicting requirement.
3. Cite the relevant specification sections/decision IDs, or state that the authoritative specification was unavailable.
4. Explain the implementation impact.
5. Present the smallest reasonable alternatives, if useful.
6. Wait for an explicit decision before changing the contract.

Do not mark an Open Question as resolved or amend an approved decision on your own.

## Working principle

**Preserve the approved contract. Make the smallest correct change. Prove it with tests. Report only what is verified.**
