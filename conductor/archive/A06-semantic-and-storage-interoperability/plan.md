# A06 — Optional semantic and storage interoperability

Gate: Optional capability. Prerequisites: A02, A03. Requirements: M08, M10, M19, S03, S04.

Read [acceptance recipes](../../acceptance-recipes.md), [maturity criteria](../../maturity.md) and [standards applicability](../../standards-applicability.md). The plan is the task authority; dependency readiness is in `conductor/dependencies.json`. New targets below must be implemented before their commands can pass. All acceptance tasks remain open until their own evidence is received.

Conditional dependencies: Required only for each exported/imported format actually shipped; no whole-track prerequisite for core parity or the first release.

Owner: the selected work-package integrator; implementation has one writer, independent review is read-only, and external commissioning/reception belongs to the existing authorised owner. Select only a bounded implementation phase for an agent cycle. Protected plan markers are controller-owned; live settings and acceptance decisions are not model actions.

## Phase 1: Interchange scope

- [x] **A06.01 — Keep canonical JSON authoritative initially.**
  Deliver: Specify information-preserving import/export fields, schema versioning, blank/unknown handling and loss diagnostics in docs/interchange.md.
  Verify: R02(interchange_contracts): round-trip equality holds for supported information; unsupported semantics produce explicit loss reports.

- [x] **A06.02 — Compare qualified upstream semantic stacks.**
  Deliver: Compare existing RDFLib/pySHACL with required PurRDF or Oxigraph surfaces; verify registry/source version, SHACL features, licence and native execution.
  Verify: R11: choose one necessary backend; an RDF store is not automatically a complete SHACL validator.

## Phase 2: Optional format qualification

- [x] **A06.03 — Implement selected SSSOM/SKOS/PROV mapping.**
  Deliver: Preserve predicates, mapping direction, provenance and review status; refuse forced exact-match assertions.
  Verify: R02(interchange_contracts): selected upstream format/schema validators and loss-aware round trips pass actual examples.

- [x] **A06.04 — Qualify RDF/SHACL behavior natively.**
  Deliver: Add relevant positive and negative shape fixtures, typed literals, missing fields and provenance associations.
  Verify: R02(semantic_validation): actual native engine tests pass; serialization or import success alone does not prove validation.

- [x] **A06.05 — Add columnar or domain interchange only for a consumer.**
  Deliver: Compare Arrow/Parquet/CASE/OSCAL adapters when a named consumer demonstrates a need; qualify ABI/null/order/units and retained metadata.
  Verify: R02(interchange_contracts)/R07: no mandatory lakehouse or duplicate storage backend; unsupported combinations remain excluded.

- [x] **A06.06 — Publish optional adapter support boundaries.**
  Deliver: Document tested versions and loss cases; use stable JSON export for recovery and preserve historic exports.
  Verify: R10/R08: consumer can remove an adapter without making stored core results uninterpretable.

## Phase 3: Independent review and reception

- [x] **A06.07 — Review and repair the exact candidate.**
  Deliver: Run applicable recipes, preserve failures, obtain a fresh independent read-only review and fix material findings on the same compatible candidate.
  Verify: R10: actual command/test/fixture identities and review findings bind to the candidate; remaining holds are named, never converted to pass.

- [x] **A06.08 — Receive and reconcile the owned scope.**
  Deliver: Verify ordinary protected checks and receiving-main evidence, reconcile affected requirements/DAG and linked issue, then archive only fulfilled acceptance under Conductor.
  Verify: R00/R10: record exact receiving commit and receipts; future recurring maintenance remains open and optional deferrals are explicit.

## Evidence and stop conditions

Every task uses the receipt contract in R10: exact source/candidate/receiving identities, actual argv or bounded observation procedure, timestamps, toolchain, inputs/configuration/seed, raw-output digests, pass/fail/skip/unknown and reviewer disposition. Keep private evidence in its authorised store with public-safe references. Unmet required criteria stay unchecked. Conditional research can be explicitly deferred; an unavailable required capability cannot be marked complete.

## Expanded implementation candidate — 20 December 2026

The existing WP-CORE-IMPLEMENTATION integrator owns the bounded expanded candidate. Current artifacts: [interchange](../../../docs/interchange.md), [semantic differential](../../../docs/semantic-differential.md), and [2026-12-22-a05-a06-a09-a19-review.json](../../reviews/2026-12-22-a05-a06-a09-a19-review.json). The RDFLib/pySHACL differential (22 cases, 8 reader controls, 12-triple oracle) runs in the deep CI lane; columnar storage engines remain conditional on an actual consumer need. Received on `main` at `42d3ea692620803631c8ce57d94ce5f9d9d87839` (PR #15); see [2026-12-22-hardening-optional-receiving-observation.json](../../reviews/2026-12-22-hardening-optional-receiving-observation.json).
