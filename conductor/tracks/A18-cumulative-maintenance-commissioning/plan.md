# A18 — Canonical cumulative maintenance adoption and commissioning

Gate: Operational commissioning. Prerequisites: A00, A16, A17. Requirements: M01, M03, M24, M28.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Canonical adoption

- [ ] **A18.01 — Enroll through the existing standards work item.**
  Deliver: Complete issue 565 for registry and profiles/cumulative-maintenance.json with observed repo ID, Rust/source scope, Conductor gitlink/alias and exact reviewed workflow IDs/blobs.
  Verify: R09: validate central registry/profile, preserve other consumers and use the existing integrator; an issue alone is not enrollment.

- [ ] **A18.02 — Generate reviewed consumer callers.**
  Deliver: Run scripts/maintenance_profile.py from a clean received standards pin for Align into a new output directory; review drift with --check and retain local rules.
  Verify: R09: actual generated standards-automation/standards-events match the pin; no hand-copied fork of the orchestration or scanner stack.

- [ ] **A18.03 — Qualify deterministic cumulative jobs.**
  Deliver: Coordinate local manifest/collector, advisory, generated callers and checks for drift, synthetic mutations, privacy, SBOM, coverage and separate Codecov processing.
  Verify: R09/R06: actual PR/merge-group/main jobs and aggregate artifacts retain all failures/event skips; receipts identify exact measured revisions.

- [ ] **A18.04 — Qualify scheduled health and security observations.**
  Deliver: Observe universal health, community/ALint, OpenGrep, cargo-deny, Grype, Zizmor and Scorecard only where applicable, with source permissions and cost limits.
  Verify: R09/R14: natural scheduled runs are observed; no all-green summary conceals an unresolved baseline or unavailable provider.

## Phase 2: Bounded agentic commissioning

- [ ] **A18.05 — Connect existing issue, PR and conflict ownership.**
  Deliver: Reuse additive taxonomy labeling, issue lifecycle/F03, PR updates/conflict reconciliation and stale-branch audit; document one writer and current permissions.
  Verify: R09: untrusted text cannot choose commands or close issues; closure needs whole-issue acceptance, and pruning remains separately authorised.

- [ ] **A18.06 — Qualify the existing isolated controller runtime.**
  Deliver: Install/pin the existing official Conductor tooling; keep caches/build outputs/state outside the checkout, verify runtime identity and no new credentials/spend.
  Verify: R09/R14: actual plan/implement/check/fresh-review/repair uses the scoped existing owner; mere codex availability or enabled=true is insufficient.

- [ ] **A18.07 — Exercise bounded success and interruption paths.**
  Deliver: Run a synthetic authorised canary showing useful change, independent rejection/repair, timeout/exhaustion, interruption/resume and stale-head refusal.
  Verify: R14: max three repair rounds and 2700 seconds are enforced, attempts durable, required checks intact, no self-approval or autonomous publication.

- [ ] **A18.08 — Retain narrow startup-retry restrictions.**
  Deliver: Keep startup_retry_qualified=false and retry switch off until the canonical F03 pilot observes eligible zero-job attempt-one main failure with verified readback.
  Verify: R09/R14: ordinary failed tests never trigger retry; replay/duplicate events, changed workflow blobs and unauthorised branches remain refused.

- [ ] **A18.09 — Commission only supported capabilities and rollback.**
  Deliver: Document active/held/conditional lanes with evidence; exercise disabling switches and reverting coordinated pins/callers while retaining observations.
  Verify: R10/R14: incomplete runner/provider evidence leaves that capability held; deterministic library delivery continues independently.

## Phase 3: Independent review and reception

- [ ] **A18.10 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A18.11 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [operations](../../../docs/operations.md). Canonical enrollment remains with repository-standards issue 565 and its existing owner. The controller stays disabled until actual commissioning evidence is received. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
