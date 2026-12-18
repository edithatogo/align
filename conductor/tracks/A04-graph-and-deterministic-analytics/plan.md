# A04 — graph and deterministic analytics

Status: planned; no completed tasks asserted. Prerequisites: A02, A03. Requirements: M08, M10, M12. Work package: WP-A04. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A04.01 Use std collections first; compare petgraph directed multigraph projections to independent small graph oracle; preserve multiplicity, direction and isolates.
- [ ] A04.02 Port only domain-specific projection and denominator rules from approved existing code; reuse traversal/centrality algorithms or retain reference adapter where no validated equivalent exists.
- [ ] A04.03 Implement explicit relationship filters, bounded paths and bipartite coverage with unknown, partial, absent and zero-denominator behaviour.
- [ ] A04.04 Add exact coverage and gap counts, traceable paths and compositional requirements; never infer equivalence from reachability or centrality.
- [ ] A04.05 Test permutation invariance, duplicate evidence, edge reversal, disconnected graphs, parallel assertions and invalid paths; compare deterministic sorted outputs.
- [ ] A04.06 Benchmark realistic fixtures with time/peak memory and regression budget; introduce index/graph backend only after measured need.

## Phase 2: review and reception

- [ ] A04.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
