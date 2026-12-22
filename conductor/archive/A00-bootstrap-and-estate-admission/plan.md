# A00 — Engineering foundation and estate adoption entry

Gate: Foundation. Prerequisites: none. Requirements: M01, M02, M03, M04, M16, M24.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Local foundation

- [x] **A00.01 — Reconcile the real candidate and scope.**
  Deliver: Record current main/head, PR 1, owned paths, public repository identity, present failures and source applicability in the candidate review; preserve this compatible branch.
  Verify: R00: central manifest validation accepts one integrator and the actual branch; no overlapping active reservation.

- [x] **A00.02 — Complete canonical Conductor context.**
  Deliver: Provide product, product-guidelines, tech-stack, requirements, design, workflow and each track index/spec/metadata/plan; validate the DAG and cross-references.
  Verify: R00: every declared context exists, all track IDs resolve, and the canonical cycle can produce a plan without executing a model.

- [x] **A00.03 — Pin and reconcile the standards baseline.**
  Deliver: Record the reviewed standards revision and exact shared validator identities in conductor/standards-lock.json; compare current managed files and preserve local additions.
  Verify: R00: altered producer bytes fail validation; the public plan records configured, verified and uncommissioned controls separately.

- [x] **A00.04 — Provide the initial native and plan checks.**
  Deliver: Make make verify invoke verification of the plan plus locked format/lint/tests/docs. Keep source-free Rust coverage explicitly inapplicable behind an exact-source bootstrap guard.
  Verify: R00/R01: real exits pass on the stated toolchain; adding executable source without replacing the coverage guard fails, never creates a fake coverage percentage.

- [x] **A00.05 — Apply unpublished-source dependency policy.**
  Deliver: Verify publish=false in every authored manifest, retain transitive advisory/license/source checks, and use the canonical unpublished-private licence rule. Record licence choice as an unresolved distribution decision.
  Verify: R05: dependency policy passes for the unpublished package; removal of publish=false cannot silently retain an authored-source exemption.

## Phase 2: Verification and adoption handoff

- [x] **A00.06 — Observe actual receiving jobs.**
  Deliver: Collect plan/native/dependency/privacy run and job results at the candidate SHA; distinguish PR merge-ref measurements from head measurements.
  Verify: R10: failures and skips are retained. An empty suite is bootstrap evidence only, never core functionality evidence.

- [x] **A00.07 — Open the canonical enrollment boundary.**
  Deliver: Maintain repository-standards issue 565 with registry and cumulative-profile scope, actual Align repository ID, ownership and blocked observations; assign execution to A18.
  Verify: R09: the central work item names profile generation, observed workflow IDs, provider processing and commissioning. Complete enrollment is not a foundation prerequisite.

## Phase 3: Independent review and reception

- [x] **A00.08 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A00.09 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Recorded implementation evidence — 20 December 2026

The checked implementation tasks are supported by the [source-bound local core qualification](../../reviews/2026-12-20-core-local-qualification.json), [bounded guard mutation record](../../reviews/2026-12-20-core-mutation-sensitivity.json), and [reference workload record](../../reviews/2026-12-20-core-benchmark.json), together with the linked implementation contracts. These records identify the exact pre-integration core source; native source identities remain unchanged while the compatible A16 harness is integrated. Those implementation observations preceded the independently verified candidate and receiving evidence now recorded below. Selected retained-consumer acceptance and later maturity gates remain separately owned.

A00.07 records the already-open [canonical enrollment boundary](https://github.com/edithatogo/repository-standards/issues/565); completion of enrollment, settings and controller commissioning belongs to A18. A00.04 removes the empty-source guard because real native tests and LLVM measurement now exist. Actual hosted dependency/privacy jobs and ordinary protected reception remain required.

## Hosted qualification — 20 December 2026

The [source-bound hosted evidence](../../reviews/2026-12-20-core-hosted-qualification.json) records the tested merge commit, complete suite inventories, unpublished-source dependency policy, privacy checks, retained LLVM/Python reports, and separately observed provider processing. The [control observation](../../reviews/2026-12-20-core-control-observation.json) records the real candidate and required-check enforcement. These observations support the execution tasks; exact final review and receiving outcomes are now recorded in the receiving evidence below.

## Received scope — 20 December 2026

The [core receiving record](../../reviews/2026-12-20-core-reception.json) binds the independently reviewed candidate, ordinary protected integration, exact receiving commit, native and Python results, complete source/artifact checks, and actual provider processing. This track is fulfilled at its named foundation/core gate. The original failed attempts and narrower historical observations remain retained. Requirements shared with later hardening, distribution, scientific, consumer or operating tracks retain those later acceptance gates.
