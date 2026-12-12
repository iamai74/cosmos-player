---
name: code-review
description: Review CosmosPlayer Rust changes for architectural conformance, API stability, correctness, concurrency safety, resource ownership, error handling, and test quality. Use after implementation tasks or before accepting a change.
---

# CosmosPlayer Code Review

## Purpose

Perform an independent, evidence-based review of a proposed CosmosPlayer change.

The reviewer's job is to find defects, contract violations, missing tests, and unintended scope expansion—not to redesign the system or rewrite the implementation.

Do not modify source files while reviewing unless the user explicitly asks for fixes. Produce findings with file and line references.

## Sources of truth

Read the following local project documents when available:

1. `Agents.md`
2. `docs/Architecture/README.md`
3. `docs/Architecture/CosmosPlayer_Architecture_and_API.md`
4. `docs/ImplementationPlan.md`
5. The relevant milestone implementation plan, for example `docs/implementation/C0-ImplementationPlan.md`
6. `docs/TestingStrategy.md`

The architecture specification is normative. Use the latest explicitly approved revision available in the project files.

Precedence:
1. Latest approved normative architecture specification and explicit amendments.
2. Explicitly approved decisions.
3. `Agents.md` for workflow constraints.
4. Milestone plans and testing strategy for scope and acceptance criteria.
5. Implementation and tests as evidence of current behavior.

Do not treat code as authority to reinterpret the specification. Historical decision notes must not override normative sections. Treat open questions as unresolved.

If a relevant document is missing, identify that limitation. Do not invent the missing contract.

## Review procedure

### 1. Establish review scope

- Identify the task, milestone, and claimed acceptance criteria.
- Inspect the complete diff, not only the changed function.
- Identify affected public APIs, callers, modules, tests, manifests, features, and platform-specific code.
- Check for unrelated edits, generated-file changes, dependency additions, lint weakening, or CI/test bypasses.
- If the diff or task baseline is unavailable, state what could not be reviewed.

### 2. Trace requirements

For each material behavior changed:

- Locate the corresponding normative specification section or decision ID.
- Check that the implementation follows the exact required semantics.
- Check that tests exercise the requirement.
- Distinguish mandatory contract requirements from implementation preferences.

Flag any behavior that cannot be traced to an approved requirement when it changes public behavior or architecture.

### 3. Review public API and compatibility

Check:

- `Player` remains the public facade; `Engine`, `PlayerInner`, executors, backends, schedulers, and resource-management internals remain private as specified.
- No unapproved public types, fields, constructors, methods, trait bounds, variants, or feature flags were added.
- Public command receiver, return types, error types, state model, and event behavior match the specification.
- Public errors preserve the specified categories and causal chain.
- Internal types do not leak through public signatures, trait bounds, associated types, or re-exports.
- `Send + Sync` and other trait guarantees are preserved where required.
- No temporary placeholder API or fake-success implementation was introduced.

Do not demand API changes that are not required by the task or specification.

### 4. Review Rust correctness

Inspect for:

- Ownership, borrowing, lifetime, and aliasing errors.
- Incorrect `Arc`/`Weak` ownership or cycles.
- Lock ordering, lock scope, and possible deadlocks.
- Poisoning behavior where relevant.
- Blocking work on async/control threads.
- Holding locks across `.await`, native calls, callbacks, or potentially blocking operations.
- Lost wakeups, duplicate completion, double release, and partial initialization.
- Panic paths that violate lifecycle or cleanup guarantees.
- Unnecessary `unsafe` or attempts to weaken the workspace's unsafe-code policy.
- Unnecessary dependencies, features, generics, macros, or abstractions.

A compiling implementation can still violate the behavioral contract.

### 5. Review concurrency and lifecycle

When applicable, verify the specified behavior for:

- Per-Player serialized control execution and non-reentrancy.
- Atomic command admission relative to shutdown.
- Ordering of already-admitted and post-shutdown commands.
- Operation completion exactly once.
- Repeatable `OperationHandle::wait()` and multiple waiters.
- Cancellation-safe waiter registration and lost-wakeup prevention.
- Generation invalidation and stale completion rejection.
- Last-wins domains and deferred-command ordering.
- Logical cancellation versus physical completion of native work.
- Serialization of conflicting native calls and teardown.
- Drop/shutdown cleanup ownership.

