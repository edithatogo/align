# Release readiness

This is the supported-surface decision for the unpublished `0.1.0` engineering
candidate. Implementation, native qualification, actual downstream acceptance,
scientific claims, publication and sustained operation have separate gates.
Task markers in the [Conductor plans](../conductor/tracks.md) remain authoritative.

## Candidate surface

| Surface | API and format | Admission boundary |
| --- | --- | --- |
| Documentary core | `contracts`, `evidence`, `graph`; documentary JSON v1 | Actual source bytes and current host-authorized reviewers; review is documentary, not institutional equivalence |
| Structural inputs | `ingestion`; bounded extracted-text/hierarchy/table contract | Plain UTF-8 and existing external extraction outputs; no replacement PDF/OCR parser |
| Candidate search | `retrieval`; exact matching, optional PurRDF lexical backend | Candidates require ordinary evidence assessment; cache identity includes input and method context |
| Interchange | `interchange`; canonical JSON plus optional RDF/SSSOM | Companion JSON remains authoritative; projection loss and backend drift are explicit |
| Evaluation | `evaluation`; grouped splits and complete outcome accounting | Public synthetic contract evidence; independent real labels and study execution remain separate |
| Model outputs | `models`; exact selected model/runtime/assets/configuration | Proposal-only validation; no downloaded model, inference runtime or operational admission |
| Composition | `composition`; bounded DNF and four-valued observations | Explicit host-supplied assumptions; no automatic truth or review promotion |
| Lineage | `lineage`; immutable snapshots, impact reports and disposable cache | Full replay remains the oracle; every cache hit still checks current authority |
| Retained bridge | optional `process-bridge`; wire v1 | Explicit trusted local executable on Unix, bounded execution, no fallback or process sandbox claim |

The declared compiler is Rust 1.100.1, edition 2024. Minimal/default and selected
optional combinations have separate native inventories. Linux x86-64 is the
existing hosted qualification target. Additional platform claims require
observed native executions, not successful conditional compilation.

## Evidence required for reception

The received core has a dated [main observation](../conductor/reviews/2026-12-20-core-receiving-observation.json).
Expanded code must receive a new clean-source receipt containing the complete
native and Python inventories, dependency and privacy results, independent
review, actual generated-property cases, mutation denominators, fuzz controls,
coverage files and source identities. Both root and fuzz locks are included in
the dependency policy and canonical SBOM inventory.

Every hosted trigger runs the complete deep lane while this surface is being
qualified. Local `make verify` remains a faster development check; it is not a
substitute for hosted deep reception. Required protections remain effective.
Failed, skipped, timed-out or unobserved work stays visible.

The local semantic build initially exhausted disk while creating an upstream
archive. The corrected build configuration removes debug information from
development/test artifacts and retains all tests; the 29 focused semantic
tests then passed. The combined all-feature rebuild exceeded the shared local
disk ceiling again because Cargo needed additional feature artifacts. Its
failure is recorded and that complete combination is qualified on the hosted
runners. Some local raw logs were lost during a workspace reset; that history
is not reconstructed as fresh execution evidence. The combined minimal library passed 129 native tests locally. These
component/minimal outcomes are not relabelled as an all-feature pass.
The local fuzz run reached
its bounded corpus but LeakSanitizer failed in the tracing environment. That
local run remains a failed local observation; the prior candidate later passed
the hosted execution below.

The prior expanded candidate `ea9a5ba87ff33ce96aea46857d9322f3503082dc`
was tested through merge `b19af1ee55e68cde495bacc4deb48e85684e95e6`,
whose tree matches the candidate. Its [Linux deep job](https://github.com/edithatogo/align/actions/runs/50572592653/job/156047723439)
passed 145 all-feature and 129 minimal native tests, killed all 11 selected
product mutants, and completed 5,000 product fuzz executions. Its
[macOS portability job](https://github.com/edithatogo/align/actions/runs/50572592653/job/156047724026)
also passed. The [Windows job](https://github.com/edithatogo/align/actions/runs/50572592653/job/156047723786)
failed while checking out a nested submodule of the pinned shared dependency:
the observed path exceeded the Windows path limit before the native suites ran.
The retained repair shortens Windows `CARGO_HOME` and enables Git's long
working-tree paths. The new package identity, semantic differential, provider
qualification and workflow changes require their own complete hosted run.
These earlier artifacts remain source-bound observations. Coverage upload,
provider processing and receiving-main acceptance remain separate gates; these
artifacts do not establish them.

## Open decisions and non-code gates

| Gate | Required outcome and owner |
| --- | --- |
| Name and licence | Owner selected `align-frame` and Apache-2.0; availability was checked, publication remains disabled and remaining artifact/consumer gates still apply |
| Shared gate distribution | Use the reviewed immutable Git source until its existing owner receives a distributable registry version |
| Historical caller migration | Actual private consumer receives its repaired tests and native runtime; preserved historical analysis is not rewritten |
| Two-domain adoption | Two genuinely distinct callers complete shadow, cutover and rollback; two synthetic wrappers do not count |
| Scientific claims | Independent labels, source-family holdouts, baseline/challenger runs and independent replication where applicable |
| Maintenance | Existing standards owner receives enrollment and commissions the canonical controller; no competing scheduler |
| Operating maturity | Fourteen consecutive days after commissioning, at least two natural scheduled observations, two accepted relevant updates and real restore evidence |

The [distribution decision](distribution.md) deliberately defers registry
publication until its prerequisites are received. This can record a release
decision; it cannot turn an unbuilt package or unobserved consumer into a pass.

## Excluded experimental commitments

No general theorem prover, custom RDF engine, vector database, workflow
scheduler, model service or inference kernel is introduced. Dense embeddings,
rerankers, NLI/structured extraction, OCR and decision-routing models remain
separately evaluated challengers through the same proposal contract. JEPA/world
models, reinforcement learning and transport/graph research require an actual
task and predeclared independent evaluation before adoption. Existing high
quality providers are preferred whenever that need is established.

The current candidate makes no superiority, frontier, clinical equivalence,
SLSA-level, public-registry-release or sustained-service claim.
