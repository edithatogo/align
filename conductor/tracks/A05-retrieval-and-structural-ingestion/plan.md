# A05 — Optional structural ingestion and candidate retrieval

Gate: Optional capability. Prerequisites: A02, A03. Requirements: M05, M10, M25, S01, S02.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: Required only for releases that include ingestion/retrieval. The typed JSON core accepts already extracted inputs without this track.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Reuse and evaluation contract

- [ ] **A05.01 — Qualify existing extraction surfaces.**
  Deliver: Inspect CiteWeft, Sourceright and Searchright neutral contracts; retain existing extraction where supported. List actual document formats, language coverage and source-span requirements.
  Verify: R11/R02(ingestion_contracts): preview maturity is explicit; unsupported formats fail visibly rather than silently losing structure.

- [ ] **A05.02 — Freeze retrieval baselines and candidate budget.**
  Deliver: Retain exact/lexical/TF-IDF/LSA callable baselines; define top-k, recall denominators, difficult negatives and review effort before comparison.
  Verify: R12: retrieval candidates remain proposals; no similarity threshold becomes accepted alignment.

## Phase 2: Optional adapter qualification

- [ ] **A05.03 — Implement only necessary extraction adapters.**
  Deliver: Preserve table hierarchy, headings, source coordinates, OCR uncertainty and actor/action/object/condition relationships.
  Verify: R02(ingestion_contracts): document reordering, partial extraction and lossy OCR carry diagnostics and reliable spans.

- [ ] **A05.04 — Compare existing ranking libraries.**
  Deliver: Evaluate Tantivy or Semsimian only against the bounded baseline; if A06 adopts a backend with ranking, compare that surface before adding a second index.
  Verify: R07/R11/R12: native dependency closure, recall, latency, memory and label cost are recorded; reject no-benefit candidates.

- [ ] **A05.05 — Qualify retrieval isolation.**
  Deliver: Keep optional index/model state separate from canonical assertion storage; key caches by source/edition/method/rights.
  Verify: R02(retrieval_contracts): no-network and absent-index modes preserve core functionality; stale caches cannot resurrect retracted evidence.

- [ ] **A05.06 — Document admission or deferral.**
  Deliver: Record the selected adapter, exact release/commit/features and supported fixtures, or defer with an owner and revisit trigger.
  Verify: R10: only admitted adapters enter supported feature and parity matrices.

## Phase 3: Independent review and reception

- [ ] **A05.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [ ] **A05.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [ingestion](../../../docs/ingestion.md), [retrieval](../../../docs/retrieval.md), and the [existing-provider qualification](../../../docs/ingestion-provider-qualification.md). The separate qualification harness calls the pinned CiteWeft reference model with a rights-cleared Sourceright fixture, checks five native cases, and binds the source, external manifest and lock before and after execution through the existing collector. Its observed scope is partial UTF-8 reference extraction; source-span conversion, hierarchy, PDF/OCR and real retrieval performance retain their own admission gates. Named extraction-provider reception and same-reference retrieval/LSA/recall/review-effort evaluation remain open. The [requirement-to-evidence map](../../../docs/requirements-evidence.md) and [capability map](../../../docs/capability-delivery.md) distinguish implementation from unmet acceptance. Earlier core/foundation green runs do not qualify these new bytes; task markers remain authoritative.
