# Dependency admission for the deterministic core

Reviewed 20 December 2026. Prefer an existing compatible implementation and a
small boundary over a replacement engine. This record complements the broader
[dependency review](../conductor/dependencies-review.md); actual adopted
versions and features come from the candidate's `Cargo.toml`, `Cargo.lock` and
verification receipt.

## Selected routes

| Need | Selection | Reason and limits |
| --- | --- | --- |
| Collections, traversal queue and counts | Rust standard library, including `BTreeMap` and `BTreeSet` | The first slice needs ordinary deterministic structures, not a generic graph/database/runtime framework. Use checked arithmetic and explicit resource bounds. |
| Versioned JSON contracts | `serde` 1.0.230 with derives and `serde_json` 1.0.157 | Avoid a custom parser. Record resolved transitive versions/features and validate bounds and semantics independently. Do not treat successful deserialization as evidence validity. |
| Typed errors | Native Rust enums and standard error traits initially | Add `thiserror` only if real callers benefit enough to justify another dependency. |
| Disposition | [`evidence-gate` at `1fea75cea56f0a71a789c62422e32418aff5bcdb`](https://github.com/edithatogo/repository-standards/tree/1fea75cea56f0a71a789c62422e32418aff5bcdb/crates/evidence-gate) | Existing dependency-free shared contract; Align validates its evidence/scope/authority inputs before constructing trusted flags. |
| Source byte identity | `sha2` 0.11.3 | Use SHA-256 for byte identity only. Do not implement a new digest or treat matching bytes as truth or permission. |
| Optional process bridge | Standard `Command`/Unix process-group support plus optional `nix` 0.32 signal support | Keep subprocess handling behind `process-bridge`. The initial supported target is Linux/Unix; other platforms return unsupported explicitly. Capture the exact patch/features in the lock and execution receipt. |
| Plan/ownership/receipt verification | Pinned `repository-standards` tools | Preserve one controller, schema and receipt contract. Do not duplicate central validators. |

No default inference, Python, network, database, PDF extraction, vector index,
native solver or optional semantic engine is required by the typed deterministic
core. An external retained-reference adapter is explicitly invoked by its
caller and does not become a hidden fallback for a failed Rust operation.
The versions above are the selected candidate inputs; native, advisory and
consumer qualification are recorded by execution evidence, not this table.

## Shared gate source observation

The inspected [manifest](https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/crates/evidence-gate/Cargo.toml)
declares `evidence-gate` version `0.1.0`, `Apache-2.0`, edition `2021`,
`rust-version = "1.74"`, `publish = false`, and no dependencies. Its stable
contract identifiers are `evidence-gate.v1` and
`evidence-gate-explanation.v1`.

Select the exact reviewed Git revision under the source policy and verify the
lock resolves to it. The manifest's minimum Rust version is a compatibility
target; native execution on a supported compiler must still be observed. Align's
public validation remains independent of the gate's acceptance of trusted flags.

The gate's [independent Python reference](https://github.com/edithatogo/rcagent/blob/379669bbe71495bae9542cd4afa04dbd3edf7afc/tools/decision_model_contracts.py)
is public project software with an [Apache-2.0 license](https://github.com/edithatogo/rcagent/blob/379669bbe71495bae9542cd4afa04dbd3edf7afc/LICENSE).
Keep reference execution distinguishable from native-provider tests. The
[reference fixture](../tests/fixtures/reference/README.md) retains its complete
source and license unchanged, verifies their identities, and replays only the
original disposition function over all Boolean inputs. Its unrelated
model/runtime framework is not imported into the core.

## Admission record for every adopted dependency

The candidate receipt records:

- Exact registry version or Git revision, source location, selected features
  and lockfile identity.
- Actual caller, the retained/default alternative and why it is insufficient.
- License/notices, direct and transitive dependency policy results, build
  scripts, native/unsafe interfaces and advisory database identity.
- Actual toolchain, supported platform/feature checks and any unobserved target.
- Independent contract results, limits, relevant resource measurements and
  the previous reviewed version used for rollback.
- Retain, adopt, reject or defer disposition with the owning track and revisit
  condition. Source inspection alone is not native qualification.

Resolve a current compatible stable version when the dependency is actually
needed, then lock and qualify it. Do not update a frozen historical environment
as a side effect of choosing versions for Align.

## Distribution boundary

The shared gate is unpublished. A lawful reviewed immutable Git dependency can
support internal builds and consumer tests, but it does not establish registry
distribution eligibility. A19 must receive an appropriate upstream publication
or another reviewed distribution route before claiming an installable registry
release. Do not silently copy or relicense the provider to avoid that boundary.

Align remains `publish = false` until its own package-name, license, rights,
artifact and distribution decisions are resolved. The authored unpublished
package exception does not exempt third-party dependencies from license checks.

## Deferred additions

`petgraph`, search indexes, RDF/SHACL, columnar storage, model runtimes, Rayon,
incremental caches and benchmark frameworks remain conditional. Admit one only
for a named consumer or measured problem, using the same source/license/native/
contract/rollback record. Reuse upstream fixes through their existing owner and
receive their exact revision before changing Align's pin.
