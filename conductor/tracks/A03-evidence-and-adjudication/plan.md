# A03 — evidence and adjudication

Status: planned; no completed tasks asserted. Prerequisites: A02. Requirements: M09, M10, M11. Work package: WP-A03. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A03.01 Inspect and pin existing shared evidence-gate provider; compare semantics of all 256 flag combinations and reason precedence using provider tests; adapt only trusted checked observations.
- [ ] A03.02 Implement immutable provenance for source edition, bytes, locator, transformation, model/method identity and review state; one fact may have multiple alternative evidence sets.
- [ ] A03.03 Implement review proposal/acceptance separation, vetoes, conflict escalation and independent adjudication workflow; never automatically certify equivalence or compliance.
- [ ] A03.04 Reject missing/invalid evidence, stale revisions, unsupported relations, model-supplied authority, tampered receipts and cross-scope identity; negative/property tests.
- [ ] A03.05 Verify source withdrawal/revision invalidates only the relevant assertions; preserve historic decision and missing-vs-negative states.
- [ ] A03.06 Run deterministic replay and exhaustive gate parity; upstream a shared-gate fix in its canonical repo only if actual contract mismatch is demonstrated.

## Phase 2: review and reception

- [ ] A03.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
