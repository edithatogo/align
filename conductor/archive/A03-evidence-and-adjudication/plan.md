# A03 — Evidence integrity and bounded dispositions

Gate: Core. Prerequisites: A02. Requirements: M09, M10, M11, M13, M25.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Evidence semantics

- [x] **A03.01 — Specify evidence before gate flags.**
  Deliver: Define source/span integrity, applicable edition, claim scope, trusted reviewer identity, uncertainty and calibration applicability. Inspect shared evidence-gate semantics first.
  Verify: R02(evidence_contracts): unverifiable evidence cannot be turned into trusted gate flags; a digest alone establishes no claim truth.

- [x] **A03.02 — Specify state transitions and review ownership.**
  Deliver: Separate proposal, needs-review, abstention, reviewed documentary assertion, withdrawal and supersession; record who/what supplied each decision.
  Verify: R02(disposition_contracts): a model, retrieval score or imported graph path cannot authorize scientific, institutional, publication or repository actions.

## Phase 2: Reuse and implementation

- [x] **A03.03 — Integrate the shared disposition kernel.**
  Deliver: Use a pinned existing evidence-gate adapter where meanings match; retain its exhaustive truth table and explanations. Resolve its unpublished distribution boundary in A19.
  Verify: R02(disposition_contracts): compare all 256 input combinations and ordered reason semantics with the pinned provider; Align-specific validation has independent negatives.

- [x] **A03.04 — Bind assertions to their actual premises.**
  Deliver: Store alternative evidence sets, contradiction/ambiguity and assertion-to-span links; expose why a mapping is partial or unresolved.
  Verify: R02(evidence_contracts): swapped actors, wrong editions, unsupported premises and misleading citations remain unresolved or rejected.

- [x] **A03.05 — Implement invalidation and replay.**
  Deliver: Invalidate affected decisions after source, method, configuration or model changes; retain previous immutable decisions and require new review.
  Verify: R02(evidence_retraction): deletion, stale evidence, reordered alternatives and repeated replay have the declared deterministic outcome.

- [x] **A03.06 — Qualify explanation and failure behavior.**
  Deliver: Exercise multi-cause failures, veto precedence, unknown state and bounded errors with redacted diagnostics.
  Verify: R04/R05: critical veto paths have positive/negative controls and mutation sensitivity; diagnostic output contains no raw restricted source.

## Phase 3: Independent review and reception

- [x] **A03.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A03.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Recorded implementation evidence — 20 December 2026

The checked implementation tasks are supported by the [source-bound local core qualification](../../reviews/2026-12-20-core-local-qualification.json), [bounded guard mutation record](../../reviews/2026-12-20-core-mutation-sensitivity.json), and [reference workload record](../../reviews/2026-12-20-core-benchmark.json), together with the linked implementation contracts. These records identify the exact pre-integration core source; native source identities remain unchanged while the compatible A16 harness is integrated. Those implementation observations preceded the independently verified candidate and receiving evidence now recorded below. Selected retained-consumer acceptance and later maturity gates remain separately owned.

A03.06 is limited to the eight predeclared guard faults, all detected at runtime after successful compilation. It is not a global mutation score or full A16 fuzz/mutation qualification.

## Received scope — 20 December 2026

The [core receiving record](../../reviews/2026-12-20-core-reception.json) binds the independently reviewed candidate, ordinary protected integration, exact receiving commit, native and Python results, complete source/artifact checks, and actual provider processing. This track is fulfilled at its named foundation/core gate. The original failed attempts and narrower historical observations remain retained. Requirements shared with later hardening, distribution, scientific, consumer or operating tracks retain those later acceptance gates.
