# Dependency decisions and upstream reuse

Reviewed 18 December 2026. These are source observations and adoption decisions, not compilation, benchmark or production receipts. Resolve the latest stable **compatible** release when implementing an actual need; record the resolution date and lock the qualified result. Retain historical environments unchanged. The starter adds no dependencies.

Follow the canonical [Rust dependency standard](https://github.com/edithatogo/repository-standards/blob/main/docs/rust-dependency-selection-standard.md) and [neurosymbolic candidate register](https://github.com/edithatogo/repository-standards/blob/main/profiles/neurosymbolic-backends.json), using the immutable standards revision recorded for implementation. Prefer existing code, standard library operations and established libraries before custom infrastructure. A library's documented capability is not evidence that it meets Align's contracts.

## Reuse and selection matrix

| Need | First route | Alternative and admission condition |
|---|---|---|
| Discovery and receipts | [Searchright's neutral evidence-search contracts/core](https://github.com/edithatogo/searchright/blob/main/README.md) | Reuse the required neutral surface; avoid importing review-specific orchestration or creating another provider engine. Searchright describes a technical alpha; Align needs its own receiving tests. |
| Structural extraction | [CiteWeft](https://github.com/edithatogo/citeweft/blob/main/README.md) and the qualified existing extraction adapter | Preserve original spans, diagnostics and backend provenance. Its scholarly extraction preview does not establish a general competency-document parser. Evaluate Docling/PyMuPDF only for demonstrated format/table gaps, with licence and extraction checks. |
| Citation/source verification | [Sourceright](https://github.com/edithatogo/sourceright/blob/main/README.md) | Improve missing edition/source contracts upstream where warranted. Its technical preview verifies references and provenance, not the truth or authority of a correspondence. |
| Disposition | Shared [evidence-gate](https://github.com/edithatogo/repository-standards/tree/main/crates/evidence-gate) | Reuse compatible precedence and explanation semantics. Align validates evidence, scope, authority and applicability before constructing trusted flags; models cannot supply those flags directly. Prove consumer parity. |
| Typed contracts and errors | Standard library; serde, serde_json and thiserror when needed | Keep stable versioned contracts independent of optional engines. Resolve and record actual features and versions; add no utility dependency without a caller. |
| Graph algorithms | Standard collections or [petgraph](https://docs.rs/crate/petgraph/0.8.3), retaining the existing oracle | Petgraph 0.8.3 was observed. Compare [OxGraph](https://docs.oxgraph.io/oxgraph/getting-started/) only for measured hypergraph or snapshot needs. Its pre-1.0 traits and snapshot ABI are unstable; do not make them Align's durable interchange format. |
| Lexical ranking | Existing exact/LSA adapter, then bounded exact scan | [Tantivy 0.27.0](https://docs.rs/crate/tantivy/0.27.0) was observed; adopt indexing only when corpus size, latency or retrieval quality justifies it. |
| Ontology similarity | Existing comparison, with OAK/Semsimian or OAEI/LogMap as relevant baselines | [Semsimian 0.3.0](https://docs.rs/crate/semsimian/0.3.0) was observed. Its dependency closure includes PyO3, SQLite and cargo-llvm-cov; qualify the actual native build and cost. Similarity does not establish directional entailment. |
| SSSOM, RDF, SHACL and provenance interchange | Versioned JSON first; retain qualified RDFLib/pySHACL where already useful | Compare [PurRDF](https://github.com/Blackcat-Informatics/purrdf) with Oxigraph plus a separately qualified SHACL implementation. Check specification fixtures, source identity, blank-node scope, direction, multiplicity and explicit information loss. Select one needed stack. |
| Constraints and optimisation | Existing Z3/POT reference implementations | Compare z3 or good_lp with an appropriate solver such as HiGHS. Qualify licence/native support, exact witnesses, infeasibility, unsupported cases, unknown and timeout separately. An optimal transport score is not a proof of equivalence. |
| Recursive and compositional reasoning | Existing central candidate register and simple explicit premises | Scallop/Kolibrie need a concrete recursive, differentiable or streaming requirement. Verify support attribution, deletion/retraction and approximation semantics; no universal reasoning engine by default. |
| Model inference | Existing local runtime with pinned assets | Compare Candle, tract, fastembed or [ort](https://docs.rs/crate/ort/2.0.0-rc.15) for the selected model. The observed ort 2.0.0-rc.15 is a prerelease, not an automatic upgrade. Qualify runtime, execution provider, model, tokenizer and numerical behaviour together. |
| Incremental computation | Full recomputation and content hashes | [Salsa](https://docs.rs/salsa/latest/salsa/) only after a measured bottleneck and complete replay/retraction parity. Retain full recomputation as the independent reference. |
| Columnar interchange and queries | Existing Arrow/Parquet or CSV/JSON adapter | DuckDB/Polars are optional for actual consumer queries. No mandatory database, vector database or lakehouse. Preserve source lineage and loss accounting. |
| Tests and measurements | Canonical harness plus native Cargo checks | Proptest for important invariants/metamorphic relationships; Criterion for measured bottlenecks; cargo-mutants and cargo-fuzz for material behavioural/parser risk. Use reviewed fixtures and one canonical receipt rather than duplicate harnesses. |

## Version observations and limits

- [Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) is the latest release listed in the [official release index](https://blog.rust-lang.org/releases/) at this review. Use the same exact toolchain in reproducibility checks locally and in CI. A floating stable lane can observe compatibility; it does not replace the pinned lane or establish the minimum supported Rust version.
- Current indexed [PurRDF API documentation](https://docs.rs/purrdf/latest/purrdf/) reported 5.1.2, while another cached response showed 4.0.2 and the version-specific page could not be retrieved. Treat 5.1.2 as an observed candidate pending registry/source resolution, not an adopted or qualified version. The upstream 5.x documentation includes text ranking, vector retrieval and fusion: if selected for RDF, compare those surfaces before adding parallel retrieval infrastructure.
- OxGraph's official documentation was accessible, but its GitHub source endpoint was unavailable in this review. Source accessibility, exact release, provenance and build qualification remain admission requirements. OxGraph and Oxigraph are different projects.
- The shared [evidence-gate manifest](https://github.com/edithatogo/repository-standards/blob/main/crates/evidence-gate/Cargo.toml) declares version 0.1.0, Apache-2.0, Rust 1.74 and `publish = false`. A reviewed immutable git dependency needs an explicit source-policy allowance. Registry distribution requires upstream publishing readiness or another reviewed compatible distribution route; do not silently copy the gate or assume an unpublished git dependency can be published transitively.
- None of these observations authorises broad dependency upgrades in frozen analyses. Candidate versions must be checked again at admission; do not infer current availability from this document indefinitely.

## Admission record and ownership

Reuse the central decision-ledger and receipt conventions. For each actual adoption, record the need, existing alternative, owning repository, exact source/version, features, lockfile, toolchain/MSRV, dependency closure, advisories/licences, platform/native requirements, contract results, relevant resource budgets and rollback. Distinguish provider evidence from Align's receiving evidence. Record retain/reject/defer decisions as well as adoption; a source review alone never completes a gate.

| Owner | Required outcome |
|---|---|
| A01 / A02 | Function-level reuse and rights inventory; callable bridge before selective porting; explicit schema and caller compatibility. |
| A03 / A05 / A06 | Gate, extraction/retrieval and interchange contracts qualified for actual use, including negative cases and visible loss. |
| A07 / A13 | Differential and shadow consumer evidence; versioned analysis-impact report and rollback before cutover. |
| A16 | Reproducible checks and exact-revision receipts; meaningful test selection and recorded failures/skips. |
| A17 | Licence, advisory, source, privacy and supply-chain assessment for code, model assets and transitive/native dependencies. |
| A18 | Canonical dependency maintenance, drift detection and bounded recovery; one updater/writer, no parallel maintenance controller. |
| A19 | Public API/SemVer and publishing eligibility, including upstream unpublished crates, packaging and clean consumer installation. |
| A20 | Default/optional feature combinations, supported platforms, resource budgets and performance evidence. |
| A21 | Accurate dependency/model status, attribution, source rights and FAIR metadata where applicable; no preview described as production. |
| A22 / A15 | Operational observation, upgrade/requalification and retirement policy; maturity claim only after the applicable evidence is received. |

Opportunistic fixes belong in the provider's existing track: record the observed need, make one scoped upstream change, obtain independent review and receiving evidence, then pin the accepted revision. Avoid speculative cross-repository refactoring. The deterministic core must remain usable without model assets, network access or optional native inference libraries.

## Model and frontier admission

Useful challengers are layout/OCR for demonstrated extraction gaps; NER for actors/actions/conditions and spans; sparse/dense retrieval and rerankers for candidate recall; directional NLI for contradiction and scope; and calibrated selective prediction or active learning for review allocation. Graph learning needs sufficient independent labels and an informative baseline. World models need a separately demonstrated sequential decision problem. These are candidates, not required services or established improvements.

A10/A14 must separate fixture qualification, independent evaluation, shadow observation and operational admission. Pin assets and preprocessing, retain unsupported/unknown/abstain outcomes, test role/action/negation and source-edition shifts, and measure review effort and cost alongside accuracy. No model-generated result grants authority or bypasses the canonical controller. A09/A14 scientific claims need preregistered baselines, independent source-family or edition holdouts, uncertainty estimates, negative findings and reproducible comparisons. A new combination of libraries is not evidence of frontier performance.

Changes to extraction, ranking, model assets, numeric algorithms or dependency behaviour require an explicit impact assessment. Preserve historical inputs, locks and outputs; produce a new result version for meaningful changes, investigate discrepancies, and retire the old path only after consumer migration and rollback evidence.


## Rust maturity adoption record (22 December 2026)

| Crate | Version / features | Decision | Rationale |
|---|---|---|---|
| `tracing` | `0.1.45` (`default-features = false`, `std`, `attributes`) | **Adopted** | Privacy-safe structured diagnostics across `contracts`, `evidence`, `graph`, and `lineage`; verified by `tests/logging_contracts.rs` subscriber capture test asserting zero raw text leakage. |
| `tracing-subscriber` | `0.3.24` (`dev-dependencies`: `fmt`, `json`, `std`) | **Adopted (dev/test)** | Captures structured JSON `tracing` events in `tests/logging_contracts.rs` without adding subscriber runtime weight to library consumers. |
| `thiserror` | `2.0.21` | **Adopted** | Derives `std::error::Error` and `Display` on `ContractError` while preserving exact `const fn new`, `const fn code`, and privacy-safe `Debug` contracts. |
| `petgraph` | `0.8.3` (`default-features = false`, `stable_graph`) | **Adopted** | Implements deterministic `structural_diagnostics` (`tarjan_scc` cycle groups) in `src/graph.rs` alongside the exact N:M all-premises `traverse` oracle. |
| `polars` | `0.55.2` | **Deferred (align)** | `align` has no tabular dataframe workload in its core documentary alignment kernel and CI enforces `--all-features` on every PR; `polars` is adopted behind an optional `tabular` feature in `digitalequity` where Silver/Gold Parquet/Arrow tables are core. Revisit if `align` adds an opt-in columnar export adapter. |
