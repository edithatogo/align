# A13 — Downstream consumers and upstream improvement

Gate: Consumer acceptance. Prerequisites: A07, A08. Requirements: M05, M06, M13, M14, M27, C04.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: A09 gates scientific claims only. Each optional capability included by a consumer adds its own acceptance, not every research track.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Consumer contracts

- [ ] **A13.01 — Choose two distinct consumer domains.**
  Deliver: Record two named maintainers/use cases with rights-cleared fixtures, baseline functionality, supported interface and rollback path.
  Verify: R02(consumer_contracts): consumers exercise real domain differences; two wrappers around the same fixture do not meet the requirement.

- [ ] **A13.02 — Choose the least costly integration interface.**
  Deliver: Prefer the Rust API or retained bridge; add CLI/Python/MCP only for a named consumer with a stable contract.
  Verify: R11: no speculative adapters; any external/native boundary has separate packaging and failure tests.

## Phase 2: Reception and cutover

- [ ] **A13.03 — Qualify installed consumer behavior.**
  Deliver: Use a pinned candidate/artifact and compare values, errors, ordering, missingness, provenance and supported features against the old consumer.
  Verify: R03/R13: installed and source consumers are distinguished; private inputs stay in their original environment.

- [ ] **A13.04 — Receive shared improvements in canonical providers.**
  Deliver: Fix the smallest relevant upstream contract/tool defect through its existing track; preserve other consumers and update Align pins after actual receipt.
  Verify: R10/R11: link upstream acceptance and independent Align receiving evidence; no vendored permanent fork to avoid an integration boundary.

- [ ] **A13.05 — Rehearse shadow operation and rollback.**
  Deliver: Run both paths, review every material difference and restore the previous release in a clean consumer.
  Verify: R03/R14: no silent change to established analyses or data rights; new scientific claims additionally require A09.

- [ ] **A13.06 — Complete migration and quantify reuse.**
  Deliver: Publish versioned instructions, supported versions and deprecations; record duplicate maintained code removed and actual integration effort.
  Verify: R10/R14: cutover requires consumer acceptance; archive only temporary implementations without remaining callers, retaining historical oracles.

## Phase 3: Independent review and reception

- [ ] **A13.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A13.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [migration](../../../docs/migration.md), [capability-delivery](../../../docs/capability-delivery.md). One real retained consumer has a prepared CI repair and a runtime receiving hold. A second real domain is identified but not an operational Align consumer; two-domain acceptance remains open. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
