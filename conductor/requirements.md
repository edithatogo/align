# MoSCoW requirements

Must means required at its named acceptance gate, not that every gate blocks the first implementation. Should means selected or explicitly deferred with an owner and revisit condition. Could is optional research. Won't is excluded. Track plans name deliverables and acceptance recipes; no requirement is claimed fulfilled by writing this document.

The [maturity criteria](maturity.md) separate foundation, core, hardening, release, consumers, operational commissioning and sustained support. An optional feature becomes subject to all applicable Must controls when included in a supported release. An unmet applicable Must remains open. The received A00–A04 scope is recorded in the [core receiving evidence](reviews/2026-12-20-core-reception.json). The registered A07 native check has separate [cleared consumer receiving acceptance](reviews/2026-12-20-native-consumer-status.json), with exact restricted receipts retained privately. A requirement shared with later tracks is not globally complete from its foundation/core implementation alone.

| ID | Priority | Requirement | Acceptance gate | Owning tracks |
|---|---|---|---|---|
| M01 | Must | Adopt canonical standards and begin estate enrollment from inception; receive cumulative maintenance through its existing owner | Foundation; operations | A00 A18 A15 |
| M02 | Must | Initial one-command native/plan checks at foundation; full deterministic seeds, drift/security and authentic receipts at hardening | Foundation; hardening | A00 A16 A15 |
| M03 | Must | Bounded Conductor implementation/check/review/repair, one writer, scoped runtime, durable attempts and exact head/main checks | Agentic commissioning | A00 A18 A22 A15 |
| M04 | Must | Security, source rights, licence choice, privacy, community and release gates at their applicable stages | Foundation; release | A00 A17 A19 A21 A08 A15 |
| M05 | Must | Reuse existing code/contracts and improve canonical providers opportunistically instead of duplicating them | Core; consumers | A01 A02 A05 A13 |
| M06 | Must | Preserve historical analyses, environment/input/output oracles and restricted source rights | Migration; research | A01 A07 A09 A13 |
| M07 | Must | Incremental independently checked migration with a retained callable baseline and per-slice rollback | Migration | A01 A07 |
| M08 | Must | Typed versioned requirements/evidence/assertions and loss-aware serialization | Core | A02 A04 A06 |
| M09 | Must | Explicit direction, applicability, unknown/negative distinction, uncertainty and review authority | Core | A02 A03 |
| M10 | Must | Deterministic validity, fail-visible errors and bounded input/work/output/cancellation/unsupported states | Core; hardening | A02 A03 A04 A05 A06 A11 A16 A20 |
| M11 | Must | Reuse shared evidence-gate where meanings match after independently validating its input flags | Core | A03 |
| M12 | Must | Exact denominator-aware coverage, typed graph paths and explicit missingness; no implied equivalence | Core; parity | A04 A07 |
| M13 | Must | Versioned result/claim differences, retraction, independent checks and rollback without overwriting prior analysis | Migration; operation | A03 A07 A08 A09 A12 A13 A22 A15 |
| M14 | Must | Rust-first consumable library with minimal offline core; separate build/validation from publication | Release | A08 A13 A19 A15 |
| M15 | Must | Independent evaluation for new scientific performance/equivalence claims, with uncertainty and leakage controls | Scientific claim | A09 A14 |
| M16 | Must | Stage-specific maturity and standards applicability; distinguish configured/executed/verified/operational | Every gate | A00 A08 A15 |
| M17 | Must | Independent contracts and appropriate property/metamorphic/mutation/fuzz/useful coverage evidence | Hardening | A16 A08 |
| M18 | Must | Concrete trust/privacy model, supply-chain policy, native alerts and least-privilege workflow controls | Hardening | A17 A08 |
| M19 | Must | API/schema/version/MSRV/error compatibility, feature isolation and documented deprecation/migration | Release | A02 A06 A19 A08 |
| M20 | Must | Declared platform support, actual native execution, workload/resource budgets and failure recovery | Hardening | A04 A20 A08 |
| M21 | Must | Real package/install evidence, SBOM/provenance, repeated-build comparison and rollback/revocation | Distribution | A19 A08 A15 |
| M22 | Must | Accurate product/API docs, inherited community controls, accessible actual interfaces and support metadata | Release | A21 A08 |
| M23 | Must | Support/security ownership, observed maintenance, retention/restore, incident exercises and supported-version lifecycle | Sustained operation | A22 A15 |
| M24 | Must | Canonical conformance, dependency/issue/alert/PR/conflict/health observation with one owner and evidence-preserving recovery | Operations | A00 A16 A18 A22 A15 |
| M25 | Must | Any model/formal role has licence/runtime/device/source evidence, task-specific negatives, calibrated limits, monitoring and retirement | Included optional capability | A03 A05 A09 A10 A11 A14 A17 |
| M26 | Must | Current compatible dependencies selected using primary evidence, locked source/features, native/security/licence/cost checks and rollback | Actual adoption | A01 A02 A07 A10 A17 A19 |
| M27 | Must | Two distinct domain consumers demonstrate engineering compatibility, migration and rollback independently of scientific claims | Consumer acceptance | A13 A22 A15 |
| M28 | Must | Bounded CI/model/resource costs, measured assurance/automation effectiveness and predeclared operating observation | Hardening; operations | A16 A18 A20 A22 A15 |
| S01 | Should | Reuse structural extraction and source verification for supported input formats | Optional ingestion | A05 |
| S02 | Should | Compare existing retrieval and model approaches before custom retrieval | Optional retrieval | A05 A10 |
| S03 | Should | Loss-aware SSSOM, RDF and SHACL when a consumer needs them | Optional format | A06 |
| S04 | Should | Edition lineage and optional columnar interchange with qualified schemas/native boundaries | Optional capability | A06 A12 |
| S05 | Should | Source-family-held-out calibrated selective prediction, with shift assumptions explicit | Optional model | A09 A10 |
| S06 | Should | Directional NLI and composition using qualified existing engines | Optional model/formal | A10 A11 |
| S07 | Should | Temporal retraction and bounded formal constraints | Optional capability | A11 A12 |
| S08 | Should | Assess FAIR eligibility and warranted assurance/citation metadata; advisory assessments stay separate from acceptance | Research-software maturity | A21 |
| C01 | Could | Optimal transport, hypergraphs and abductive witness sets after simpler baselines | Research | A11 A14 |
| C02 | Could | Incremental computation after a measured recomputation bottleneck | Research/optimisation | A12 A14 |
| C03 | Could | Graph models and active learning with independent labels and strong baselines | Research | A14 |
| C04 | Could | CLI/Python/MCP adapters for named consumers, separately qualified | Optional integration | A13 A14 A19 |
| W01 | Won't | Rewrite all existing code at once, distribute restricted assets or require a neural runtime for deterministic use | Excluded | None |
| W02 | Won't | Automatically decide institutional equivalence/credentials, force alignment, add paid services/credentials or publish autonomously | Excluded | None |
| W03 | Won't | Build a generic parser, solver, graph/vector database, package manager or competing maintenance orchestrator without a demonstrated gap | Excluded | None |

M15 is scientific validation; M27 is software consumer validation. Neither substitutes for the other. The release core may be useful while optional scientific studies are deferred. All 43 requirements trace to tracks or explicitly excluded scope.

The [requirement-to-evidence map](../docs/requirements-evidence.md) links every ID to the implemented artifact or check and its remaining observation/owner. It preserves the task plans and stage-specific gates as the acceptance authority.
