# A16 — Deterministic verification and test effectiveness

Gate: Hardening. Prerequisites: A00, A02, A03. Requirements: M02, M10, M17, M24, M28.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Implementation reception (20 December 2026): WP-A16-ASSURANCE is received at `7c3cb90bec9845a913174ec3faac32f79c604d0b`. The [foundation receiving evidence](../../reviews/2026-12-20-a16-reception.json) supports A16.01, A16.03 and A16.07 for that implemented control surface: 18 deep checks and 101 tests passed. Core PR6 was subsequently received at `4ab26f80a05d21df46787f27cf74ebd2e4ede407`; its [receiving observation](../../reviews/2026-12-20-core-receiving-observation.json) verifies actual native suites, measured coverage and artifact bytes. The expanded candidate adds the remaining domain property/effectiveness/compatibility surfaces under the same WP-CORE-IMPLEMENTATION integrator. These new bytes require their own hosted and receiving evidence. Task markers and prerequisite gates are not closed by earlier foundation results.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Harness and evidence contract

- [x] **A16.01 — Complete the one-command harness.**
  Deliver: Extend make verify with scoped contracts, generated-file drift, privacy/dependency checks, deterministic seed capture and the existing verification-receipt schema; build outputs live outside a cycle checkout.
  Verify: R01/R04/R10: every required check has actual argv/exit/duration/source evidence; missing tools or required suites fail or remain partial, never silently pass.

- [x] **A16.02 — Create independent correctness fixtures.**
  Deliver: Add tests for source integrity, directions, conflict/unknown states, coverage denominators and preserved legacy parity; distinguish independent oracles from implementation snapshots.
  Verify: R02/R03: known wrong outputs fail and each named suite collects a nonzero test set.

- [x] **A16.03 — Define PR and scheduled assurance lanes.**
  Deliver: Run fast deterministic checks per PR, deeper selected checks on schedule/release; measure runtime and record justified test selection with full-suite fallback.
  Verify: R04: shared fixture, schema, dependency, native, packaging or ambiguous changes run full affected acceptance; no empty-selection pass.

## Phase 2: Assurance effectiveness

- [x] **A16.04 — Add property and metamorphic tests where meaningful.**
  Deliver: Use proptest and native tests for bounded valid structures, documented transformations and error invariants; preserve seeds/shrunk cases.
  Verify: R04: positive and invalid-relation controls demonstrate sensitivity; not every algorithm is assumed monotone or order independent.

- [x] **A16.05 — Qualify focused mutation and fuzzing.**
  Deliver: Use cargo-mutants and cargo-fuzz only for high-value evidence/parsing/serialization boundaries; bound targets, workers, time and corpus growth.
  Verify: R04: report real killed/surviving/equivalent/error/timeout denominators, crashes and minimized regressions; no fabricated audit attestations or score gaming.

- [x] **A16.06 — Measure useful coverage.**
  Deliver: Retain locked LLVM report, exact source inventory and artifact hashes; separate measurement from Codecov OIDC upload and provider processing.
  Verify: R06: uncovered critical branches are reviewed; no universal 100-percent target, coverage relabeling, or config-only qualification.

- [x] **A16.07 — Qualify failure retention and determinism.**
  Deliver: Repeat representative deterministic cases, capture flaky/timeout/skip outcomes and retain redacted failure artifacts with bounded storage.
  Verify: R04/R14: zero retries by default; quarantine has owner/expiry and never replaces a required proof.

## Phase 3: Independent review and reception

- [x] **A16.08 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A16.09 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Hardening review — 22 December 2026

Baseline main CI run `51044720930` (`cf15c59002e00a61a57474aae8a7cfec7c127be0`) passed `55/55` deep checks (`151` all-feature / `133` minimal native tests, `4x128` proptest × 3 seeds, `11/11` product mutants + 4 outcome controls, `5000` fuzz executions + intentional failure control, `94.99%` Rust line coverage, `663/834` Python line coverage, Codecov `ci_passed: true`). Added targeted branch-audit negative controls across `contracts`, `graph_contracts`, and `evidence_contracts`; full dispositions are recorded in [2026-12-22-a16-review.json](../../reviews/2026-12-22-a16-review.json). `A16.08` and `A16.09` are satisfied on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15 candidate `e5547951d38dae2d482e8cbaf620df688453fddb`, identical tree `d470f00d1f142ddb40b65a8188ebcdf480c04be7`, 8/8 Codex findings repaired and resolved, 56/56 checks, 155/137 native tests, 95.60% Rust line coverage, Codecov `ci_passed: true`); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
