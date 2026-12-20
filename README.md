# Align

Align is a Rust library for evidence-grounded documentary alignment between requirements, competency frameworks and other structured standards. It preserves source and edition identity, keeps proposals separate from reviewed correspondences, and reports exact coverage and gaps.

**Status: deterministic core received on `main` through [PR6](https://github.com/edithatogo/align/pull/6).** Versioned contracts, source/span validation, scoped in-process reviews, replay, graph traversal and coverage are implemented. The default library needs no network, model, database or Python runtime. An optional Unix process bridge calls an explicitly selected retained implementation. The package remains unpublished; distribution, broader consumer adoption and later maturity gates retain their own evidence requirements.

The registered native consumer check has passed frozen exact comparison, complete-checkout caller and rollback qualification, independent review and ordinary protected receiving. The obsolete temporary relay is retired within that selected scope; the original default and reference paths remain supported. The [core reception record](conductor/reviews/2026-12-20-core-reception.json) and [native-consumer status](conductor/reviews/2026-12-20-native-consumer-status.json) keep those acceptance boundaries separate.

## Try the public synthetic example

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
- [Reuse ledger](docs/reuse-ledger.md), [dependency admission](docs/dependency-admission.md), [migration contract](docs/migration.md) and [rights](docs/rights.md).

Source integrity and an authorized documentary review do not themselves establish scientific, clinical or credential equivalence. Serialized audit history is not a trusted authorization import; applications must supply authenticated current history and rebuild selections when source or reviewer context changes.

## Verify

Use the reviewed repository-standards checkout in [the lock](conductor/standards-lock.json), Python 3.15.3 with its hash-pinned verification requirements, and `cargo-llvm-cov` 0.8.7 with `llvm-tools-preview`:

```sh
make verify STANDARDS_ROOT=/absolute/path/to/repository-standards
```

Verification checks the plan, Python tooling, required Rust suites, locked format/Clippy/tests/docs, retained public reference and measured LLVM coverage. It records actual commands, source identities, failures and artifacts outside the checkout using the central receipt schema. Uncommitted source produces partial evidence; a missing tool or test suite fails visibly. Hosted dependency/privacy checks and isolated Codecov processing have separate results.

`cargo bench --locked --bench recompute` exercises predeclared sparse, dense and cyclic synthetic workloads. It is a bounded correctness/performance observation, not a superiority claim.

## Delivery and remaining acceptance

The [Conductor system](conductor/index.md) retains [43 MoSCoW requirements](conductor/requirements.md), [23 tracks with 196 acceptance tasks](conductor/tracks.md), [design](conductor/design.md), [acceptance recipes](conductor/acceptance-recipes.md) and [maturity criteria](conductor/maturity.md). [The core delivery record](docs/core-delivery.md) distinguishes implemented behavior from outstanding acceptance.

The same active work package continues the expanded capability work in [PR8](https://github.com/edithatogo/align/pull/8). Its branch, single writer and pending milestones remain reserved. The [metadata coordination record](conductor/reviews/2026-12-20-core-metadata-coordination.json) preserves that ownership alongside the received core; PR8's new implementation and acceptance remain tied to their own candidate evidence.

Preserve existing analyses and migrate one component at a time with differential checks and rollback. Public examples and receipts contain only synthetic or rights-cleared material. Restricted historical reference material stays private.

Canonical maintenance enrollment remains with [standards issue 565](https://github.com/edithatogo/repository-standards/issues/565); the agent cycle is disabled pending its own commissioning. Licence, registry distribution, full A16 assurance, broader platform qualification and operating maturity remain separately tracked.

## Shared assurance integration

The received native core extends the [A16 assurance foundation](https://github.com/edithatogo/align/pull/5). The verification entry point reuses the pinned existing command collector and canonical receipt tooling. PR6's five final candidate checks passed, and both Python and Rust coverage reports reached their provider's processed state. The recorded public qualification includes 29 verification checks, 57 all-feature and 49 minimal-feature Rust test executions, 108 Python tests and all 256 public disposition-oracle cases. See the [core reception record](conductor/reviews/2026-12-20-core-reception.json), [assurance](conductor/assurance.md) and [core delivery](docs/core-delivery.md). Full A16 assurance, broader consumer adoption and release eligibility remain separately tracked.
