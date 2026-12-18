# A10 — model challengers and selective prediction

Status: planned; no completed tasks asserted. Prerequisites: A05, A09. Requirements: S02, S05, S06. Work package: WP-A10. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A10.01 Audit existing model runtimes, inference contracts, weight licences and hardware; prefer current qualified local adapter; compare Candle, ORT (prerelease caveat), tract or fastembed only when needed.
- [ ] A10.02 Freeze compact NLI, span/relation extraction, multilingual sparse+dense/late interaction, cross-encoder and structured-output small LLM arms; reuse existing runtimes, model assets and prompts where licensed.
- [ ] A10.03 Include hard negatives, asymmetric entailment, role swaps, actor ambiguity, negation, exceptions and unsupported full matches; test citation-to-span binding and deterministic veto.
- [ ] A10.04 Calibrate referral thresholds on held-out calibration groups, compare conformal/selective risk under stated exchangeability, report shift failure and abstention costs; no guaranteed safety claim.
- [ ] A10.05 Measure out-of-domain precision, recall, risk-coverage, runtime, memory, cost and reviewer effort vs A09; predeclare utility/risk budgets.
- [ ] A10.06 Admit a model only if exact model/device/revision/licence/receipt and incremental benefit pass; record negative trials; keep deterministic core independent of model runtime.

## Phase 2: review and reception

- [ ] A10.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
