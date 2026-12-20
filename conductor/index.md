# Align Conductor

Status: deterministic core implementation candidate; acceptance is tracked per task. The roadmap covers implementation, qualification, hardening, release and sustained maturity. Plans do not prove operational capability.

- [Product](product.md), [guidelines](product-guidelines.md), [technology](tech-stack.md)
- [MoSCoW requirements](requirements.md), [Mermaid design](design.md)
- [Reuse/dependencies](dependencies-review.md), [standards applicability](standards-applicability.md), [standards pin](standards-lock.json)
- [Acceptance recipes](acceptance-recipes.md), [maturity](maturity.md)
- [Workflow](workflow.md), [tracks](tracks.md), [dependency readiness](dependencies.json)
- [Current package](work-packages.json), [disabled cycle](cycle.json)
- [Maturity-plan review](reviews/2026-12-18-maturity-plan.md)

Use the existing canonical resolver/controller. DAG readiness and per-plan tasks remain authoritative; only actual packages reserve paths. A00–A15 retain their capability identities; A16–A22 make hardening and operating maturity independently reviewable. Optional research does not block the core.
