# Compatibility of the deterministic candidate

This document describes the current `0.1.0` engineering candidate. It does not
claim a registry release, external consumer acceptance or compatibility with an
unobserved historical product. The owner selected the package name `align-frame`
and Apache-2.0 for authored code; the Rust import remains `align`. The package
remains unpublished until the A19/A08 distribution decisions are received.

## Supported contract

The Rust library exposes `contracts`, `evidence`, `graph`, `ingestion`,
`retrieval`, `interchange`, `evaluation`, `models`, `composition` and `lineage`.
The separately enabled `process-bridge` feature exposes `bridge`; default
features are empty. `semantic` admits the exact selected PurRDF components for
lexical search, semantic projection and the fixed documentary SHACL profile.
Selecting an unavailable optional backend returns an explicit unsupported
outcome. It never substitutes a different method silently.
The deterministic core requires no model, Python process, provider credential
or runtime network access. A caller supplies source observations and reviewer
scope separately from imported proposals.

The documentary JSON schema version is `1`. The hand-authored fixture in
`tests/compatibility_contracts.rs` is the compatibility oracle for the current
wire shape. Its source digest is declared metadata, not an observed source or
accepted review. Unknown fields, duplicate keys and unsupported versions fail
visibly. No older schema migration is advertised. A future incompatible schema
must have a new version and an explicit migration; it must not silently reinterpret
an earlier record.

Normalization sorts documented set-like inventories, premise IDs and evidence
alternatives. It preserves direction, rights, uncertainty, method identity,
missingness and timestamps. Labels preserve their UTF-8 text; source bytes,
including line endings, are never silently normalized. Zero eligible coverage
has `full_fraction = None`, and partial correspondence has no invented weight.

`ContractError::code()` and its displayed text expose static diagnostics.
Consumers should inspect the documented code and preserve an unknown-code
fallback. They must not parse `Debug` output or assume every future diagnostic
has already been enumerated. Imported status strings cannot construct a
`ReviewedSelection`; accepted selections are checked against their exact
document snapshot. Changes that invalidate a review require replay and explicit
review, preserving the previous history.

## Compiler, features and platforms

The exact qualified development toolchain is selected by
`rust-toolchain.toml` and `Cargo.toml` (Rust `1.100.1`). This is the declared
compiler floor for this candidate; no lower compiler is advertised. Support
for another compiler requires its own native evidence. Development-only
Proptest and fuzz toolchain requirements do
not raise the runtime dependency surface of the minimal library.

The current hosted native qualification is Linux x86-64. Source portability and
conditional compilation are distinct from native execution on macOS, Windows
or another architecture; those targets remain unqualified until their own
receipts exist. `platform_contracts` records the executing OS/architecture and
checks Unicode, JSON line endings and deterministic ordering. It makes no
filesystem durability or operating-system support claim for an unrun target.

The expanded CI selects standard public `macos-15` ARM64 and `windows-2025`
x64 runners through the reusable native portability workflow. It verifies the
actual Rust host and library-emitted platform marker, both full/minimal suite
inventories and unchanged source bytes. The stable required `Deterministic
assurance` check requires Linux and both portability jobs to succeed. This
configuration is an execution requirement, not a substitute for observing the
candidate's results. The canonical deep collector currently qualifies Linux
x86-64; portability observations retain their separate native scope.

`process-bridge` is optional. Its Unix implementation invokes an explicitly
selected local executable and applies input/output/diagnostic/time/cancellation
bounds. It is not a process sandbox. Non-Unix invocation returns `Unsupported`.
The minimal feature suite does not invoke or compile the optional process
implementation. Bridge wire version `1` is separately qualified from the
documentary schema, and no Python/CLI/MCP adapter is implied.

## Versioning, support and migration

Before any supported release, freeze the public API, source allowlist, compiler
and platform matrix alongside the artifact and consumer evidence (see
[`examples/documentary_map.rs`](../examples/documentary_map.rs) and
[`CHANGELOG.md`](../CHANGELOG.md)). While this
candidate is unpublished, the tests protect documented behavior but do not
create a retroactive published compatibility promise. An accepted incompatible
public change requires a new package version under the project's semantic
version policy, a changelog entry, a migration/rollback procedure and receiving
tests for the named consumers. A change to analytical meaning additionally
requires a new result/method version and the applicable independent evaluation.

No supported release window or end-of-support date has yet been accepted.
Before distribution, the release owner must record the supported versions,
security/support contact and deprecation period. Preserve the prior artifact,
input/lock/configuration identities and accepted result history during upgrade.
Remove a temporary bridge only after all actual callers accept migration and
rollback; no caller retirement follows from source tests alone.

## Executable checks and limits of their evidence

Run the complete named suites with the locked dependencies and an external
`CARGO_TARGET_DIR`:

```sh
cargo test --locked --test compatibility_contracts
cargo test --locked --test resource_contracts
cargo test --locked --test platform_contracts -- --nocapture
cargo test --locked --test recovery_contracts
cargo test --locked --no-default-features
cargo test --locked --all-features
```

The suites cover frozen wire/API use, stable documented diagnostics, byte and
work bounds, replay, stale-state refusal and restoration of an exact source
snapshot. They do not establish clean artifact installation, two-domain
adoption, a lower compiler floor or sustained operation. A19/A13 retain those
separate package and consumer gates.

## Supported targets matrix

| Target | Architecture | Toolchain | Default / optional backends | Classification |
| --- | --- | --- | --- | --- |
| Linux (`ubuntu-24.04`) | `x86_64` | Rust `1.100.1` | Minimal, default, `process-bridge`, `semantic`, `--all-features` | Supported & deep-qualified (CI) |
| macOS (`macos-15`) | `aarch64` | Rust `1.100.1` | Minimal, `--all-features` (incl. Unix `process-bridge`) | Tested native portability (CI) |
| Windows (`windows-2025`) | `x86_64` | Rust `1.100.1` | Minimal, `--all-features` (`process-bridge` returns `Unsupported`) | Tested native portability (CI) |
| Other OS / arch / lower MSRV | Any | `< 1.100.1` or unlisted | Any | Unqualified / unsupported |

Sources: [contracts](contracts.md), [bridge](bridge.md),
[migration](migration.md), [rights](rights.md),
[A19 plan](../conductor/tracks/A19-api-compatibility-and-distribution/plan.md),
and [maturity](../conductor/maturity.md).
