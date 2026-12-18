# A06 — semantic and storage interoperability

Status: planned; no completed tasks asserted. Prerequisites: A02, A03. Requirements: M08, M10, S03, S04. Work package: WP-A06. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A06.01 Use native JSON as first canonical store; freeze schemas and test lossless record round-trip and deterministic hashing.
- [ ] A06.02 Compare PurRDF SSSOM+SHACL+RDF with existing RDFLib/pySHACL oracle and Oxigraph+separate SHACL path; check upstream licences, features, W3C fixtures and unsupported cases.
- [ ] A06.03 Select one qualified adapter; implement SSSOM/SKOS and PROV exports with explicit sidecar for context and N:M groups, mapping loss report; no invented interchange standard.
- [ ] A06.04 Test exact typed round-trips and deliberate malformed shapes, duplicate identity, missing source and dangling edge cases; real native execution required.
- [ ] A06.05 Use CSV/JSON by default; compare Arrow/Parquet via existing tooling only if a consumer needs columnar exchange; verify nullable fields and full reconstruction.
- [ ] A06.06 Use CASE/OSCAL adapters only on real named consumer; reject unsupported predicates and authority inflation; do not ship database, lakehouse or parallel RDF engine.

## Phase 2: review and reception

- [ ] A06.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
