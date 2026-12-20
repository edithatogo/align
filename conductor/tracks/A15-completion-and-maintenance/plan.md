# A15 — Maturity acceptance and continuing maintenance

Gate: Mature supported release. Prerequisites: A13, A18, A22. Requirements: M01, M02, M03, M04, M13, M14, M16, M21, M23, M24, M27, M28.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Closure audit

- [ ] **A15.01 — Reconcile requirements and applicability.**
  Deliver: Map every applicable Must and selected Should to actual artifact, test/observation and exact revision; record optional deferrals with owner/revisit trigger.
  Verify: R00/R10: no unchecked applicable Must is silently waived; research success and inapplicable platform controls are not maturity prerequisites.

- [ ] **A15.02 — Verify current operating capability.**
  Deliver: Re-observe canonical enrollment, stable checks/rulesets, dependency handling, issue/alert intake, provider receipts, bounded controller and backup/rollback from A18/A22.
  Verify: R09/R14: installed/configured/executed/verified/operational are distinct; missing native/scoped runtime evidence leaves automation maturity open.

- [ ] **A15.03 — Verify supported releases and consumers.**
  Deliver: Check package identifiers, supported versions/MSRV/platforms, documentation, security/support owner and two-domain upgrades.
  Verify: R13/R14: artifacts remain installable, known defects are disclosed, and deprecated bridges have a supported migration.

## Phase 2: Maturity decision and recurring work

- [ ] **A15.04 — Accept a dated maturity assessment.**
  Deliver: Independently review the complete evidence dossier against the preregistered A22 observation window, resource budgets and known limitations.
  Verify: R10/R14: a passed plan, badge, receipt schema or one green run cannot establish sustained maturity.

- [ ] **A15.05 — Archive delivered work without closing ongoing obligations.**
  Deliver: Archive only fulfilled tracks under Conductor; retain unresolved gates and create or reuse the next bounded maintenance work package when observations require work.
  Verify: R00/R10: DAG status changes cite receiving evidence; recurring maintenance is scheduled/observed work, never permanently complete.

- [ ] **A15.06 — Reassess standards and lifecycle periodically.**
  Deliver: Use canonical conformance/profile updates, dependency/model surveillance and the support schedule; review quarterly applicability and before each release or new surface.
  Verify: R09/R14: obsolete exceptions expire, accumulated improvements return upstream, and end-of-life decisions preserve migration and immutable analyses.

## Phase 3: Independent review and reception

- [ ] **A15.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A15.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [requirements-evidence](../../../docs/requirements-evidence.md), [operations](../../../docs/operations.md). All 43 requirements have an artifact/observation map. Commissioning, two consumers and the required elapsed observation window remain open; no maturity status is inferred. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
