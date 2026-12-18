# A11 — compositional and formal alignment

Status: planned; no completed tasks asserted. Prerequisites: A03, A04, A09. Requirements: S06, S07, C01. Work package: WP-A11. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A11.01 Represent multiple premises, alternatives and explicit responsibility/authority; use bounded truth tables or simple matching first.
- [ ] A11.02 Reuse existing Z3 adapter or compare Rust z3/good_lp/HiGHS for exact feasibility, weighted assignment and constrained set cover; test unsat, unknown and timeouts separately.
- [ ] A11.03 Compare optimal transport for soft candidate allocation with qualified existing POT or Rust equivalent; never label transport scores as entailment.
- [ ] A11.04 Compare hypergraph via ordinary incidence graph then dedicated oxgraph only if necessary; run small exhaustive oracles, no bespoke graph storage.
- [ ] A11.05 Evaluate counterfactual/contrastive evidence and minimal witness sets; expose inconsistent premises and uncertainty rather than derive arbitrary conclusions.
- [ ] A11.06 Study Scallop/Kolibrie only for a named recursive/probabilistic problem and after central candidate assessment; no universal reasoning engine.

## Phase 2: review and reception

- [ ] A11.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
