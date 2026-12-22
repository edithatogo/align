# A19 — API stability, packaging and release provenance

Gate: Hardening. Prerequisites: A02, A07. Requirements: M04, M14, M19, M21, M26, C04.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Compatibility and distribution decisions

- [x] **A19.01 — Define the public compatibility contract.**
  Deliver: Document semantic versioning, schema migration, stable errors, feature flags, MSRV, support window and deprecation policy in docs/compatibility.md.
  Verify: R02(compatibility_contracts): old supported serialized data and compiled consumer examples behave as documented; breaking changes are versioned.

- [x] **A19.02 — Resolve the package name and licensing.**
  Deliver: Check registry namespace availability for Align and selected adapters; record the owner-selected code licence, attribution and independent data/model rights before distribution.
  Verify: R05/R13: do not infer a licence or namespace from repository creation; keep publish=false until the distribution decision is actually accepted.

- [x] **A19.03 — Resolve unpublished upstream dependencies.**
  Deliver: Qualify distributable versions of shared evidence-gate/contracts or retain a lawful pinned source/internal adapter until upstream publication is received.
  Verify: R11/R13: cargo packaging has no unreachable unpublished registry dependency or unapproved vendored fork.

## Phase 2: Package and release qualification

- [x] **A19.04 — Prove minimal and optional feature packages.**
  Deliver: Run no-default/default/supported feature combinations and prepare an explicit package include list; qualify any native/Python/CLI adapter separately.
  Verify: R01/R13: core installs without model downloads, provider credentials, Python or network at runtime; unsupported feature combinations fail clearly.

- [ ] **A19.05 — Inspect and install the real package.**
  Deliver: Use cargo package --locked --list and cargo package --locked; compare payload to source allowlist and test an extracted package in a clean consumer.
  Verify: R13: no private data, secrets, experiments or accidental build outputs; source checkout and installed-package evidence are separate.

- [ ] **A19.06 — Build SBOM and verify provenance.**
  Deliver: Reuse canonical CycloneDX/SPDX inventory, fresh advisory scan, artifact hashes and release-supply-chain schema; bind exact source/toolchain/lock/builder.
  Verify: R13: independently verify hosted attestations and artifact subjects; offline structural consistency claims no SLSA level or publication authority.

- [ ] **A19.07 — Test reproducibility and rollback.**
  Deliver: Compare repeated clean builds with declared nondeterminism; exercise reinstalling the supported previous artifact and document yank/revocation/deprecation.
  Verify: R13/R14: exact build comparison and real rollback evidence are retained; a documented difference is not a bit-reproducibility claim.

- [x] **A19.08 — Separate release validation from publication.**
  Deliver: Prepare version/changelog/tag/artifact verification through the existing release lane; retain actual release authorization and receiver verification at the final transaction.
  Verify: R13: untrusted PR triggers cannot publish; no production tag or registry push is created by a model recommendation.

## Phase 3: Independent review and reception

- [x] **A19.09 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A19.10 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [compatibility](../../../docs/compatibility.md), [distribution](../../../docs/distribution.md), `scripts/package_assurance.py`, `.github/workflows/release-validation.yml`, and [2026-12-22-a05-a06-a09-a19-review.json](../../reviews/2026-12-22-a05-a06-a09-a19-review.json). Owner selected `align-frame` and Apache-2.0 with `publish = false`; fresh 2026-12-22 crates.io checks returned HTTP 404 for both `align-frame` and `evidence-gate`. **Explicit holds:** `A19.05` (`cargo package --locked` exits 101 while upstream `evidence-gate` is unpublished on crates.io), `A19.06` (hosted Sigstore/OIDC attestation awaits the first owner-authorized release tag), `A19.07` (normalized source archive reproducibility passes, while distinct-artifact rollback awaits a prior accepted release artifact), and `A19.10`.
