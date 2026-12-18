# A07 — migration and parity

Status: planned; no completed tasks asserted. Prerequisites: A04, A05, A06. Requirements: M06, M07, M12, M13. Work package: WP-A07. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A07.01 Freeze parity protocol before running; exact equality of discrete records/counts/labels, canonical order and exclusions; predeclare floating tolerance and tie handling by statistic.
- [ ] A07.02 Run reference adapter and Rust candidate on public synthetic and authorised local private fixtures; retain source and runtime identities separately; public artifacts contain no restricted data.
- [ ] A07.03 Diff each result row, graph projection, denominator, missingness, numerical outcome and claim; classify parity, intentional method change or potential historical defect.
- [ ] A07.04 Write versioned private sensitivity report for discrepancies; preserve earlier outputs; no silent correction or revised inference.
- [ ] A07.05 Port incremental slices only if parity and maintainability/latency improve; reuse tested oracle for unported portions; no blanket dependency update in historical environments.
- [ ] A07.06 Shadow downstream consumer; verify feature flag and rollback to exact reference revision, then remove temporary bridge only when equivalent functionality and consumer receipt exist.

## Phase 2: review and reception

- [ ] A07.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
