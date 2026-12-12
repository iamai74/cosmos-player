# Implementation plan

## Purpose and status

This plan turns the normative architecture into incremental implementation work. It is a sequencing document, not a second architecture specification.

**Starting point:** minimal Rust workspace/scaffold. Do not assume that `Player`, `Engine`, operation handles, backend abstractions, schedulers, source preparation, or media playback are already implemented.

**Completion rule:** a stage is complete only when its production code, tests, and acceptance evidence exist. A design section or test blueprint alone does not close an implementation stage.

## Governing documents

- [`../Agents.md`](../Agents.md) — agent workflow and repository rules.
- [`Architecture/CosmosPlayer_Architecture_and_API.md`](Architecture/CosmosPlayer_Architecture_and_API.md) — normative contracts and detailed C0–C7 specifications.
- [`Development.md`](Development.md) — development workflow.
- [`TestingStrategy.md`](TestingStrategy.md) — verification requirements.

## Dependency order

The approved implementation order is:

**C0 → C1 → C2 → C3 → C4 → C6 → C5 → C7**

C6 precedes C5 because the first real native dispatch must already pass through the process-wide native scheduler and its physical-call/resource gates. Do not move C5 ahead of C6.

## Stage overview

| Stage | Scope | Main deliverable | Exit evidence |
|---|---|---|---|
| C0 | Production-core skeleton and ownership boundaries | Real private core module layout and `Player`/`Engine` boundary | Compiles; public/private boundary review |
| C1 | Player lifecycle and control executor | `Player` construction, admission gate, serial control executor, shutdown/drop semantics | Deterministic FIFO, reentrancy, shutdown/admission race tests |
| C2 | Operations and completion | `OperationId`, `OperationHandle`, completion cell and terminal outcomes | Exactly-once, multi-waiter, repeat-await and cancellation-safety tests |
| C3 | Source lifecycle | Source/session identity, preparation ownership, generations, commit arbitration | Controlled preparation tests, stale completion and Last Load Wins tests |
| C4 | Backend boundary | Private backend trait/factory, backend instance ownership, call leases and release boundary | Recording fake backend and physical-completion/teardown tests |
| C6 | Native scheduler and resource domains | Process-wide worker scheduler, gates, canonical domain registry and leases | FIFO/capacity/gate/domain lifecycle and ABA tests |
| C5 | First real preparation vertical slice | Player → Engine → factory → Apple system backend → scheduler → prepare → commit | One proven local-audio fixture on a declared Apple target |
| C7 | Command-domain orchestration | Playback intent, seek/track/settings command domains, recovery and full orchestration | Required GT and PC suites, traceability, conformance report |

## Detailed stages

### C0 — Production core foundation

**Implement**

- Replace scaffold-only structure with the smallest coherent production core layout.
- Establish the public `Player` facade and private `Engine` ownership boundary.
- Define the minimum internal types and ownership relationships needed by C1.
- Keep public exports limited to the approved API surface.
- Preserve workspace lint policy.

**Do not implement yet**

- A speculative full test harness.
- A real decoder/backend integration.
- Unapproved public executor/backend traits.
- Extra crates or abstractions without a concrete slice requiring them.

**Acceptance**

- The crate compiles with the intended visibility boundaries.
- `Player` is the public entry point; `Engine` and internal machinery remain private.
- No unrelated dependency or unsafe-code introduction.
- Module paths and ownership are documented in code.

### C1 — Player lifecycle and control executor

**Implement**

- `Player` construction and validated configuration boundary.
- One serial, non-reentrant control executor per Player.
- Atomic admission relative to terminal shutdown.
- Shutdown ordering behind already admitted messages.
- Post-shutdown command rejection.
- Drop ownership and non-blocking cleanup initiation.

**Acceptance**

- FIFO and non-reentrancy are deterministic and tested.
- Concurrent shutdown/admission races have explicit expected outcomes.
- Commands admitted before shutdown are handled according to the specification.
- Commands after shutdown are rejected without creating an operation handle or queue message where specified.
- `Player: Send + Sync` is compile-time verified.

### C2 — Operation completion model

**Implement**

- UUID v4 `OperationId`.
- Shared completion cell and cloneable handle semantics as specified.
- Exactly-once immutable terminal result.
- Repeatable async `wait()` and multiple concurrent waiters.
- Cancellation-safe waiter registration and lost-wakeup protection.
- Separation between logical commit arbitration and terminal result publication.

**Acceptance**

- Completion is exactly once under races.
- Multiple waiters observe the same terminal result.
- Repeated waits return the stored result.
- Coalesced public calls retain independent operation IDs/completion cells where required.
- Dropping a waiter does not cancel shared work.

### C3 — Source lifecycle and preparation ownership

**Implement**

