# Align Conductor

Status: A00, A01, A02, A03 and A04 are received at their named foundation/core gates. A07 is received for its registered native consumer check after independent review and protected receiving; its [cleared acceptance record](reviews/2026-12-20-native-consumer-status.json) remains separate from the public core receipts. The roadmap covers implementation, qualification, hardening, release and sustained maturity. Plans do not prove operational capability.

The expanded unpublished capability source was merged through [PR8](https://github.com/edithatogo/align/pull/8), the combined receiving-records reconciliation was merged through [PR9](https://github.com/edithatogo/align/pull/9), and the hardening/optional updates were merged through [PR15](https://github.com/edithatogo/align/pull/15) (`42d3ea692620803631c8ce57d94ce5f9d9d87839`). Completed tracks `A00`–`A04`, `A06`, `A07`, `A12`, `A16`, `A17`, `A20`, and `A21` (12 total) are reviewed and archived under `conductor/archive/` (see [core archive review](reviews/2026-12-22-core-tracks-archive-review.json) and [hardening/optional receiving observation](reviews/2026-12-22-hardening-optional-receiving-observation.json)). The existing active package retains its single writer, recorded branch and unfulfilled milestones. The [metadata coordination record](reviews/2026-12-20-core-metadata-coordination.json) binds that received source and preserves its historical coordination context alongside the selected acceptance records.

- [Product](product.md), [guidelines](product-guidelines.md), [technology](tech-stack.md)
- [MoSCoW requirements](requirements.md), [Mermaid design](design.md)
- [Reuse/dependencies](dependencies-review.md), [standards applicability](standards-applicability.md), [standards pin](standards-lock.json)
- [Acceptance recipes](acceptance-recipes.md), [maturity](maturity.md)
- [Workflow](workflow.md), [tracks](tracks.md), [dependency readiness](dependencies.json)
- [Requirement evidence](../docs/requirements-evidence.md), [capability delivery](../docs/capability-delivery.md), [release readiness](../docs/release-readiness.md)
- [Current package](work-packages.json), [disabled cycle](cycle.json)
- [Maturity-plan review](reviews/2026-12-18-maturity-plan.md)

Use the existing canonical resolver/controller. DAG readiness and per-plan tasks remain authoritative; only actual packages reserve paths. A00–A15 retain their capability identities; A16–A22 make hardening and operating maturity independently reviewable. Optional research does not block the core.
