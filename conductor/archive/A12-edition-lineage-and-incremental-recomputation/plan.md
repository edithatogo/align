# A12 — Edition lineage and selective recomputation

Gate: Optional capability. Prerequisites: A03, A04, A07. Requirements: M13, S04, S07, C02.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Temporal contract

- [x] **A12.01 — Specify temporal and lineage semantics.**
  Deliver: Represent effective versus known-at time, supersession, splits/merges, scoped withdrawal and uncertainty; retain immutable snapshots.
  Verify: R02(lineage_contracts): late evidence and edition changes do not retroactively rewrite the earlier known-at view.

- [x] **A12.02 — Define the recomputation oracle.**
  Deliver: Use full deterministic replay for source/model/configuration/rights changes and enumerate dependent assertions.
  Verify: R02(lineage_contracts): permutations, duplicates, conflicts, cycles and retractions have explicit outcomes.

## Phase 2: Implementation and bounded optimisation

- [x] **A12.03 — Implement edition difference and impact reports.**
  Deliver: Report added/removed/changed requirements and affected accepted/proposed assertions with provenance.
  Verify: R03: unchanged assertions remain unchanged; changed authority or evidence cannot retain stale acceptance.

- [x] **A12.04 — Measure before introducing incremental tooling.**
  Deliver: Benchmark full replay and simple content-hash memoisation; compare Salsa or existing shared incremental code only if a declared latency target fails.
  Verify: R07/R11: cache keys include source, methods, model, configuration and rights; absent need means no new dependency.

- [x] **A12.05 — Prove incremental/full equivalence.**
  Deliver: Replay each edit sequence through both paths, including invalidation, interrupted updates and recovery.
  Verify: R02(incremental_parity): every resulting snapshot agrees with full replay; stale cache and retracted source negative controls fail correctly.

- [x] **A12.06 — Expose changes as review candidates.**
  Deliver: Emit versioned change notifications and migration explanations, never automatic institutional or scientific promotion.
  Verify: R08/R10: consumers can disable incremental state and rebuild from canonical snapshots.

## Phase 3: Independent review and reception

- [x] **A12.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A12.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [lineage](../../../docs/lineage.md). Immutable snapshots, full replay, change impact, bounded disposable caching, and two matched uninstrumented full-vs-cached benchmark runs are recorded in [2026-12-22-a20-a12-benchmark-observation.json](../../reviews/2026-12-22-a20-a12-benchmark-observation.json). `Salsa` remains deferred. Received on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
