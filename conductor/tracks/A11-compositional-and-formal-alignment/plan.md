# A11 — Optional compositional and formal alignment

Gate: Optional formal capability. Prerequisites: A03, A04, A09. Requirements: M10, M25, S06, S07, C01.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Semantics and solver choice

- [ ] **A11.01 — Specify compound requirement semantics.**
  Deliver: Represent AND/OR premises, alternatives, responsibility and explicit authority; start with truth tables and ordinary incidence graphs.
  Verify: R02(composition_contracts): small exhaustive oracles distinguish conjunction, alternative, partial support and contradiction.

- [ ] **A11.02 — Reuse qualified solvers.**
  Deliver: Compare retained Z3/POT adapters with Rust z3/good_lp/HiGHS only for actual feasibility, set-cover or assignment needs; inspect native build and licence constraints.
  Verify: R11: no custom generic solver, forced native port or broad reasoning framework without measured need.

## Phase 2: Controlled method experiments

- [ ] **A11.03 — Preserve solver outcomes and limits.**
  Deliver: Implement explicit satisfied/unsatisfied/unknown/timeout states and bounded problem size; expose infeasible premises.
  Verify: R02(formal_contracts): timeout/unknown never means valid; independent small exhaustive comparisons pass.

- [ ] **A11.04 — Evaluate allocation and explanation separately.**
  Deliver: Compare soft optimal transport allocation, minimal witness sets and counterfactual edits without treating similarity or optimisation cost as entailment.
  Verify: R12: record supported semantic claims and unsupported mappings per method.

- [ ] **A11.05 — Assess richer graph or recursive engines only when necessary.**
  Deliver: Compare a standard incidence graph before OxGraph; consult canonical Scallop/Kolibrie/backend findings and retraction limitations before new trials.
  Verify: R11/R12: native execution, source accessibility and exact attribution qualify; backend snapshot formats never become the durable public contract.

- [ ] **A11.06 — Admit only independently useful behavior.**
  Deliver: Retain failed/inconclusive trials and qualify any selected optional feature under A16/A17/A20.
  Verify: R10/R12: improved benchmark scores alone cannot bypass source evidence, rights or consumer acceptance.

## Phase 3: Independent review and reception

- [ ] **A11.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A11.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [composition](../../../docs/composition.md). Bounded documentary composition is implemented. General solvers and comparative transport/counterfactual experiments remain conditional; full feature reception is required. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
