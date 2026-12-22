# A01 — Reuse, rights and immutable baselines

Gate: Core. Prerequisites: none. Requirements: M05, M06, M07, M26.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Inventory and reference contract

- [x] **A01.01 — Inventory functions and their real callers.**
  Deliver: Create docs/reuse-ledger.md for public-neutral interfaces and a private companion for restricted source identities. Record owner, code revision, tests, licences and retain/wrap/extract/port/defer decisions.
  Verify: R11: trace every proposed extraction to a caller and useful behavior; frozen release copies remain historical oracles, not deletion candidates.

- [x] **A01.02 — Resolve rights for each reused unit.**
  Deliver: Separate code, documents, taxonomies, labels, model assets and outputs; record permission and publication scope. Use synthetic substitutes where rights do not permit transfer.
  Verify: R05/R11: no private identity or text in public fixtures, logs, plans or source; unresolved rights block that asset only.

- [x] **A01.03 — Freeze the original analysis and environment.**
  Deliver: Retain original inputs, lockfiles, methods, outputs and result manifests in their existing authorised location; build a hash inventory and capture runnable reference commands.
  Verify: R03: repeat the historical replay without changing its environment or bytes; missing runtime remains an explicit hold.

## Phase 2: Reusable baseline and upstream handoff

- [x] **A01.04 — Construct small public reference fixtures.**
  Deliver: Add tests/fixtures/reference covering direction, partial matches, no match, unknown, conflict, zero denominators, multiple premises and source editions; document which expectations are independent.
  Verify: R02(reference_contracts): known-positive and known-negative cases pass; no synthetic or agent-only labels are described as an independent gold standard.

- [x] **A01.05 — Choose the cheapest reusable boundary.**
  Deliver: Retain a qualified executable or library adapter initially; compare extraction against duplication by caller count, feature cost and compatibility. Record why each Rust port is necessary.
  Verify: R11: every new generic helper has an existing-code/library comparison and owner; no unsupported production claim for a preview provider.

- [x] **A01.06 — Route reusable defects upstream.**
  Deliver: Attach a minimal reproducible fixture and acceptance to the existing owning repo/track; pin its received revision only after its own tests and Align receiving checks.
  Verify: R10/R11: no second integrator or new parallel issue when an existing compatible candidate owns the change.

## Phase 3: Independent review and reception

- [x] **A01.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A01.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Recorded implementation evidence — 20 December 2026

The checked implementation tasks are supported by the [source-bound local core qualification](../../reviews/2026-12-20-core-local-qualification.json), [bounded guard mutation record](../../reviews/2026-12-20-core-mutation-sensitivity.json), and [reference workload record](../../reviews/2026-12-20-core-benchmark.json), together with the linked implementation contracts. These records identify the exact pre-integration core source; native source identities remain unchanged while the compatible A16 harness is integrated. Those implementation observations preceded the independently verified candidate and receiving evidence now recorded below. Selected retained-consumer acceptance and later maturity gates remain separately owned.

A01.02 is resolved for reused public units, with restricted assets explicitly not transferred. A01.06 required no upstream correction: the unchanged public disposition provider matched all 256 retained-original cases. The selected private function/caller companion and original-runtime frozen baseline replay are now independently verified; see the [public-safe scope and outcome](../../reviews/2026-12-20-retained-reference-replay.json). Later releases, broader methods and actual consumer upstream reception retain their separate gates.

## Received scope — 20 December 2026

The [core receiving record](../../reviews/2026-12-20-core-reception.json) binds the independently reviewed candidate, ordinary protected integration, exact receiving commit, native and Python results, complete source/artifact checks, and actual provider processing. This track is fulfilled at its named foundation/core gate. The original failed attempts and narrower historical observations remain retained. Requirements shared with later hardening, distribution, scientific, consumer or operating tracks retain those later acceptance gates.
