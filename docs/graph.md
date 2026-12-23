# Graph and coverage contract

## Structural navigation

`graph::traverse` operates on a structurally valid `AlignmentDocument`. It requires seed requirement IDs, an explicit relation set, forward or reverse navigation, and `TraversalLimits`. Reverse navigation is a structural query and supplies no reverse entailment.

Standard ordered collections implement an incidence traversal. An N:M assertion activates only when every antecedent has been reached. A priority-ordered frontier gives stable minimum derivation depths. Parallel edges, disconnected requirements and cycles across distinct requirements are supported. A self-referential correspondence is rejected by the disjoint-premise contract.

The implementation indexes source incidences instead of expanding every source-target pair. It bounds indexing/traversal work, reached requirements and depth. Exhaustion returns a typed error without a successful-looking empty result. Default limits are 100,000 work units, 10,000 requirements and depth 128. No traversal is an equivalence proof.

The tests compare all 64 loop-free directed graphs on three nodes against an independently implemented closure; the other 448 three-node encodings exercise self-loop rejection. Separate tests cover multiple antecedents, direction, relation filtering, cycles, duplicate edges, isolates, input permutations, disconnected additions and limits.

## Exact coverage

`graph::coverage` accepts a current `ReviewedSelection` and exact source/target edition IDs. It validates both the document and selection identity. Paths are never counted as documentary coverage.

Every target belongs to exactly one inventory category. Inapplicable requirements are excluded explicitly; unknown applicability or availability remains unknown; missing and explicitly negative inventory are separately counted. Only applicable and present targets enter the denominator. Their mutually exclusive categories are full, partial, unresolved and unmatched.

A full or partial claim counts only when its current authorized documentary review is present, the assertion is applicable, and all source premises are applicable/present members of the selected source edition. Multiple supporting assertions do not double-count a target. Proposals enter this query only when all their source premises belong to the selected source edition. Within that scope, missing/unknown/inapplicable source premises or unreviewed full/partial/contradiction proposals remain unresolved unless an accepted applicable full or partial assertion supplies the documentary result. Related edges never count as coverage.

The full-coverage fraction is an exact numerator and denominator. Zero eligible population returns `None`; partial coverage has no invented numeric weight. Sorted ID lists preserve every gap and missing state. These are descriptive mapping summaries, not scientific equivalence scores.

## Network topology projection

`graph::network_topology` projects matching assertions onto a `petgraph`
directed and symmetric-undirected graph for either `ProposedAndReviewed` or
`ReviewedOnly` scope (requiring a valid `ReviewedSelection` for
`ReviewedOnly`). It reports per-requirement assertion and unique-neighbor
degrees, isolated requirements, self-loops, parallel-edge surplus, and
deterministically sorted weakly and strongly connected components. It is a
structural projection only and establishes no equivalence or review authority.

## Bounded workload

`cargo bench --locked --bench recompute` checks sparse 256-node/255-assertion, cyclic 256-node/256-assertion and dense 32-node/992-assertion fixtures. Each run performs one correctness warmup and 20 full recomputations with no cache or parallelism. Before measurement, the protocol limits traversal to 100,000 work units, 512 reached requirements and depth 512, with a two-second maximum per iteration. It emits the actual fixture digest and observed upper-median and maximum timings. Platform/resource acceptance beyond this limited local workload belongs to A20.