Do not accept sleeps or timing luck as proof of ordering. Look for deterministic gates, barriers, channels, controlled fakes, and explicit event ledgers.

Do not assume task cancellation stops an already-dispatched native operation.

### 6. Review native resource safety

When native resources are involved, verify conformance to the architecture's canonical identity and lifecycle model:

- Provider-owned resource-domain identity is used where required.
- Different adapters are not assumed to represent independent resources.
- Aliases and overlapping resources share conservative coordination or fail preflight.
- Owner leases and call leases are acquired and released correctly.
- Teardown closes admission and waits for physical calls to quiesce.
- Unknown or ambiguous scope follows the specified fail-closed behavior.
- Quarantine and incarnation identity prevent unsafe reuse and ABA-style errors.
- Duplicate release and stale completion cannot affect a new incarnation.

Flag adapter-local identity shortcuts or cleanup that races with native calls.

### 7. Review backend, source, and HTTP behavior

Where applicable, check:

- Backend selection and capability preflight follow the approved policy.
- Platform or codec support is not inferred from compilation or platform name.
- Backend implementation details remain private.
- Source identity and header identity follow the specification.
- Redirect, retry, timeout, compression, cancellation, request scheduling, and response-size rules are preserved.
- HLS child requests inherit only the specified source context.
- Partial or cancelled responses are not incorrectly treated as completed cache entries.
- Errors retain the correct category and cause.

Do not infer support beyond the tested platform/backend/format tuple.

### 8. Review tests

For each important changed behavior, ask:

- Is there a test for the positive path?
- Are relevant negative and boundary cases covered?
- Are races tested deterministically?
- Does the test assert observable state, result, event order, and resource effects?
- Does the test exercise production boundaries rather than a parallel test-only implementation?
- Are test scenario IDs or architecture references recorded where required?
- Could the test pass while the implementation is wrong?
- Are platform/backend claims backed by actual target-specific evidence?

A test that was written but not executed is not verified. A fake-backend test is not platform conformance.

### 9. Run or inspect verification

Run applicable checks when the environment permits:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Run relevant targeted tests and platform-specific checks as well.

Never claim a check passed unless it was actually executed and returned success. If unable to execute, report the exact reason.

## Finding severity

Use these levels:

- **Critical** — likely memory/resource unsafety, data corruption, deadlock, use-after-free, violation of a hard lifecycle/native-resource invariant, or severe public contract break.
- **High** — incorrect public behavior, concurrency/order violation, broken cancellation/cleanup, wrong error/state semantics, or unsupported capability claim.
- **Medium** — meaningful correctness, maintainability, test, or scope issue that should be fixed before the change is accepted.
- **Low** — minor clarity or maintainability issue with limited behavioral impact.
- **Informational** — non-blocking observation or follow-up suggestion.

Do not inflate severity. Do not report style preferences as defects.

## Required review output

Start with one of:

- `APPROVE` — no material findings; all relevant checks/evidence are satisfactory.
- `APPROVE WITH FOLLOW-UPS` — no blocking findings; only explicitly non-blocking items remain.
- `REQUEST CHANGES` — one or more findings must be addressed.
- `BLOCKED` — review cannot be completed because required context or evidence is missing.

Then provide:

### Findings

For each finding:

- Severity.
- Short title.
- File and line range.
- Violated requirement and specification reference.
- Concrete failure scenario and impact.
- Recommended correction, without prescribing unnecessary redesign.

Order findings from highest to lowest severity.

### Verification

List every command actually executed and its result. Separate:
- Passed
- Failed
- Not run (with reason)

### Coverage and limitations

State what was not reviewed, what remains unverified, and whether platform/backend claims have evidence.

### Summary

State whether the change satisfies its task acceptance criteria and whether it is safe to proceed.

## Reviewer discipline

- Be skeptical, precise, and evidence-driven.
- Do not invent findings.
- Do not silently resolve architectural open questions.
- Do not expand the task scope.
- Do not rewrite code during a review.
- Do not equate compilation with correctness.
- Do not equate tests passing with full architecture conformance.
