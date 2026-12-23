# A10 — Optional model challengers and selective prediction

Gate: Optional model. Prerequisites: A05, A09. Requirements: M25, M26, S02, S05, S06.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Candidate selection

- [x] **A10.01 — Audit existing model and runtime contracts.**
  Deliver: Reuse existing qualified models_lang/provider adapters where suitable; compare current local runtimes and exact model licences, revisions and asset digests.
  Verify: R11/R12: no mandatory inference runtime, cloud service, auto-download or new account credential in the core.

- [ ] **A10.02 — Select model classes for demonstrated errors.**
  Deliver: Consider layout/OCR, entity/relation extraction, sparse/dense retrieval, rerankers, directional NLI and constrained small-language-model outputs only for a measured baseline gap.
  Verify: R12: freeze each selected arm and reject speculative model classes; world models require a separate real sequential decision problem.

## Phase 2: Evaluation and controlled admission

- [x] **A10.03 — Test structured output and role-sensitive negatives.**
  Deliver: Bind outputs to verifiable spans; cover actor swaps, negation, exceptions, uncertain roles, conflicting sources and unsupported full matches.
  Verify: R02(model_contracts): schema-valid hallucinations still fail evidence checks; model prose cannot create authority.

- [ ] **A10.04 — Calibrate selective referral.**
  Deliver: Choose thresholds on held-out groups, record exchangeability assumptions for conformal methods and test distribution shift explicitly.
  Verify: R12: report risk/coverage, abstention and review cost; no universal safety guarantee from calibration.

- [ ] **A10.05 — Compare usefulness and cost.**
  Deliver: Measure independent error reduction and review effort against deterministic and cheaper upstream baselines on comparable hardware.
  Verify: R07/R12: predeclared utility/risk/resource budgets pass or the arm is rejected/deferred.

- [ ] **A10.06 — Commission a bounded optional model.**
  Deliver: Record candidate, fixture-qualified, independently-evaluated, shadow-observed and operationally-admitted transitions; verify cancellation, asset absence and deterministic vetoes.
  Verify: R05/R14: exact model/device/runtime/license tuple is admitted; monitor drift and document fallback/retirement without altering previous analyses.

## Phase 3: Independent review and reception

- [ ] **A10.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A10.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [models](../../../docs/models.md), [evaluation](../../../docs/evaluation.md). Structured proposal contracts do not install or admit a model. Real calibration, runtime/device/cost and shadow observations remain separate. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.

## A10 candidate refinement — 23 December 2026

Under the existing A10.02–A10.06 candidate, calibration and review gates, evaluate LFM3-1.7B and optionally LFM3-VL-2B only as source-linked selective proposal generators after a demonstrated baseline gap. DFlash2/DSpark are distinct, optional decoder/runtime configurations of the same target, not additional semantic model families. Reuse [models_lang qualification](https://github.com/edithatogo/models_lang/pull/33) and [Repository Standards profile proposal](https://github.com/edithatogo/repository-standards/pull/656); qualify actual target/drafter/device tuples upstream rather than duplicate adapters.

Compare the existing deterministic/lexical/encoder and unaccelerated target arms with the candidate on frozen, independent requirements/competency/terminology fixtures. Measure reviewed correspondence precision/recall, evidence-span correctness, unsupported claims, abstention and risk–coverage, reviewer effort and whole-task latency/cost. Preserve the exact source, edition and actor/role/negation boundaries; no model can confer authority or override a deterministic veto. Select the simplest adequate arm or defer. Preserve current task IDs, A05/A09 prerequisites, acceptance recipes, review and receiving gates. This is a planning refinement only; no task is checked or model/runtime admitted.
