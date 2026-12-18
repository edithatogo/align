# Dependency decisions and upstream reuse

Source inspection is not qualification; latest stable *compatible* releases are resolved and locked at implementation, not asserted solely from docs. Use central [Rust selection](https://github.com/edithatogo/repository-standards/blob/main/docs/rust-dependency-selection-standard.md) and [neurosymbolic candidates](https://github.com/edithatogo/repository-standards/blob/main/profiles/neurosymbolic-backends.json). Reuse existing implementation first, then compare dependencies against exact behavior, license, MSRV, transitive closure, native execution, latency, memory and rollback. No new dependencies in the starter.

| Need | First route | Challenger / gate |
|---|---|---|
| Discovery and receipts | Searchright/evidence-search contracts | No competing provider engine |
| Structural extraction | CiteWeft and qualified existing extraction adapter | Docling/PyMuPDF for needed tables only; keep private data local and verify licence |
| Citation/source verification | Sourceright | Upstream improvements where source edition contracts missing |
| Disposition | [evidence-gate](https://github.com/edithatogo/repository-standards/tree/main/crates/evidence-gate) | Pin compatible git revision; no duplicate gate; prove parity; provider publish=false means adapter or reviewed git dependency with explicit source allowlist until distributable |
| Contracts | serde, serde_json, thiserror where warranted | std before new utility; actual resolution then pin |
| Graph algorithms | std / petgraph, existing reference oracle | [petgraph](https://github.com/petgraph/petgraph) stable 0.8 series; trunk transition not an automatic upgrade; [oxgraph](https://github.com/oxgraph/oxgraph) only measured hypergraph need |
| Lexical ranking | Existing exact/LSA adapter then exact scan | [Tantivy 0.27.0](https://docs.rs/crate/tantivy/0.27.0) BM25 if corpus warrants indexing |
| Ontology similarity | [Semsimian 0.3.0](https://docs.rs/crate/semsimian/0.3.0), OAK, established OAEI/LogMap baseline | Ontology similarity is not requirement entailment |
| SSSOM, RDF, SHACL | Compare [PurRDF 5.1.2](https://docs.rs/purrdf/5.1.2/purrdf/) vs existing RDFLib/pySHACL or Oxigraph + qualified SHACL | PurRDF consolidates codecs and validation; test spec fixtures and loss, not both stacks by default |
| Constraints and optimisation | Existing Z3/POT oracle | z3, good_lp + suitable solver; compare unsupported/unknown/timeout, exact witness and license |
| Recursive reasoning | Existing central candidate registry | Scallop/Kolibrie only explicit recursive/differentiable/streaming need; no universal engine |
| Inference | Existing local runtime and pinned model assets | Candle, tract, fastembed; [ort 2.0.0-rc.15](https://docs.rs/crate/ort/2.0.0-rc.15) is prerelease, not automatic adoption |
| Incremental | Full recompute and content hashes | [Salsa](https://docs.rs/salsa/latest/salsa/) only measured need and complete replay equivalence |
| Columnar interchange | Existing Arrow/Parquet or CSV/JSON | Optional DuckDB/Polars for actual consumer queries, not mandatory storage |
| Tests and metrics | Central harness + native cargo | proptest, criterion, cargo-mutants, cargo-fuzz when risk warrants; one canonical receipt |

For each upstream opportunity, record evidence and owner in the owning repository's existing track, one coherent PR, independent review/receiving evidence; then pin that accepted revision. Do not refactor across repositories speculatively. A01 owns actual function-level reuse ledger; A08 owns actual resolved dependency and assurance receipt. Keep historical environments unmodified.
