# A13 — downstream and upstream cutover

Status: planned; no completed tasks asserted. Prerequisites: A07, A08, A09. Requirements: M05, M06, M13, M14, M15. Work package: WP-A13. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A13.01 Select two consumers with distinct domains and rights-cleared fixtures; establish baseline functionality, scope, owner and rollback.
- [ ] A13.02 Integrate via pinned public API/CLI; retain old implementation as reference in consumer, no private input in Align hosted CI.
- [ ] A13.03 For reusable gaps, make the smallest change upstream through that repo's active Conductor track, tests/review and receiving receipt; pin released or accepted revision in Align.
- [ ] A13.04 Measure duplicate code removed and interoperability/latency benefit; verify no regressions for existing upstream consumers.
- [ ] A13.05 Run shadow and documented rollback; obtain independently reviewed receiving-main receipts; stop if differences affect established claims.
- [ ] A13.06 Publish versioned migration guide; cut over by explicit consumer acceptance; retire temporary bridges only after no remaining callers.

## Phase 2: review and reception

- [ ] A13.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