- `CurrentSource` / `PreparedSource` distinction.
- Source session identity and preparation/recovery generations.
- `set_source` admission, replacement, coalescing, and reuse semantics.
- Commit predicate and stale success/failure handling.
- State-aware stop and recovery behavior.
- Controlled preparation fake for deterministic tests.

**Acceptance**

- Last Load Wins is enforced.
- Identical source behavior differs correctly by player state.
- Stale preparation completions cannot overwrite current state or leak resources.
- Handles receive the specified independent outcomes.
- Stop/recovery behavior matches normative sections.

### C4 — Backend boundary and native call ownership

**Implement**

- Narrow private `MediaBackend` boundary and factory.
- Backend instance identity and ownership.
- Capability preflight before unsupported operations.
- Physical native-call lease model.
- Per-instance mutation serialization.
- Release/cleanup after call quiescence.
- Recording fake backend with controllable physical completion.

**Acceptance**

- Backend details do not leak through the public API.
- Conflicting mutations do not overlap physically.
- Teardown closes admission and waits for outstanding call leases.
- Logical cancellation does not release a physical call lease prematurely.
- Failure paths preserve cleanup ownership.

### C6 — Process-wide native scheduler and resource domains

**Implement**

- Process-wide native worker scheduler with configured parallel-call limit.
- Global strict FIFO and bounded waiting queue per the specification.
- Atomic reservation of per-instance gates, canonical domain gates, and worker capacity.
- Shared/exclusive/teardown access classification.
- Platform resource registry and provider-owned canonical domain descriptors.
- Owner leases, call leases, last-owner teardown, quarantine, and incarnation IDs.
- Test probes only where the production scheduler/domain registry now provides a real seam.

**Acceptance**

- No unsafe bypass of FIFO or head-of-line rules.
- No worker slot or partial gate is held while waiting for another required resource.
- Cross-adapter aliases/overlaps share a conservative gate or fail preflight.
- Unknown resource scopes fail closed.
- Teardown is exactly once; uncertain teardown remains quarantined.
- Stale completions and duplicate releases cannot affect a new domain incarnation.

### C5 — First real source-preparation vertical slice

**Implement**

- One real Apple System backend path.
- Factory selection and capability preflight.
- Native preparation dispatched through C6 scheduler.
- Completion marshalled back to control executor for commit.
- One empirically verified local-audio fixture on a declared Apple platform/architecture.
- Typed failure mapping and cleanup for stale/cancelled preparation.

**Important constraint**

The architecture specification does not authorize guessing a container, codec, or framework based only on platform assumptions. Run a focused platform spike, select one proven fixture/backend combination, and update the capability evidence before advertising support.

**Acceptance**

- End-to-end path works through the public `Player` API.
- Native dispatch uses C6; no bypass path exists.
- Preparation and cleanup are safe under replacement/shutdown.
- The exact platform/backend/fixture tuple and test evidence are recorded.
- HTTP/HLS, bundled fallback, and playback orchestration remain out of scope unless separately scheduled.

### C7 — Public command-domain orchestration

**Implement**

- Playback intent ownership and command-domain admission.
- `play`, `pause`, `stop`, `seek`, `select_track`, volume, and playback-rate orchestration.
- Independent Last-Wins domains and FIFO among still-current deferred commands.
- Recovery/retry coordination and shared-work behavior.
- State/property/event publication and ordering.
- Integration with C0–C6 lifecycle, operations, backend and scheduler.

**Acceptance**

- Required command semantics and generation transitions conform to the normative specification.
- Run the specified GT and PC scenario inventories, including both directed orders where required.
- Produce assertion-level traceability from scenario/assertion to a test or an explicit production-code assertion.
- Do not declare OQ-04 implementation-closed until production conformance evidence is complete.

## After the core stages

The following work should be scheduled as explicit follow-up slices, using the open-question register rather than assumptions:

- HTTP progressive source transport, redirects, retries, compression, cancellation, and per-Player HTTP scheduler.
- HLS playlist/segment loading and source-header inheritance.
- Bundled backend fallback and backend/platform/format/capability conformance.
- Metadata and artwork extraction/normalization.
- Audio output-device lifecycle.
- Local-file mutation/error behavior.
- Formal MVP readiness matrix, public examples, and platform CI coverage.

Do not let unrelated open questions block the first coherent production-core slices. Conversely, do not claim MVP readiness while required questions or conformance gates remain unresolved.

## Progress tracking

For each stage, record:

- Status: `Not started`, `In progress`, `Blocked`, or `Done`.
- PR/commit reference.
- Production modules/files added.
- Tests and architecture scenario IDs covered.
- Exact commands and platform environments tested.
- Known gaps and follow-up work.

A stage may be marked `Done` only when its acceptance evidence is attached or linked.
