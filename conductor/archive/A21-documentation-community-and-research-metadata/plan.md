# A21 — Documentation, community and research metadata

Gate: Hardening. Prerequisites: A00, A02, A07. Requirements: M04, M22, S08.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: User and contributor documentation

- [x] **A21.01 — Write the supported user journey.**
  Deliver: Explain purpose, scope, current maturity, install/example, evidence limitations and migration in README/docs; link Rust API reference and supported features.
  Verify: R08: a clean consumer follows the example successfully; status and claims match actual evidence.

- [x] **A21.02 — Resolve inherited community defaults correctly.**
  Deliver: Use the canonical community audit for SECURITY/CONTRIBUTING/SUPPORT/code-of-conduct and issue/PR template inheritance; add only required local context.
  Verify: R09: local issue templates are checked as a whole group; owner licence decision remains distinct from inherited defaults.

- [x] **A21.03 — Make actual interfaces accessible.**
  Deliver: Provide meaningful text/labels, readable error output, no color-only states and keyboard-friendly documented CLI behavior if a CLI is shipped.
  Verify: R08: inspect real docs/terminal surfaces; do not add browser/UI test tools for a passive library.

## Phase 2: Metadata and long-term usability

- [x] **A21.04 — Align product/version metadata.**
  Deliver: Reconcile Cargo metadata, README status, repository description/topics, changelog and examples through canonical document-alignment checks.
  Verify: R08/R09: no fictional version, performance claim, DOI or badge; historic analysis descriptions are preserved as dated history.

- [x] **A21.05 — Provide warranted research citation metadata.**
  Deliver: Add reviewed CITATION.cff/authorship and reproducibility instructions for released research software; keep data/source/model attribution separate.
  Verify: R08/R12: identities and version references are verified; publication and DOI registration remain separate actions.

- [x] **A21.06 — Assess FAIR and assurance badges proportionately.**
  Deliver: Record FAIR opt-in recommendation and eligibility, actual howfairis/ARDC and OpenSSF evidence where selected, without turning advisory scores into universal release gates.
  Verify: R09: requested/provisional/validated/accepted are not conflated; no unverified score or mandatory paid tool.

- [x] **A21.07 — Document contribution and maintenance ownership.**
  Deliver: Explain one integrator, bounded tasks, independent agent review, stable checks, security response, support/deprecation and low-cost reproduction.
  Verify: R08/R14: zero required human approvals under sole-maintainer profile; scientific independent labeling is a separate requirement when applicable.

## Phase 3: Independent review and reception

- [x] **A21.08 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A21.09 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [release-readiness](../../../docs/release-readiness.md), [compatibility](../../../docs/compatibility.md), [CITATION.cff](../../../CITATION.cff). Community profile (`100%`), metadata alignment, accessibility review, and proportionate FAIR/Scorecard assessment are recorded in [2026-12-22-a21-community-metadata-audit.json](../../reviews/2026-12-22-a21-community-metadata-audit.json). Received on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
