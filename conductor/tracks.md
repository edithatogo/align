# Conductor tracks

A00, A01, A02, A03 and A04 have received their named scope. A07 has received its registered native consumer check, with separate [cleared receiving acceptance](reviews/2026-12-20-native-consumer-status.json). Those six core tracks plus the six newly received hardening/optional tracks (`A06`, `A12`, `A16`, `A17`, `A20`, `A21` — 12 total) are reviewed and archived under `conductor/archive/` (see [core archive review](reviews/2026-12-22-core-tracks-archive-review.json) and [hardening/optional receiving observation](reviews/2026-12-22-hardening-optional-receiving-observation.json)). A00–A15 retain their existing capability identities. A16–A22 expand hardening and operational maturity. A16 is now complete and archived under `conductor/archive/A16-deterministic-assurance/` (see [hardening/optional receiving observation](reviews/2026-12-22-hardening-optional-receiving-observation.json)). Outstanding external/empirical/scientific gates remain separately tracked in `A19`, `A05`, and `A09`. Verified engineering and predeclaration progress across `A18`, `A11`, `A10`, `A22`, and `A08` (plus the refreshed `repository-standards@51e0e66f` maintenance pin) is recorded in [remaining tracks reconciliation](reviews/2026-12-23-remaining-tracks-reconciliation.json). Measured `A22.02` CI budgets and the `A22.06` scoped incident response record on `a5ad95e6` are recorded in [A22 budgets and incident exercise](reviews/2026-12-23-a22-budgets-and-incident-exercise.json). Source authoring is not native, scientific or operating acceptance. The earlier 112-task draft is retained in Git history at `695b331fbdf484585d7652dd9b0390cca66de7a1`; this revision refines unchecked task IDs and does not import completed evidence.

Read [maturity](maturity.md), [acceptance recipes](acceptance-recipes.md), [standards applicability](standards-applicability.md), [requirements](requirements.md) and [workflow](workflow.md). The DAG is the sole milestone readiness record; task checkboxes are authoritative in each plan. Only actual work packages reserve paths.

| Track | Outcome | Prerequisites | Gate | Tasks | Requirements |
|---|---|---|---|---:|---|
| [A00](archive/A00-bootstrap-and-estate-admission/plan.md) | Engineering foundation and estate adoption entry | None | Foundation | 9 | M01, M02, M03, M04, M16, M24 |
| [A01](archive/A01-reuse-rights-and-baselines/plan.md) | Reuse, rights and immutable baselines | None | Core | 8 | M05, M06, M07, M26 |
| [A02](archive/A02-contracts-and-incremental-bridge/plan.md) | Typed contracts and incremental bridge | A00, A01 | Core | 8 | M05, M08, M09, M10, M19, M26 |
| [A03](archive/A03-evidence-and-adjudication/plan.md) | Evidence integrity and bounded dispositions | A02 | Core | 8 | M09, M10, M11, M13, M25 |
| [A04](archive/A04-graph-and-deterministic-analytics/plan.md) | Deterministic graph and coverage analytics | A02, A03 | Core | 8 | M08, M10, M12, M20 |
| [A05](tracks/A05-retrieval-and-structural-ingestion/plan.md) | Optional structural ingestion and candidate retrieval | A02, A03 | Optional capability | 8 | M05, M10, M25, S01, S02 |
| [A06](archive/A06-semantic-and-storage-interoperability/plan.md) | Optional semantic and storage interoperability | A02, A03 | Optional capability | 8 | M08, M10, M19, S03, S04 |
| [A07](archive/A07-migration-and-parity/plan.md) | Incremental migration and analytical parity | A02, A03, A04 | Core | 8 | M06, M07, M12, M13, M26 |
| [A08](tracks/A08-production-engineering-and-release/plan.md) | Production candidate integration and release decision | A07, A16, A17, A19, A20, A21 | Release candidate | 8 | M04, M13, M14, M16, M17, M18, M19, M20, M21, M22 |
| [A09](tracks/A09-independent-evaluation/plan.md) | Independent scientific and method evaluation | A03, A07 | Scientific claim | 8 | M06, M13, M15, M25, S05 |
| [A10](tracks/A10-model-challengers-and-selective-prediction/plan.md) | Optional model challengers and selective prediction | A05, A09 | Optional model | 8 | M25, M26, S02, S05, S06 |
| [A11](tracks/A11-compositional-and-formal-alignment/plan.md) | Optional compositional and formal alignment | A03, A04, A09 | Optional formal capability | 8 | M10, M25, S06, S07, C01 |
| [A12](archive/A12-edition-lineage-and-incremental-recomputation/plan.md) | Edition lineage and selective recomputation | A03, A04, A07 | Optional capability | 8 | M13, S04, S07, C02 |
| [A13](tracks/A13-downstream-and-upstream-cutover/plan.md) | Downstream consumers and upstream improvement | A07, A08 | Consumer acceptance | 8 | M05, M06, M13, M14, M27, C04 |
| [A14](tracks/A14-frontier-and-beyond-frontier-evaluation/plan.md) | Frontier research and independent replication | A09, A11, A12 | Research | 8 | M15, M25, C01, C02, C03, C04 |
| [A15](tracks/A15-completion-and-maintenance/plan.md) | Maturity acceptance and continuing maintenance | A13, A18, A22 | Mature supported release | 8 | M01, M02, M03, M04, M13, M14, M16, M21, M23, M24, M27, M28 |
| [A16](archive/A16-deterministic-assurance/plan.md) | Deterministic verification and test effectiveness | A00, A02, A03 | Hardening | 9 | M02, M10, M17, M24, M28 |
| [A17](archive/A17-security-privacy-and-supply-chain/plan.md) | Security, privacy and dependency assurance | A00, A02, A03 | Hardening | 9 | M04, M18, M25, M26 |
| [A18](tracks/A18-cumulative-maintenance-commissioning/plan.md) | Canonical cumulative maintenance adoption and commissioning | A00, A16, A17 | Operational commissioning | 11 | M01, M03, M24, M28 |
| [A19](tracks/A19-api-compatibility-and-distribution/plan.md) | API stability, packaging and release provenance | A02, A07 | Hardening | 10 | M04, M14, M19, M21, M26, C04 |
| [A20](archive/A20-performance-portability-and-reliability/plan.md) | Performance, portability and failure recovery | A03, A04, A07 | Hardening | 9 | M10, M20, M28 |
| [A21](archive/A21-documentation-community-and-research-metadata/plan.md) | Documentation, community and research metadata | A00, A02, A07 | Hardening | 9 | M04, M22, S08 |
| [A22](tracks/A22-operations-recovery-and-observation/plan.md) | Operational observation, support and recovery | A08, A13, A18 | Sustained operation | 10 | M03, M13, M23, M24, M27, M28 |

**Total: 23 tracks and 196 acceptance tasks.**

## Dependency rules

- A01 rights/reuse inspection can start while A00 foundation is being received.
- A07 core parity does not require optional retrieval, RDF/SHACL, model or advanced storage work. Include each selected feature’s acceptance before shipping that feature.
- A08 integrates assurance/security/distribution/platform/docs evidence; A13 establishes two-domain software consumers. New scientific performance claims require A09 separately.
- A18 begins enrollment with A00 and completes commissioning after applicable checks exist. A22 observes operation; A15 accepts maturity only after that evidence.
- Optional research A10/A11/A12/A14 cannot block the deterministic core merely by being unfinished. Rejected/deferred trials retain evidence and revisit conditions.
- Use the central work-package resolver to find ready milestones. Number order is not execution order; dependency edges are authoritative.
