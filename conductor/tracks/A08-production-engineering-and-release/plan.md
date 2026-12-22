# A08 — Production candidate integration and release decision

Gate: Release candidate. Prerequisites: A07, A16, A17, A19, A20, A21. Requirements: M04, M13, M14, M16, M17, M18, M19, M20, M21, M22.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Candidate scope and integration

- [x] **A08.01 — Freeze the supported candidate surface.**
  Deliver: List APIs, schemas, features, runtimes/platforms and consumer use cases in docs/release-readiness.md. Exclude unadmitted experiments explicitly.
  Verify: R10: every included capability maps to completed acceptance; deferred optional work is not advertised as implemented.

- [ ] **A08.02 — Integrate independent hardening evidence.**
  Deliver: Reconcile A16 assurance, A17 security, A19 distribution, A20 reliability and A21 documentation receipts against the same candidate and dependency lock.
  Verify: R01/R10: changed shared fixtures, CI, dependencies or interfaces trigger applicable full requalification.

- [ ] **A08.03 — Rehearse clean installation and migration.**
  Deliver: Build/install the actual packaged artifact in a clean supported consumer; exercise documented examples, import/export and upgrade/rollback.
  Verify: R08/R13: installed artifact hashes match the candidate package; editable source success alone is insufficient.

## Phase 2: Reception and release decision

- [x] **A08.04 — Reconcile blockers and scope-specific authority.**
  Deliver: Retain licence/name/publication, external provider, scientific and optional-feature decisions separately; no score or generated receipt closes them.
  Verify: R10: engineering RC readiness is distinguishable from registry publication, operational maturity and scientific validity.

- [ ] **A08.05 — Verify final candidate and receiving revision.**
  Deliver: Capture independent review, ordinary protected checks and actual receiving-main outcomes with raw evidence digests.
  Verify: R10: no stale head, skipped required check, missing receipt or unrelated green workflow is accepted.

- [ ] **A08.06 — Decide the distribution transaction for the candidate.**
  Deliver: Use A19 build/provenance and the existing release mechanism. Record the authorised tag/package/registry/install evidence when published, or an explicit publication deferral with owner/revisit condition. The latter can close the release-candidate decision while the actual publication transaction stays open.
  Verify: R13: prepare and validate before the release decision; no credential, new spend or automatic publication is introduced.

## Phase 3: Independent review and reception

- [ ] **A08.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A08.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [release-readiness](../../../docs/release-readiness.md), [distribution](../../../docs/distribution.md). Actual registry packaging is blocked on the unpublished shared Git dependency and owner licence/name decision. Same-candidate hardening and installed consumer evidence remain required. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
