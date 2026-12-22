# A22 — Operational observation, support and recovery

Gate: Sustained operation. Prerequisites: A08, A13, A18. Requirements: M03, M13, M23, M24, M27, M28.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Operating contract

- [x] **A22.01 — Predeclare the maturity observation window.**
  Deliver: In docs/operations.md record at least 14 consecutive calendar days after commissioning, two naturally scheduled maintenance observations, two accepted update/change cycles, and one restore/rollback exercise.
  Verify: R14: record starts/ends and relevant configuration changes; repeat affected observation after material changes. This is a project criterion, not a universal standards rule.

- [ ] **A22.02 — Set measured maintenance and support budgets.**
  Deliver: Record freshness limit, triage/update/repair expectations, actual CI minutes/concurrency, artifact retention and support/security owner before collecting evidence.
  Verify: R09/R14: initial observation freshness follows central eight-day default unless a tighter reviewed local cadence applies; missing observations stay unknown.

- [x] **A22.03 — Define privacy-preserving diagnostics.**
  Deliver: Use library-level error/events and opaque run IDs when useful; applications own logging/subscribers, and no raw restricted content enters public telemetry.
  Verify: R02(logging_contracts)/R05: default core is offline and emits no unsolicited telemetry; diagnostics help a real consumer recover.

## Phase 2: Observed operation and recovery

- [ ] **A22.04 — Observe natural schedules and dependency reception.**
  Deliver: Collect central health/conformance/provider results and receive at least two relevant dependency/tooling or supported maintenance changes with exact-head/main checks.
  Verify: R09/R14: manual reruns are distinguished from scheduled delivery; no manufactured update or empty PR to meet a count.

- [ ] **A22.05 — Exercise backup, restore and rollback.**
  Deliver: Restore permitted manifests/source-linked results from the existing durable archive; disable automation safely and restore last reviewed code/pins.
  Verify: R13/R14: verify hashes and actual consumer replay, retention limits and recovery time; preserve private-state access boundaries.

- [ ] **A22.06 — Exercise support and incident response.**
  Deliver: Run a documented non-sensitive tabletop or real scoped case through intake/triage/remediation/review/reception and follow-up.
  Verify: R14: response owner, decisions, elapsed time and unresolved issues are recorded; scenario success is not production incident frequency evidence.

- [ ] **A22.07 — Measure automation effectiveness and failure cost.**
  Deliver: Use canonical receipts to count accepted capabilities, PRs, context bytes, CI time, review rework, stale failures, incorrect closures and controller refusals.
  Verify: R09/R14: report observed denominators and limitations; reduced prompt size or a plan-only pass does not prove productivity.

- [ ] **A22.08 — Prepare supported-version and retirement practice.**
  Deliver: Test consumer upgrade/deprecation path and end-of-support notification; remove temporary bridges only after accepted migration and rollback.
  Verify: R13/R14: no repository archival/visibility/deletion change or withdrawal of historical analysis follows automatically.

## Phase 3: Independent review and reception

- [ ] **A22.09 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A22.10 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [operations](../../../docs/operations.md). The predeclared 14-day/two-natural-run/two-accepted-update/restore criteria are preserved. The observation clock has not started and no scheduled evidence is fabricated. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
