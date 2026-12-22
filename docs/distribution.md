# Distribution and rollback

## Current route

Align is an unpublished source candidate with `publish = false`. The repository
and Rust import names are `align`; its Cargo package name is `align-frame`.
The owner selected `align-frame` and Apache-2.0 on 20 December 2026, with
publication explicitly disabled. On that date the official
[crates.io API](https://crates.io/api/v1/crates/align) identified an unrelated
`align` package, version 1.0.0, linked to `mahkoh/align-rust`. The selected name
`align-frame` returned HTTP 404 from its [official API endpoint](https://crates.io/api/v1/crates/align-frame),
as did the earlier alternatives `framework-align` and `documentary-align`.
The owner's subsequent `align-frame` choice supersedes the earlier proposed
`framework-align` name. Availability is not a reservation.

The repository-local [Apache-2.0 licence](../LICENSE) covers authored project
code. Third-party licences and notices remain separate, as do source-document,
dataset and model rights. `[lib] name = "align"` preserves existing Rust imports.

A downstream Cargo manifest must select the renamed package explicitly. For a
reviewed local source or extracted source artifact, retain the import alias:

```toml
[dependencies]
align = { package = "align-frame", path = "/absolute/path/to/reviewed/align" }
```

An earlier checkout consumer whose dependency key was `align` must add
`package = "align-frame"` when opting into this candidate. Its Rust `use align::`
statements remain valid. A Git consumer likewise supplies the explicit package
name and an immutable reviewed revision; this does not enable registry publication.

The shared `evidence-gate` dependency is Apache-2.0 and currently unpublished.
Its immutable Git revision is the retained reuse route. Do not vendor a new
fork, fabricate a registry version, remove the source pin or publish the shared
provider solely to make a packaging check green. Its upstream owner controls
that release.

## Package inspection and clean consumer

The explicit Cargo include list covers source, examples, contract fixtures,
documentation and third-party notices. It excludes external evidence, private
data, tool environments and build products. Qualify the exact committed source:

```sh
cargo package --locked --list
cargo package --locked
```

Preserve a packaging error if the unpublished Git dependency prevents Cargo's
registry package normalization. A passing source build does not erase that
error. A separately inspected immutable source archive may support an internal
consumer under the owner-selected code licence; label that route as a
source artifact, not a crates.io package.

The local authoring preflight on 20 December 2026 observed `cargo package
--locked --allow-dirty --list` exit 0. The corresponding `--no-verify` packaging
attempt exited 101 because `evidence-gate` has no registry version requirement;
Cargo explained that packaging strips the Git source declaration. The manifest
also reported the then-unresolved project licence. The later owner decision
resolves that licence issue, while this remains a real unresolved registry
packaging boundary, not an installable package. These authoring commands are
not clean committed-artifact qualification.

For each admitted artifact, retain its digest, complete payload inventory,
source/tree/lock/toolchain identities and actual build command. Extract the
artifact into a new external directory, install it into a separate consumer,
run the documented example and both supported feature inventories, and verify
that source bytes did not change. Do not substitute an editable checkout for
the extracted artifact.

The existing canonical Cargo-lock inventory tool produces the root and fuzz
CycloneDX inventories. Release provenance uses the canonical
`release_supply_chain.py` contract and hosted verification when an actual
release exists. An offline schema result is not authenticated provenance.

## Reproducibility and rollback

Compare two clean builds using the same artifact, compiler, lock, flags and
target. Record all differences, including path/time/toolchain effects. No
bit-identical claim follows from two successful builds or equal test outputs.

Before an actual consumer update, preserve the previously accepted artifact,
consumer lock and method/configuration/input identities. Run shadow comparisons
with discrete outputs compared exactly and numeric tolerances declared before
execution. Restore that exact prior artifact and rerun the original caller.
Retain failures and the observed rollback, then return to the candidate only
when the consumer accepts it. The process bridge can remain until every actual
caller has completed that migration.

There is no previous supported public release to yank or reinstall yet. Once
there is one, withdrawal must preserve its immutable record, notify affected
callers through the established support route and document the replacement or
safe rollback. Never rewrite historical analytical results or silently move a
tag to change an already cited artifact.

## Publication decision

Registry publication and production tags are deferred to the owner after licence,
namespace, upstream distribution, artifact, security, compatibility and actual
consumer gates are received. No workflow in this candidate publishes packages,
creates a production tag or obtains new credentials. Revisit at A19/A08
reception. This explicit deferral is not completion of the publication transaction.

## Automated validation lane (2026-12-22)

`scripts/package_assurance.py` and `.github/workflows/release-validation.yml`
separate release validation from publication under strictly read-only
`permissions: contents: read` (untrusted PR triggers cannot publish):

- `feature-matrix`: verifies `--no-default-features`, default,
  `--features process-bridge`, `--features semantic`, `--all-features`,
  `examples/documentary_map.rs`, and explicit rejection of an invalid feature.
- `inspect-package`: checks `cargo package --locked --list` against the
  explicit `Cargo.toml` allowlist (including `CITATION.cff`), verifies
  `name = "align-frame"`, `license = "Apache-2.0"`, `publish = false`, and
  immutable Git-pinned `evidence-gate`, then records `cargo package --locked`'s
  actual exit code (`101` while `evidence-gate` remains unpublished on crates.io).
- `reproducibility-and-rollback`: builds a deterministic normalized source
  archive twice, extracts it into a clean external consumer crate, compares
  repeated clean builds (explicitly declaring path/linker nondeterminism), and
  runs a baseline → candidate → restored-baseline rollback exercise.
- `release-contract`: binds commit, tree, root/fuzz locks, toolchain, builder,
  CycloneDX SBOMs, and cargo-deny results with `hosted_attestation_verified: false`,
  `slsa_level_claimed: null`, and `publish_authorized: false`.

Fresh crates.io API check on 2026-12-22 returned HTTP `404` for both
`evidence-gate` and `align-frame` (availability is not a reservation).
