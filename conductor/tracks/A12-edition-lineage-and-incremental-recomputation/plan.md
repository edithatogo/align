# A12 — edition lineage and incremental recomputation

Status: planned; no completed tasks asserted. Prerequisites: A04, A06, A07. Requirements: S04, S07, C02. Work package: WP-A12. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A12.01 Represent effective, known-at and superseded time, lineage, splits/merges and scoped withdrawals; exact snapshot recomputation is oracle.
- [ ] A12.02 Generate source-edition diff and dependency impact report; test reordered inputs, deletions, conflicting updates, late evidence and unchanged claims.
- [ ] A12.03 Benchmark full recompute vs simple content-hash memoisation; only compare shared incremental implementation or Salsa after latency target fails.
- [ ] A12.04 Check bisimulation with full replay after each edit, including retractions and cycles; cache key covers source/method/model/config and rights.
- [ ] A12.05 Expose change notifications as review candidates only; retain immutable prior runs and no automatic promotion.

## Phase 2: review and reception

- [ ] A12.06 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
