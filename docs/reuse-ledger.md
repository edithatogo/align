# Reuse ledger

Reviewed 20 December 2026 after [public core reception](../conductor/reviews/2026-12-20-core-reception.json).
This ledger records selected boundaries and their qualification or remaining
receiving requirements. It does not replace the task authority in
[A01](../conductor/archive/A01-reuse-rights-and-baselines/plan.md), the
[dependency graph](../conductor/dependencies.json), or execution receipts.

## Decisions for the first deterministic slice

| Need and caller | Existing route | Decision | Qualification and rollback |
| --- | --- | --- | --- |
| Domain objects, identifiers, bounds and exact counts | Rust standard library and Align's versioned domain contracts | Implement the domain-specific contract; reuse standard collections and checked arithmetic. | Independent valid/invalid fixtures and stable ordering. Preserve the preceding contract and reject unsupported versions. |
| JSON import/export | `serde` 1.0.230 and `serde_json` 1.0.157 | Use the established serializers; do not implement a JSON parser. | Bound input/output, reject invalid states, test round trips and record the actual locked versions in the receipt. |
| Evidence disposition after Align validates its inputs | Shared [`evidence-gate`](https://github.com/edithatogo/repository-standards/tree/1fea75cea56f0a71a789c62422e32418aff5bcdb/crates/evidence-gate) | Reuse the existing kernel at the reviewed standards revision through its public API. Do not fork its policy. | Compare the complete Boolean contract and ordered reasons; test Align-specific source/scope validation independently. Return to the previous reviewed pin on a failed compatibility check. |
| Independent disposition reference | Public [Python DM02 implementation](https://github.com/edithatogo/rcagent/blob/379669bbe71495bae9542cd4afa04dbd3edf7afc/tools/decision_model_contracts.py) | Retain as a separate reference for the common disposition contract. Its surrounding request, runtime and model framework is not an Align dependency. | Record which original function and revision actually ran. Import or execution failure remains unavailable; never substitute the Rust implementation as its own oracle. |
| Selected existing consumer check | Retained analytical reference and Align's existing source-integrity API, outside this repository | Implement the complete selected native calculation while preserving the original reference and default behavior. Keep source, identities, data and historical outputs in the authorized private environment. | Exact comparison, failure, preservation and rollback qualification passed. Complete-checkout caller verification, supported predecessor access and required checks passed; independent review accepted actual protected receiving for the registered slice. See [migration](migration.md), [cleared native-consumer status](../conductor/reviews/2026-12-20-native-consumer-status.json) and [rights](rights.md). |
| Typed graph traversal, coverage and topology | Standard ordered maps/sets, bounded queue and `petgraph` 0.8.3 | Retain bounded ordered adjacency/incidence representations for multi-premise traversal; use `petgraph::algo::tarjan_scc` for SCC/cycle diagnostics and network topology projections. | Exhaustive small-graph examples, hand-computable denominator checks and topology component tests. |
| Plan, ownership, receipts and maintenance | Pinned `repository-standards` implementations | Invoke canonical validators and controllers; do not create another orchestration system. | Verify producer identity and Align receiving behavior. Preserve the old reviewed pin and disabled runtime until its own commissioning is accepted. |

The public shared gate exposes `GateInput`, `gate_disposition` and
`explain_disposition`. Its manifest declares version `0.1.0`, `Apache-2.0`, a
Rust `1.74` compatibility target, no dependencies and `publish = false`.
These are source observations. Native execution on Align's qualified toolchain,
consumer validation and distribution eligibility are different checks.

The [public reference fixture](../tests/fixtures/reference/README.md) preserves
the original Python source and Apache license unchanged, with upstream blob
identities and source digests. Its replay helper executes only the original
disposition function on all 256 Boolean inputs. The helper does not qualify the
provider's other functions or private historical mapping results.

## Conditional providers

| Capability | Existing provider to examine first | Present decision and revisit condition |
| --- | --- | --- |
| Source discovery | [Searchright](https://github.com/edithatogo/searchright) neutral evidence-search contracts | Defer from the first typed-JSON core. Revisit when a named ingestion consumer needs discovery. |
| Document extraction | [CiteWeft](https://github.com/edithatogo/citeweft) and an existing qualified extraction adapter | Retain supported extraction outside the core. Revisit only for an actual format, hierarchy or span-preservation gap. |
| Source verification | [Sourceright](https://github.com/edithatogo/sourceright) | Reuse source/edition receipts where their semantics fit. Source verification does not establish correspondence truth or review authority. |
| Indexes, retrieval and models | Exact matching and optional PurRDF 5.1.2 lexical search | A05 adds a bounded candidate-search adapter; no replacement index or tokenizer. Retained TF-IDF/LSA comparison, labelled recall/review effort and real model admission still require their own datasets/execution. No required network or inference runtime. |
| Semantic storage and interchange | Versioned JSON and optional PurRDF 5.1.2 components | A06 adds canonical-companion SSSOM/RDF projections and a fixed SHACL profile. Columnar engines, databases and general shape/query execution remain deferred until a named caller needs them. |
| Parallelism, caching and incremental computation | Full deterministic replay and small process-local content caches | A12 adds bounded disposable memoisation with full replay as oracle and current authority checks on every hit. Existing uninstrumented benchmark compares both paths. Rayon, Salsa and external caches remain conditional on a measured unmet budget. |

A linked provider is not an adopted dependency. Before adoption, inspect the
exact current compatible release, license, required features, native surface,
actual caller and Align receiving tests. The earlier comparison document is a
decision aid, not a perpetual version lock.

## Function-level reference boundary

The reuse inventory identified a bounded existing validation/reproduction
boundary and broader methods with their own qualification requirements. The
received selected native implementation calculates that complete supported check and reuses
Align's existing source-integrity API. Its explicit consumer route runs before
retained derivation and fails without fallback. Align's public process bridge
continues to expose only the neutral reference protocol. Private executable
paths, original function identities and source records do not enter a public
fixture or receipt.

Each selected migration scope names its exact function/caller, supported input
subset, old and new revisions, output comparison and rollback in the private
companion before comparisons. Synthetic fixtures establish the public contract;
they are not a replacement historical corpus. The selected native comparison
preserves exact output bytes, ordering, missingness and meaningful changed-input
behavior. The original default and frozen analytical reference remain supported.
The earlier transport qualification remains historical evidence; engineering
parity does not grant scientific acceptance.

## Upstream changes

The pinned public disposition provider matched all 256 original cases without any upstream change. No provider defect was identified in that qualified scope; no artificial upstream issue or correction is needed.

No new generic upstream implementation is required merely to add this ledger.
If a material provider defect is reproduced, attach a minimal public or
appropriately private fixture to that provider's existing owning work package.
Receive its fix there, then update Align's immutable pin and rerun the consumer
contract. Do not create a duplicate gate, extraction engine, scheduler or
competing integration writer.

## Accepted retirement and remaining boundaries

- The registered native consumer check passed complete-checkout qualification,
  required upstream checks and independent protected receiving acceptance.
- Complete-checkout evidence establishes required-caller migration and accessible
  predecessor rollback. Obsolete temporary relay files and their active route are
  removed from the received selected scope. That temporary route was never
  separately received or deployed.
- The original default, build/seal and frozen reference paths remain supported.
- Broader methods, package consumers and platforms require their own exact
  candidate, review and receiving evidence.

The [cleared native-consumer status](../conductor/reviews/2026-12-20-native-consumer-status.json)
records only the permitted generic scope and outcome. Restricted source,
runtime, comparison and review details stay in their authorized environment.
Public fixtures do not substitute for those checks. A07 is accepted only for the
registered native check; the earlier public core and transport records retain
their original source and scope.

See [dependency admission](dependency-admission.md) for the selection record and
[migration](migration.md) for discrepancy handling. These holds do not require
rebuilding optional provider systems or transferring restricted source assets.
