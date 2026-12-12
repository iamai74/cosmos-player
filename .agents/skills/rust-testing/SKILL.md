---
name: rust-testing
description: Design, implement, and execute deterministic Rust tests for CosmosPlayer. Use when adding tests, planning verification, debugging failures, or validating milestone acceptance criteria.
---

# CosmosPlayer Rust Testing

## Purpose

Create tests that provide reliable evidence that CosmosPlayer conforms to its approved architecture and API contracts.

Tests must verify observable behavior and the production boundaries that enforce it. Avoid speculative test frameworks, timing-dependent tests, and test-only implementations that bypass production logic.

This skill covers test planning and test implementation. It does not authorize changes to architecture or public behavior.

## Sources of truth

Read the relevant local documents:

1. `Agents.md`
2. `docs/Architecture/README.md`
3. `docs/Architecture/CosmosPlayer_Architecture_and_API.md`
4. `docs/TestingStrategy.md`
5. `docs/ImplementationPlan.md`
6. The relevant milestone plan and task acceptance criteria.

Use the latest explicitly approved normative architecture specification.

Treat historical notes as historical and open questions as unresolved. If test expectations are unclear, record the ambiguity instead of inventing expected behavior.

## Before writing tests

1. Identify the milestone and exact behavior being implemented.
2. Find the normative requirement and any scenario/assertion identifiers.
3. Inspect the production implementation and existing tests.
4. Identify the real production boundary that should be exercised.
5. Define the expected observable outcomes before writing the test.
6. Determine whether the test is unit, integration, concurrency, contract, or platform conformance.
7. Confirm that the required behavior belongs to the current milestone.

Do not write tests for future-stage behavior unless explicitly requested.

## Test design principles

### Determinism first

Prefer:

- Explicit barriers and latches.
- Channels and acknowledgements.
- Controlled completion gates.
- Recording fakes with an ordered event ledger.
- Injected clocks or deterministic time abstractions where justified.
- Explicitly controlled response bodies and local mock servers.

Avoid:

- `sleep()` as the primary synchronization mechanism.
- Tests that depend on scheduler luck.
- Public internet dependencies.
- Real audio devices in ordinary unit tests.
- Unbounded retry loops.
- Assertions that only check that a task eventually completed.

A timeout may be used as a test safety bound, but it must not be the mechanism that creates the ordering being tested.

### Test the production boundary

A fake may replace an external dependency (for example, a backend or HTTP server), but it must pass through the same production scheduler, registry, lifecycle, or orchestration boundary being tested.

Do not build a second implementation solely for tests.

### Assert effects, not implementation trivia

Prefer assertions on:

- Public state and command results.
- Operation terminal outcomes.
- Event ordering and multiplicity.
- Calls admitted or rejected.
- Native/backend call start and physical completion.
- Resource ownership and release order.
- Requests sent and response handling.
- Cache eligibility and externally visible results.

Avoid asserting private data layout unless it is a necessary invariant and no stable observable assertion exists.

## Test layers

### 1. Unit tests

Use for deterministic local logic:

- Configuration defaults, validation, and boundaries.
- Source/header identity helpers.
- State and command-admission decisions.
- Generation and commit predicates.
- Error classification and source chains.
- Retry/status classification.
- Capability snapshot construction.
- Parsing and normalization rules that are already specified.

Keep tests fast and independent of network and native frameworks.

### 2. Public API and compile-time contract tests

Verify:

- Only approved public items are exported.
- Internal implementation types cannot be named through the public API.
- Public trait guarantees such as `Send + Sync` hold where specified.
- Public constructors and methods expose the required signatures.
- Error types and variants remain distinct.
- Public examples compile using only the public facade.

Use compile-fail tooling only when it provides clear value and is approved as a dependency. Do not add a compile-test dependency casually; first assess whether a small compile-time assertion or integration test is sufficient.

### 3. Player lifecycle and control-executor tests

When C1 is implemented, test:

- FIFO ordering.
- Non-reentrant control execution.
- Atomic admission versus shutdown.
- Commands admitted before shutdown.
- Rejection after shutdown.
- Drop-triggered cleanup initiation and completion ownership.
- No command message or operation handle created for rejected work where prohibited.

Use deterministic synchronization primitives. Test concurrent race outcomes explicitly.

### 4. Operation tests

When C2 is implemented, test:

- Unique UUID v4 operation identity.
- Exactly-once terminal completion.
- Multiple concurrent waiters.
- Repeated `wait()` calls.
- Cancellation-safe waiter registration.
- No lost wakeups.
- Dropping a waiter does not cancel shared work.
- Independent handles for coalesced public calls where required.

### 5. Source lifecycle and generation tests

When C3 is implemented, test:

- Source replacement and same-source semantics by player state.
- Last Load Wins.
- Stale success and failure completion rejection.
- Generation invalidation.
- Commit arbitration.
- Correct operation outcomes for replaced or cancelled preparation.
- Stop and recovery behavior as specified.

Use a controllable preparation fake that can complete in deliberately chosen orders.

### 6. Backend contract tests

When C4 is implemented, use a recording fake backend to test:

