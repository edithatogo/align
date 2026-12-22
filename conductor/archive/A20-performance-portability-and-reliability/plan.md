# A20 — Performance, portability and failure recovery

Gate: Hardening. Prerequisites: A03, A04, A07. Requirements: M10, M20, M28.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Supported environments and budgets

- [x] **A20.01 — Declare actual supported targets.**
  Deliver: List Linux/macOS/Windows architectures, toolchain/MSRV, default and optional backends; classify supported/tested/experimental with available no-new-spend runners.
  Verify: R01/R13: source compilation is distinct from native execution; unsupported hardware remains explicit.

- [x] **A20.02 — Define representative workload budgets.**
  Deliver: Freeze small/medium/large rights-cleared workloads, correctness oracle and latency/peak-memory/disk/thread limits before comparisons.
  Verify: R07: thresholds reflect named consumers; hardware/timeouts and performance budgets are separate.

- [x] **A20.03 — Bound every potentially large operation.**
  Deliver: Set explicit document/node/edge/premise/output sizes, traversal/recursion limits, cancellation and timeout semantics; keep configurable limits at real boundaries.
  Verify: R02(resource_contracts): oversized or interrupted operations fail visibly without partial success mislabeled complete.

## Phase 2: Reliability and measured optimisation

- [x] **A20.04 — Qualify platform and filesystem behavior.**
  Deliver: Test Unicode, path handling, line endings, deterministic order, atomically replaced outputs and optional native library availability on each supported target.
  Verify: R02(platform_contracts)/R13: receipt lists actual execution targets and unsupported combinations; no platform claim from cross-compilation alone.

- [x] **A20.05 — Exercise recovery from ordinary failures.**
  Deliver: Use bounded local fixtures for corrupt/truncated data, disk-write failure, cancellation, interrupted adapter and stale state.
  Verify: R02(recovery_contracts): prior accepted results remain intact, incomplete runs are labeled, and replay is idempotent under documented conditions.

- [x] **A20.06 — Measure before optimising.**
  Deliver: Use Criterion or existing native benchmark plus OS memory/resource observation; repeat matched uninstrumented baseline/candidate runs.
  Verify: R07: noisy/missing counters are inconclusive, not zero; no coverage/profiler/mutation timings are used as throughput claims.

- [x] **A20.07 — Qualify optional concurrency and caching.**
  Deliver: Introduce Rayon/bounded channels/caches only after a measured bottleneck, and preserve ordering, limits, cancellation and full-replay parity.
  Verify: R02(resource_contracts)/R07: compare exact outputs and per-task failures; complexity must pay for itself in the declared workload.

## Phase 3: Independent review and reception

- [x] **A20.08 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A20.09 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [compatibility](../../../docs/compatibility.md), [operations](../../../docs/operations.md), [lineage](../../../docs/lineage.md). Resource/platform/recovery suites, supported targets matrix, and two matched uninstrumented `recompute` benchmark/RSS runs are recorded in [2026-12-22-a20-a12-benchmark-observation.json](../../reviews/2026-12-22-a20-a12-benchmark-observation.json). Received on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15, Linux `recompute` RSS 3,968/4,028 KiB, macOS/Windows green); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
