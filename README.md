# Align

[![CI](https://github.com/edithatogo/align/actions/workflows/ci.yml/badge.svg)](https://github.com/edithatogo/align/actions/workflows/ci.yml)

Align is a Rust library for evidence-grounded documentary alignment between requirements, competency frameworks and other structured standards. It preserves source and edition identity, keeps proposals separate from reviewed correspondences, and reports exact coverage and gaps.

**Status: unpublished engineering implementation on `main`.** The deterministic core was received through [PR6](https://github.com/edithatogo/align/pull/6), and the expanded capability source was merged through [PR8](https://github.com/edithatogo/align/pull/8). The library implements versioned documentary contracts, evidence review, graph and coverage analytics, structural ingestion, retrieval, reversible interchange, evaluation and model-output contracts, bounded composition and edition lineage. The default library needs no network, model, database or Python runtime. Optional features reuse PurRDF for semantic formats and lexical retrieval, and an explicit local process bridge for retained implementations. [Release readiness](docs/release-readiness.md) distinguishes implemented code from actual consumer, scientific and operational acceptance.

The registered native consumer check has passed frozen exact comparison, complete-checkout caller and rollback qualification, independent review and ordinary protected receiving. The obsolete temporary relay is retired within that selected scope; the original default and reference paths remain supported. The [core reception record](conductor/reviews/2026-12-20-core-reception.json) and [native-consumer status](conductor/reviews/2026-12-20-native-consumer-status.json) keep those acceptance boundaries separate.

## Usage and installation

Use a reviewed source checkout for this unpublished candidate. Registry
installation is not yet supported; the [distribution record](docs/distribution.md)
records the actual packaging result and remaining distribution gates.

Use the toolchain in `rust-toolchain.toml`:

```sh
cargo run --locked --example documentary_map
cargo test --locked --all-features
```

The example supplies synthetic source bytes and a synthetic reviewer explicitly. It demonstrates a documentary review, not an institutional equivalence decision. Real applications authenticate reviewers and provide the current authorized source view outside the imported document.

## Library surfaces

- [Contracts and evidence](docs/contracts.md): versioned JSON, bounded input, editions, N:M premises, actual source spans, proposed/reviewed/withdrawn states and immutable in-process history.
- [Graph and coverage](docs/graph.md): typed directed incidence traversal, explicit work limits, exact denominators and distinct partial/missing/unknown/negative states.
- [Retained implementation bridge](docs/bridge.md): optional `process-bridge`, operator-selected executable, method identity, cancellation, timeout and byte bounds.
- [Ingestion](docs/ingestion.md) and [retrieval](docs/retrieval.md): exact UTF-8 spans, hierarchy/table metadata, bounded exact or optional lexical candidate search and context-bound disposable caching. A separate [provider qualification](docs/ingestion-provider-qualification.md) exercises the existing CiteWeft callable.
- [Interchange](docs/interchange.md): canonical JSON companion, explicit loss accounting, optional SSSOM/RDF and a fixed documentary SHACL profile, with an [independent RDFLib/pySHACL comparison](docs/semantic-differential.md) in the deep assurance lane.
- [Evaluation](docs/evaluation.md) and [model contracts](docs/models.md): source-family splits, complete denominators, calibration-only threshold selection and proposal-only structured model outputs. No model is installed or scientifically admitted by these contracts.
- [Composition](docs/composition.md) and [lineage](docs/lineage.md): bounded conjunctive/disjunctive obligations, unknown and contradictory states, effective/known-at snapshots, review impact and full-replay-equivalent memoisation.
- [Compatibility](docs/compatibility.md), [security boundaries](docs/security-model.md), [operations](docs/operations.md) and [distribution](docs/distribution.md).
- [Reuse ledger](docs/reuse-ledger.md), [dependency admission](docs/dependency-admission.md), [migration contract](docs/migration.md) and [rights](docs/rights.md).

Source integrity and an authorized documentary review do not themselves establish scientific, clinical or credential equivalence. Serialized audit history is not a trusted authorization import; applications must supply authenticated current history and rebuild selections when source or reviewer context changes.

## Development and verification

Use the reviewed repository-standards checkout in [the lock](conductor/standards-lock.json), Python 3.15.3 with its hash-pinned verification requirements, and `cargo-llvm-cov` 0.8.7 with `llvm-tools-preview`:

```sh
make verify-deep \
  PYTHON=/absolute/path/to/assurance-python/bin/python \
  STANDARDS_ROOT=/absolute/path/to/repository-standards \
  DONOR_ROOT=/absolute/path/to/pinned-collector-checkout \
  ALIGN_SEMANTIC_PYTHON=/absolute/path/to/semantic-reference-python/bin/python \
  ALIGN_EVIDENCE_ROOT=/absolute/path/to/new-external-evidence
```

Follow [assurance provisioning](conductor/assurance.md) for the exact collector, separate privacy and semantic reference runtimes, mutation tools and fuzz toolchain. Verification checks the plan, Python tooling, 26 required Rust targets, both feature inventories, generated properties, locked format/Clippy/tests/docs, retained reference, the [independent semantic comparison](docs/semantic-differential.md), canonical research-envelope consumption, actual mutation/fuzz controls, two lockfile SBOMs and measured LLVM coverage. It records actual commands, source identities and failures outside the checkout using the central receipt schema. Uncommitted source cannot receive a passing receipt; a missing tool or test suite fails visibly. Hosted dependency/privacy checks and isolated Codecov processing have separate results.

`cargo bench --locked --bench recompute` exercises predeclared sparse, dense and cyclic synthetic workloads. It is a bounded correctness/performance observation, not a superiority claim.

For contribution and support, use the inherited [contributing guide](https://github.com/edithatogo/.github/blob/main/CONTRIBUTING.md)
and [support guide](https://github.com/edithatogo/.github/blob/main/SUPPORT.md).
The [agent contract](AGENTS.md) and current Conductor work package identify the
single integrator, owned paths and exact validation requirements.

## Security

The [trust and privacy model](docs/security-model.md) describes the actual
library, source, reviewer, model, process and artifact boundaries. Follow the
inherited [security policy](https://github.com/edithatogo/.github/blob/main/SECURITY.md)
and verify the affected repository's current private reporting route before
sharing sensitive details. No supported long-term release or response-time SLA
is claimed for this candidate.

## Licence and source rights

Align's authored code is licensed under [Apache-2.0](LICENSE), as selected by
the owner on 20 December 2026. The Cargo package name is `align-frame`; the
repository and Rust import name remain `align`.
Third-party code/data/model rights remain separate. The [rights contract](docs/rights.md),
[dependency admission](docs/dependency-admission.md) and retained upstream notices
record the selected reuse boundaries. Publication remains disabled.

## Citation and research use

Cite the exact source commit and retain the method, configuration and input
identities when using this candidate in research. There is no registered DOI,
supported public release or independently accepted scientific performance claim.
Versioned citation metadata will accompany a reviewed release with verified
authorship. [Research experiment guidance](docs/research-experiments.md) explains
independent labels, immutable definitions, attempt identities and replication.

## Delivery and remaining acceptance

The [Conductor system](conductor/index.md) retains [43 MoSCoW requirements](conductor/requirements.md), [23 tracks with 196 acceptance tasks](conductor/tracks.md), [design](conductor/design.md), [acceptance recipes](conductor/acceptance-recipes.md) and [maturity criteria](conductor/maturity.md). [The core delivery record](docs/core-delivery.md) distinguishes implemented behavior from outstanding acceptance.

The expanded capability source from [PR8](https://github.com/edithatogo/align/pull/8) is now on `main`. The same active work package retains its recorded branch, single writer and unfulfilled milestones. The [metadata coordination record](conductor/reviews/2026-12-20-core-metadata-coordination.json) binds the received base and the selected acceptance records. This reconciliation preserves the received implementation; its combined candidate still requires fresh checks and receiving evidence.

Preserve existing analyses and migrate one component at a time with differential checks and rollback. Public examples and receipts contain only synthetic or rights-cleared material. Restricted historical reference material stays private.

Canonical maintenance enrollment remains with [standards issue 565](https://github.com/edithatogo/repository-standards/issues/565); the agent cycle is disabled pending commissioning. The owner selected `align-frame` as the Cargo package name and Apache-2.0 for authored code. The official registry API reported no existing `align-frame` package on 20 December 2026; this does not reserve the name. Publication remains disabled, and registry packaging still requires resolution of the unpublished shared dependency.

## Shared assurance integration

The received [A16 foundation](https://github.com/edithatogo/align/pull/5) and [deterministic core](https://github.com/edithatogo/align/pull/6) provide the starting point. The verification entry point reuses the pinned existing command collector and canonical receipt tooling. The [core reception record](conductor/reviews/2026-12-20-core-reception.json) and [core receiving observation](conductor/reviews/2026-12-20-core-receiving-observation.json) bind their actual source, runs and artifacts. PR6's five final candidate checks passed, and both Python and Rust coverage reports reached their provider's processed state. That historical qualification recorded 29 verification checks, 57 all-feature and 49 minimal-feature Rust test executions, 108 Python tests and all 256 public disposition-oracle cases. These counts describe the recorded core source; expanded capabilities require their own candidate and receiving evidence. See [assurance](conductor/assurance.md), [core delivery](docs/core-delivery.md) and [the capability delivery map](docs/capability-delivery.md). Full A16 assurance, broader consumer adoption and release eligibility remain separately tracked.