- Factory and capability preflight.
- Backend instance identity and ownership.
- Per-instance mutation serialization.
- Physical native-call completion.
- Call lease acquisition/release.
- Teardown admission closure.
- Cleanup after stale or cancelled work.
- Correct mapping of backend failures.

The fake must distinguish logical cancellation from physical native-call completion.

### 7. Native scheduler and resource-domain tests

When C6 is implemented, test against the actual production scheduler and registry.

Cover:

- Global strict FIFO.
- Configured worker capacity.
- Bounded waiting queue and specified overflow behavior.
- Head-of-line behavior.
- Atomic reservation of worker slots and all required gates.
- No partial gate/slot retention while waiting for another resource.
- Shared/exclusive/teardown access classification.
- Per-instance serialization.
- Canonical provider-owned resource identity across adapters.
- Alias and overlap handling.
- Unknown/ambiguous resource scope failing closed.
- Owner and call lease lifecycle.
- Last-owner teardown.
- Quarantine after uncertain teardown.
- Incarnation identity and ABA protection.
- Stale completion and duplicate release isolation.

Do not implement a standalone scheduler model in tests and mistake it for production verification.

### 8. HTTP and source integration tests

When transport work is implemented, use deterministic local/mock servers.

Cover the specified behavior for:

- Redirects and source-header identity.
- Retryable and non-retryable responses.
- Retry limits and `Retry-After`.
- Connect, read, and overall timeout scopes.
- Compression and post-decompression response-size limits.
- Cancellation during connection, headers, and body streaming.
- Per-Player FIFO request scheduling and concurrency limits.
- HLS child-request header inheritance.
- Partial/cancelled response exclusion from completed caches.

Never make the standard test suite depend on third-party streaming URLs.

### 9. Platform and backend conformance

A capability claim must be verified for the concrete tuple:

`platform × OS version × architecture × backend × container/format × capability`

Record:

- Device or simulator.
- OS version.
- Rust target triple.
- SDK/native toolchain.
- Backend and version.
- Fixture identifier and media properties.
- Expected and observed behavior.
- Test command and result.

Do not infer codec/container support from a platform label, framework availability, or compilation success.

## C0-specific testing guidance

For C0, keep tests limited to the public type/API foundation.

Depending on the normative C0 requirements, cover:

- `PlayerConfig::default()`.
- Every specified configuration validation rule.
- Boundary values and invalid values.
- Correct error categories and separation.
- `OperationId` UUID v4 properties.
- Public visibility and exports.
- Applicable `Send + Sync` compile-time assertions.
- Removal of scaffold-only template behavior.

Do not test Player lifecycle, command execution, source preparation, backend dispatch, or playback in C0. Those belong to later stages.

## Test organization

Follow the existing crate conventions where they exist. Prefer:

- Unit tests close to the module for private local logic.
- Integration tests under the crate's `tests/` directory for public API contracts.
- Explicitly named fixtures and helpers.
- Small focused test modules organized by behavior.

Do not create a large test-support framework before at least two real tests need shared infrastructure.

Keep test-only helpers out of the public API. Use `cfg(test)` or integration-test support modules as appropriate.

## Dependencies and tools

Prefer the Rust standard library and existing project dependencies.

Before adding a test dependency, explain:

- Which testing requirement it solves.
- Why built-in test support is insufficient.
- Maintenance and licensing implications.
- Whether it affects compile time or target compatibility.

Do not introduce async runtimes, property-testing frameworks, compile-fail frameworks, mocking frameworks, or coverage tools without a concrete need and approval.

## Commands

Run checks from the workspace root, as applicable:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

During development, run the narrowest relevant test first. Before completing a task, run the full applicable workspace checks.

For targeted tests, use the crate/test filters appropriate to the current workspace. Do not invent a command result.

If a platform-specific target is required, state the exact target and whether the necessary SDK/device/simulator is available.

## Failure investigation

When a test fails:

1. Reproduce it with the narrowest command.
2. Capture the complete failure and relevant logs.
3. Determine whether the failure is in production code, the test, the environment, or an existing unrelated defect.
4. Do not weaken or delete an assertion merely to make the suite pass.
5. Do not add arbitrary sleeps or retries to hide a race.
6. If the test expectation conflicts with the normative specification, stop and report the conflict.
7. After a fix, rerun the focused test and all relevant broader checks.

## Required test report

For every task, report:

- Tests added or changed.
- Requirement and scenario IDs covered.
- Exact commands executed.
- Actual pass/fail/ignored counts.
- Platform and target details where relevant.
- Tests not run and why.
- Remaining coverage gaps.

Use these labels accurately:

- **Implemented** — test code exists.
- **Executed** — test command was run.
- **Passed** — test command completed successfully.
- **Platform verified** — behavior was exercised on the stated platform/backend/fixture tuple.
- **Not verified** — evidence is missing or incomplete.

Never describe a test as passed if it was only written or compiled.

## Completion criteria

Testing work is complete only when:

- Tests cover the task's acceptance criteria.
- Relevant negative and boundary cases are included.
- Concurrency tests are deterministic where applicable.
- Tests exercise production boundaries.
- Applicable formatting, test, and lint commands have been executed.
- Unavailable platform checks and coverage gaps are reported.
- No architecture contract was silently changed.
