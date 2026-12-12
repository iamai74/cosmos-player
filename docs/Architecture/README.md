# Architecture documentation

## Normative source

[`CosmosPlayer_Architecture_and_API.md`](CosmosPlayer_Architecture_and_API.md) is the normative architecture and public API specification.

- Revision: **119**
- Last specification update recorded in the document: **2026-12-11**
- Scope: product direction, public API, player state and lifecycle, command semantics, operations, events, errors, source identity, HTTP behavior, backend boundaries, concurrency, native resource ownership, and test specifications.

When documents disagree, use this precedence:

1. The latest explicitly approved normative architecture specification.
2. Explicitly approved amendments to that specification.
3. `Agents.md` for agent workflow and repository rules.
4. Development, testing, and implementation documents for process and sequencing.
5. Current code and tests as evidence of implementation—not as authority to silently change the contract.

## How to read the specification

- Sections **1–13** contain normative architecture and API contracts.
- Section **14** summarizes maturity and remaining questions.
- Section **15** is the historical decision log; it is not an alternative normative specification.
- Section **16** is the register of genuinely open questions.
- Section **17** records reconciliation and implementation/test blueprint updates through revision 119.

A historical note must not override a normative section merely because it appears later in the document. If a conflict is found, stop at that boundary and request an explicit resolution.

## Open questions

Open questions are not implementation permission. In particular, do not invent answers for unresolved backend/platform/format capability coverage, local-file mutation behavior, audio-output-device lifecycle, metadata normalization boundaries, diagnostics integration, or MVP readiness criteria.

OQ-04 contains extensive design and test specifications. Its existence does not prove implementation conformance. Design closure and implementation closure are separate claims.

## Updating this document set

A change to a normative contract requires an explicit decision and an update to the normative specification. Update supporting documents only after the normative change is approved. Keep implementation progress and test evidence in `ImplementationPlan.md` or the relevant task/PR—not in the normative specification's historical log unless the specification itself is being amended.
