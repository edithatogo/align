# A04 — Deterministic graph and coverage analytics

Gate: Core. Prerequisites: A02, A03. Requirements: M08, M10, M12, M20.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Algorithm selection

- [x] **A04.01 — Specify projections and denominators.**
  Deliver: Define which edge kinds and edition scopes enter each metric; distinguish unmatched, missing, inapplicable and zero-population results.
  Verify: R02(coverage_contracts): each metric has a hand-computable small oracle and an explicit denominator.

- [x] **A04.02 — Reuse a graph implementation selectively.**
  Deliver: Compare standard collections with petgraph for the actual traversal/graph operations; use an incidence graph for N:M assertions before a new hypergraph store.
  Verify: R11: record dependency features, order behavior and measured need; no generic graph database is invented.

## Phase 2: Implementation and correctness

- [x] **A04.03 — Implement bounded deterministic traversals.**
  Deliver: Cover typed direction, cycles, isolates, multiple edges, recursion/path limits, disconnected graphs and stable tie-breaking.
  Verify: R02(graph_contracts): finite bounded outputs agree with exhaustive small graphs; path existence never implies requirement equivalence.

- [x] **A04.04 — Implement coverage and gap summaries.**
  Deliver: Return typed counts, partial coverage and missingness with exact source/edition filters; serialize stable JSON.
  Verify: R02(coverage_contracts): counts reconcile to source inventories and zero denominators remain explicit.

- [x] **A04.05 — Add valid metamorphic relations.**
  Deliver: Test label renaming, permissible input permutations and addition of irrelevant disconnected nodes, stating each precondition.
  Verify: R04: relation tests reject deliberately invalid transformations and preserve shrunk counterexamples/seeds.

- [x] **A04.06 — Establish a bounded reference workload.**
  Deliver: Add synthetic sparse/dense/cyclic cases and measure full recomputation under A20 budgets before introducing caches or parallelism.
  Verify: R07: correctness oracle passes first; measurements include fixture digest, toolchain and resource limits.

## Phase 3: Independent review and reception

- [x] **A04.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A04.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Recorded implementation evidence — 20 December 2026

The checked implementation tasks are supported by the [source-bound local core qualification](../../reviews/2026-12-20-core-local-qualification.json), [bounded guard mutation record](../../reviews/2026-12-20-core-mutation-sensitivity.json), and [reference workload record](../../reviews/2026-12-20-core-benchmark.json), together with the linked implementation contracts. These records identify the exact pre-integration core source; native source identities remain unchanged while the compatible A16 harness is integrated. Those implementation observations preceded the independently verified candidate and receiving evidence now recorded below. Selected retained-consumer acceptance and later maturity gates remain separately owned.

A04.05 uses deterministic finite fixtures and a connected-node negative control; no random generator or seed-dependent shrinking is claimed. A04.06 is a bounded local workload baseline with resource observations; it is not a cross-platform budget or comparative speedup claim.

## Received scope — 20 December 2026

The [core receiving record](../../reviews/2026-12-20-core-reception.json) binds the independently reviewed candidate, ordinary protected integration, exact receiving commit, native and Python results, complete source/artifact checks, and actual provider processing. This track is fulfilled at its named foundation/core gate. The original failed attempts and narrower historical observations remain retained. Requirements shared with later hardening, distribution, scientific, consumer or operating tracks retain those later acceptance gates.
