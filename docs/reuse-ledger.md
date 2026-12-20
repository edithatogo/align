# Reuse ledger

Reviewed 20 December 2026. This ledger records selected boundaries and the
evidence needed to receive them. It does not replace the task authority in
[A01](../conductor/tracks/A01-reuse-rights-and-baselines/plan.md), the
[dependency graph](../conductor/dependencies.json), or execution receipts.

## Decisions for the first deterministic slice

| Need and caller | Existing route | Decision | Qualification and rollback |
| --- | --- | --- | --- |
| Domain objects, identifiers, bounds and exact counts | Rust standard library and Align's versioned domain contracts | Implement the domain-specific contract; reuse standard collections and checked arithmetic. | Independent valid/invalid fixtures and stable ordering. Preserve the preceding contract and reject unsupported versions. |
| JSON import/export | `serde` 1.0.230 and `serde_json` 1.0.157 | Use the established serializers; do not implement a JSON parser. | Bound input/output, reject invalid states, test round trips and record the actual locked versions in the receipt. |
| Evidence disposition after Align validates its inputs | Shared [`evidence-gate`](https://github.com/edithatogo/repository-standards/tree/1fea75cea56f0a71a789c62422e32418aff5bcdb/crates/evidence-gate) | Reuse the existing kernel at the reviewed standards revision through its public API. Do not fork its policy. | Compare the complete Boolean contract and ordered reasons; test Align-specific source/scope validation independently. Return to the previous reviewed pin on a failed compatibility check. |
| Independent disposition reference | Public [Python DM02 implementation](https://github.com/edithatogo/rcagent/blob/379669bbe71495bae9542cd4afa04dbd3edf7afc/tools/decision_model_contracts.py) | Retain as a separate reference for the common disposition contract. Its surrounding request, runtime and model framework is not an Align dependency. | Record which original function and revision actually ran. Import or execution failure remains unavailable; never substitute the Rust implementation as its own oracle. |
| Existing mapping behavior | Retained operator-bound implementation, outside this repository | Wrap a narrow callable boundary before any port. Keep its code, identities, data and historical outputs in the authorized private environment. | A public synthetic bridge contract is separate from actual historical replay. See [migration](migration.md) and [rights](rights.md). |
| Typed graph traversal and coverage | Standard ordered maps/sets and a bounded queue | Start with ordinary adjacency/incidence representations. Keep assertion type, direction and premises explicit. | Exhaustive small-graph examples and hand-computable denominator checks. Compare `petgraph` only when a real algorithm or workload makes it useful. |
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

Read-only source inspection identified a small existing standard-library
validation/reproduction boundary and larger graph/retrieval operations with
their own environments. A public bridge must use only Align's neutral protocol.
The operator-owned adapter translates that protocol to the retained callable;
private executable paths, original function identities and source records do
not enter a public fixture or receipt.

The initial migration scope must name its exact function/caller, supported
input subset, old and new revisions, output comparison and rollback in the
private companion before claiming legacy parity. Synthetic fixtures establish
the public contract; they are not a replacement historical corpus.

## Upstream changes

The pinned public disposition provider matched all 256 original cases without any upstream change. No provider defect was identified in that qualified scope; no artificial upstream issue or correction is needed.

No new generic upstream implementation is required merely to add this ledger.
If a material provider defect is reproduced, attach a minimal public or
appropriately private fixture to that provider's existing owning work package.
Receive its fix there, then update Align's immutable pin and rerun the consumer
contract. Do not create a duplicate gate, extraction engine, scheduler or
competing integration writer.

## Acceptance still requiring observation

- A real consumer's shadow comparison and rollback before a caller cutover.
- Verification that no caller needs an adapter before retiring it.
- Exact candidate, review and receiving evidence for each selected dependency.

The owner authorized the required private-source work on 20 December 2026. The selected function/caller companion and frozen original-runtime replay are now independently verified, with unchanged original and replay-copy bytes; see the [public-safe outcome](../conductor/reviews/2026-12-20-retained-reference-replay.json). Later releases and actual consumer migration retain their own evidence. Public fixtures do not substitute for those checks.

See [dependency admission](dependency-admission.md) for the selection record and
[migration](migration.md) for discrepancy handling. These holds do not require
rebuilding optional provider systems or transferring restricted source assets.
