# Testing strategy

This document defines how implementation claims are verified. It does not change the normative behavior in [`Architecture/CosmosPlayer_Architecture_and_API.md`](Architecture/CosmosPlayer_Architecture_and_API.md).

## Core principle

Tests must prove externally observable behavior and the relevant internal safety invariants. A test passing is evidence only for the scenarios and configurations it actually exercises.

Do not claim full OQ-04, backend, platform, format, or MVP conformance from a small set of happy-path tests.

## Test layers

### 1. Unit tests

Use unit tests for deterministic, local logic:

- Configuration validation and defaults.
- Source/header validation and identity helpers.
- State transition and command-admission decisions.
- Generation and commit predicates.
- Error classification and safe formatting.
- Capability snapshot construction and revision handling.
- Retry/status classification and parsing of approved diagnostics.

Unit tests should not require real media devices, network access, or platform frameworks unless the test is explicitly platform-gated.

### 2. Control-plane and lifecycle tests

Verify:

- Serial control-executor ordering and non-reentrant behavior.
- Atomic command admission relative to shutdown.
- Drop/shutdown ownership and asynchronous cleanup.
- Exactly-once terminal operation outcomes.
- Repeatable `OperationHandle::wait()` with multiple waiters.
- Cancellation-safe waiter registration and no lost wakeups.
- Stale completion rejection after source/generation replacement.
- Correct coalescing and independent handles where the specification requires it.

Use barriers, channels, controlled completion gates, and explicit acknowledgements. Do not use sleeps as the primary synchronization mechanism.

### 3. Backend contract tests

Use a controllable fake backend to verify the private backend boundary:

- Factory and capability preflight behavior.
- Backend instance identity and ownership.
- Physical completion of native calls before conflicting calls or teardown proceed.
- Mutation serialization and teardown admission closure.
- Resource cleanup after stale or cancelled work.
- Error mapping without leaking backend implementation types into the public API.

The fake must model physical completion separately from logical cancellation. Cancelling a Rust task does not prove that an already-dispatched native call has stopped.

### 4. Scheduler and native-resource tests

Add these tests alongside the real production scheduler and resource-domain registry—not as a speculative, standalone harness before those boundaries exist.

Verify:

- Global strict FIFO and configured worker capacity.
- Waiting queue capacity and head-of-line behavior.
- Atomic reservation of required gates and worker slots.
- No slot/gate retention while waiting for another required resource.
- Per-instance access classification.
- Canonical provider-owned resource identity across adapters.
- Alias/overlap handling and conservative fail-closed behavior.
- Owner leases, call leases, last-owner teardown, quarantine, and ABA protection.
- Stale completion and duplicate-release isolation across domain incarnations.

Unknown or ambiguous native resource scopes must fail closed as specified.

### 5. HTTP and source integration tests

Use deterministic local/mock servers and controlled response bodies. Cover:

- Redirect policy and source-header behavior.
- Retryable versus non-retryable status codes.
- `Retry-After` parsing and configured retry limits.
- Connect, attempt, and operation timeout scopes.
- Compression and post-decompression response-size limits.
- Cancellation during connect, headers, and body streaming.
- Per-Player FIFO request scheduling and concurrency limits.
- Partial/cancelled response exclusion from completed-object caches.
- HLS child-request header inheritance and relevant failure paths.

Tests must not depend on public internet availability.

### 6. Platform/backend conformance tests

A backend capability is supported only when evidence exists for the relevant tuple:

`platform × architecture × backend × container/format × capability`

Record at least:

- OS and version.
- Device/simulator and architecture.
- Rust target triple and native SDK/toolchain.
- Backend identity/version.
- Fixture identity and media properties.
- Expected and observed result.
- Test run identifier or CI artifact.

Do not generalize a result from one codec/container combination to an entire platform.

### 7. Public API examples and end-to-end tests

Examples and demo applications must use only the public `Player` API. They must not reach into private `Engine`, executor, scheduler, or backend types.

Use local fixtures for repeatable tests. Maintain a controlled catalogue of network streams separately; public URLs are not deterministic CI fixtures.

## Deterministic concurrency test rules

- Use explicit barriers/gates and acknowledgements.
- Make event order observable through a test ledger or recording fake.
- Inject stale callbacks deliberately after invalidation.
- Assert both operation terminal outcomes and state/backend effects.
- Test both directed orders for pairwise scenarios where required.
- Avoid arbitrary sleeps, timing races, and tests that pass merely because an operation eventually completes.

The architecture specification contains the GT and PC scenario inventories and assertion-level requirements. Use those IDs for traceability; do not invent replacement semantics.

## Build and CI gates

At minimum, run applicable repository checks:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Platform-specific conformance is an additional gate for changes that touch native backends or advertised capabilities.

## Test reporting

For each implementation slice or PR, report:

- Tests added/changed and their scenario IDs.
- Exact commands executed.
- Pass/fail/ignored counts.
- Target triple and platform environment where relevant.
- Tests not run and why.
- Coverage limitations and unresolved open questions.

A documented test blueprint is not a test run. A fake-backend test is not platform conformance. A compile-only result is not playback verification.
