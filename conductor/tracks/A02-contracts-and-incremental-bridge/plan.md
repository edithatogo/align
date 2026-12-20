# A02 — Typed contracts and incremental bridge

Gate: Core. Prerequisites: A00, A01. Requirements: M05, M08, M09, M10, M19, M26.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: None.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Contract design

- [x] **A02.01 — Define the smallest domain-neutral model.**
  Deliver: Specify versioned framework, edition, requirement, evidence span, proposed correspondence and review decision in docs/contracts.md; reuse suitable existing contract types.
  Verify: R02(contracts): round-trip tests cover IDs, direction, N:M premises, applicability, uncertainty, source revision and rights.

- [x] **A02.02 — Define compatibility and invalid states.**
  Deliver: Specify missing/unknown/not-applicable/negative distinctions, stable errors, string/number bounds, schema versions and deterministic ordering.
  Verify: R02(contracts): malformed/duplicate IDs, unknown schema versions, invalid spans and non-finite numbers fail visibly without guessing.

## Phase 2: Implementation and migration boundary

- [x] **A02.03 — Implement a minimal Rust facade.**
  Deliver: Add only selected serde/serde_json/thiserror dependencies when the contract needs them; expose borrowed or owned types deliberately and keep a single crate until a real boundary warrants more.
  Verify: R01/R02(contracts): minimal default build has no inference, Python, database or network dependency.

- [x] **A02.04 — Wrap the existing callable implementation.**
  Deliver: Implement the retained bridge with explicit protocol/version, bounded input/output, timeout, cancellation and typed failure. Keep private executables and paths outside public distribution.
  Verify: R02(bridge_contracts): missing runtime, bad output, truncated data and timeout do not fall back to apparently successful empty mappings.

- [x] **A02.05 — Add a small consumer example.**
  Deliver: Provide examples/documentary_map.rs using only synthetic fixtures; show proposed versus reviewed records and the receipt references.
  Verify: R01/R08: example builds and docs execute against the public API without live services.

- [x] **A02.06 — Replace bootstrap-only coverage handling.**
  Deliver: When the first executable Rust function lands, remove the exact-source empty guard and connect locked LLVM measurement, retained report and separate OIDC processing via the existing canonical consumer pattern.
  Verify: R04/R06: nonzero source/line inventory and actual tests are observed; no bootstrap exemption survives executable source.

## Phase 3: Independent review and reception

- [x] **A02.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A02.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Recorded implementation evidence — 20 December 2026

The checked implementation tasks are supported by the [source-bound local core qualification](../../reviews/2026-12-20-core-local-qualification.json), [bounded guard mutation record](../../reviews/2026-12-20-core-mutation-sensitivity.json), and [reference workload record](../../reviews/2026-12-20-core-benchmark.json), together with the linked implementation contracts. These records identify the exact pre-integration core source; native source identities remain unchanged while the compatible A16 harness is integrated. Those implementation observations preceded the independently verified candidate and receiving evidence now recorded below. Selected retained-consumer acceptance and later maturity gates remain separately owned.

## Hosted qualification — 20 December 2026

The [source-bound hosted evidence](../../reviews/2026-12-20-core-hosted-qualification.json) records the tested merge commit, complete suite inventories, unpublished-source dependency policy, privacy checks, retained LLVM/Python reports, and separately observed provider processing. The [control observation](../../reviews/2026-12-20-core-control-observation.json) records the real candidate and required-check enforcement. These observations support the execution tasks; exact final review and receiving outcomes are now recorded in the receiving evidence below.

## Received scope — 20 December 2026

The [core receiving record](../../reviews/2026-12-20-core-reception.json) binds the independently reviewed candidate, ordinary protected integration, exact receiving commit, native and Python results, complete source/artifact checks, and actual provider processing. This track is fulfilled at its named foundation/core gate. The original failed attempts and narrower historical observations remain retained. Requirements shared with later hardening, distribution, scientific, consumer or operating tracks retain those later acceptance gates.
