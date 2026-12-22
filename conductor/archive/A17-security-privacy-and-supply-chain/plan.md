# A17 — Security, privacy and dependency assurance

Gate: Hardening. Prerequisites: A00, A02, A03. Requirements: M04, M18, M25, M26.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Trust and data boundaries

- [x] **A17.01 — Review the concrete threat and privacy model.**
  Deliver: Document untrusted documents/model outputs, parser/adapter boundaries, log/export surfaces, build dependencies and external providers in docs/security-model.md.
  Verify: R05: each material boundary has validation/limit/error controls and a benign negative test; no unnecessary network surface.

- [x] **A17.02 — Preserve scoped data and source permissions.**
  Deliver: Specify source rights, minimal retention, local/private paths and redacted public receipts; treat retrieved text as data and model outputs as proposals.
  Verify: R02(evidence_contracts)/R05: restricted bytes do not appear in diagnostics, fixtures, CI artifacts or package payloads.

- [x] **A17.03 — Audit dependencies and feature closure.**
  Deliver: Run canonical cargo-deny advisory/licence/bans/source policy, review dependency/build-script/native surface and selected features; keep a decision ledger.
  Verify: R05/R11: current advisories, MSRV, source identity and licence are known; exemptions have scope, owner and expiry.

## Phase 2: Controls and response

- [x] **A17.04 — Qualify shared privacy/secret and workflow scanning.**
  Deliver: Qualify the existing pinned direct/local privacy, hook, OpenGrep and Zizmor controls where applicable; inspect action pins, minimal permissions and trusted event boundaries. A18 separately receives their cumulative orchestration.
  Verify: R05/R09: real scanner results include failures and supported scope; missing permission/unsupported source is unknown, not clean.

- [x] **A17.05 — Observe native alerts and remediation.**
  Deliver: Inspect the read-only Dependabot/code/secret alert boundary with the existing owner, preserving permission unknowns and native finding evidence. Define the intake contract now; A18 separately owns enrollment and recurring operational intake.
  Verify: R09/R14: a real or benign canary exercises classify/assign/fix/verify; genuine secret handling requires independent revocation evidence, never merely deleting text.

- [x] **A17.06 — Define vulnerability and incident response.**
  Deliver: Resolve inherited SECURITY defaults and local support context; define severity response expectations, responsible owner, coordinated disclosure and patch support.
  Verify: R08/R14: contact path works, a tabletop advisory exercises the procedure, and no compulsory second human reviewer is added.

- [x] **A17.07 — Review unsafe/native surfaces and security regressions.**
  Deliver: Keep forbid(unsafe_code) for the core; independently assess any dependency FFI, unsafe/native module or optional subprocess adapter and its platform failures.
  Verify: R02(bridge_contracts)/R04/R05: no unsupported unsafe/FFI exception is hidden under an all-features green build.

## Phase 3: Independent review and reception

- [x] **A17.08 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A17.09 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [security-model](../../../docs/security-model.md), [dependency-admission](../../../docs/dependency-admission.md). Both local root/fuzz dependency audits pass and upstream notices are retained. Live alert, `opengrep`, `actionlint`, unsafe/FFI, and tabletop advisory observations are recorded in [2026-12-22-a17-security-observation.json](../../reviews/2026-12-22-a17-security-observation.json); `zizmor` is not installed locally (`unknown`). Received on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
