# A09 — Independent scientific and method evaluation

Gate: Scientific claim. Prerequisites: A03, A07. Requirements: M06, M13, M15, M25, S05.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: Mandatory for new scientific performance/equivalence claims; ordinary software parity and two-domain API acceptance do not require new scientific claims.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Independent evaluation design

- [ ] **A09.01 — Define a falsifiable claim and reference process.**
  Deliver: Preregister task, population, source/edition grouping, label provenance, human review protocol and intended use before comparing methods.
  Verify: R12: agent-only or synthetic references are identified as such; independent labels do not leak from the candidate pipeline.

- [ ] **A09.02 — Freeze disjoint evaluation partitions.**
  Deliver: Separate development/calibration/evaluation by source family or edition as justified; audit shared text/IDs and exclusion counts.
  Verify: R12: leakage and representativeness checks are reported with all denominators, including disagreement and missing labels.

## Phase 2: Evaluation and interpretation

- [ ] **A09.03 — Run baseline and included challengers.**
  Deliver: Evaluate exactness/precision/recall, unsupported matches, omissions, risk-coverage, runtime, memory and reviewer effort against the same reference.
  Verify: R12/R07: raw attempt outcomes, effect estimates, uncertainty and negative findings are retained; no significance-only promotion.

- [ ] **A09.04 — Measure adjudication and transportability.**
  Deliver: Review disagreements independently, quantify label uncertainty, and test changes in source family, role, edition and task.
  Verify: R12: limitations restrict the claim; scientific acceptance does not imply operational or institutional authority.

- [ ] **A09.05 — Preserve eligible research artifacts.**
  Deliver: Reuse the canonical research record and authorised archival pipeline; preserve cleared inputs/outputs with immutable Hugging Face revisions and verified transfers where eligible.
  Verify: R12: private/uncleared assets remain withheld; a storage transfer or DOI is not independent validation.

- [ ] **A09.06 — Accept, reject or narrow the claim.**
  Deliver: Publish a versioned evidence-backed method assessment and map each allowed claim to its actual experiment.
  Verify: R10/R12: engineering library delivery can proceed without claiming unproven scientific performance.

## Phase 3: Independent review and reception

- [ ] **A09.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A09.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [evaluation](../../../docs/evaluation.md), [research-experiments](../../../docs/research-experiments.md). The executable contracts and authored synthetic labels do not supply independent scientific labels, baseline/challenger runs or claim acceptance. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
