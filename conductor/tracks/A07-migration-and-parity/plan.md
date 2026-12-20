# A07 — Incremental migration and analytical parity

Gate: Core. Prerequisites: A02, A03, A04. Requirements: M06, M07, M12, M13, M26.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: Add A05/A06/A10/A11/A12 acceptance only for capabilities included in this migration slice, with explicit per-feature receipts.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Migration contract

- [x] **A07.01 — Register each migration slice.**
  Deliver: List exact function/caller/fixture boundary, retained implementation, proposed Rust replacement and rollback path in docs/migration.md.
  Verify: R11: migrate one independently receivable component; keep approved legacy adapters until replacement adds demonstrable value.

- [x] **A07.02 — Predeclare parity criteria.**
  Deliver: Require exact IDs/counts/predicates/missingness/order where contractual; justify numeric tolerances before seeing candidate differences.
  Verify: R03: criteria and input/method/configuration identities are frozen; tolerance widening requires a reviewed new protocol.

## Phase 2: Differential qualification

- [x] **A07.03 — Dual-run synthetic and private references.**
  Deliver: Run Rust and retained implementations on the same qualified inputs; keep restricted runs and receipts in the existing authorised environment.
  Verify: R03: pairwise per-result comparison includes all denominators, failures and absent outputs; public CI uses only cleared fixtures.

- [x] **A07.04 — Classify every material discrepancy.**
  Deliver: Produce a versioned impact report identifying implementation defect, intentional method change, unsupported scope or unresolved difference.
  Verify: R03/R12: a corrected historical defect creates a new analytical version and sensitivity report; it never silently rewrites the original analysis.

- [x] **A07.05 — Cut over one slice in shadow mode.**
  Deliver: Pin the accepted implementation and qualify fallback/rollback in the actual consumer before switching callers.
  Verify: R02(consumer_contracts)/R10: old and new consumers agree on supported contracts; rollback restores the previous version and outputs.

- [x] **A07.06 — Retire adapters only after caller verification.**
  Deliver: Prove no required caller still uses the temporary path; preserve reference oracles and release-specific source snapshots.
  Verify: R11: deleted code has migration evidence and an accessible supported predecessor; freezing an oracle is not maintaining a duplicate engine.

## Phase 3: Independent review and reception

- [x] **A07.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A07.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Selected migration scope — 20 December 2026

The [public core receiving record](../../reviews/2026-12-20-core-reception.json) qualifies the public library and retained reference interface. The [earlier transport record](../../reviews/2026-12-20-retained-consumer-reception.json) remains historical evidence. The [current public-safe native-consumer record](../../reviews/2026-12-20-native-consumer-status.json) records the complete selected native check, frozen exact comparison, input-change controls, actual caller cutover and rollback. Complete-checkout caller verification, supported predecessor access, required upstream checks and ordinary protected receiving passed, with independent acceptance of the exact selected scope and no material findings. The private companion retains all exact source, caller, protocol, candidate and receiving identities and immutable raw receipts. Obsolete temporary relay files and their active route were removed within the selected candidate; that temporary route was never separately received or deployed. The original default, build/seal and frozen reference remain supported. A07.05–A07.08 are accepted only for this registered slice; broader methods, consumer domains, scientific claims and recurring maintenance retain their own gates. The earlier public core receipt is not relabelled as downstream consumer reception.
