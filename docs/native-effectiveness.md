# Native test effectiveness

This is the reproducible software-assurance surface for A16. The verification
receipt remains the output of `scripts/verify.py` and its existing byte-pinned
collector. `scripts/assurance_effectiveness.py` supplies fixed tool commands and
adapts their observed results. It has no scheduler, retries, publication action,
acceptance authority, or alternative process runner.

## Qualified versions and provisioning

The reviewed tool set on 2026-12-20 is:

| Component | Exact version | Primary source and compatibility |
| --- | --- | --- |
| Native library compiler | `1.100.1` | Repository `rust-toolchain.toml`; this is a qualified version, not a lower MSRV claim |
| Proptest | `1.12.0` | [Tagged manifest](https://github.com/proptest-rs/proptest/blob/v1.12.0/proptest/Cargo.toml), MSRV 1.88; dev dependency with `default-features = false`, `features = ["std"]` |
| cargo-mutants | `27.1.0` | [Release](https://github.com/sourcefrog/cargo-mutants/releases/tag/v27.1.0); stable compiler, exact tool version checked before execution |
| cargo-fuzz | `0.13.2` | [Release](https://github.com/rust-fuzz/cargo-fuzz/releases/tag/0.13.2); exact tool version checked before execution |
| libfuzzer-sys | `0.4.13` | Separate unpublished `fuzz/Cargo.toml` and generated `fuzz/Cargo.lock`; [tagged source](https://github.com/rust-fuzz/libfuzzer/tree/0.4.13) |
| Fuzz compiler | `nightly-2026-12-19` | [Official dated manifest](https://static.rust-lang.org/dist/2026-12-19/channel-rust-nightly.toml), `rustc 1.103.0-nightly (f80689d74 2026-12-18)` |

The dated nightly manifest has SHA-256
`a30b130a281e1117b626b0255af5207c3bb1d9b0777db1199695f722001411a6`.
The execution target is explicitly `x86_64-unknown-linux-gnu`. The official
cargo-fuzz Linux binary itself targets musl and otherwise chooses its own build
target; that implicit target is incompatible with this GNU sanitizer setup.
There is no stable-compiler fallback or `RUSTC_BOOTSTRAP` override.

Provision outside the checkout before invoking the offline verification plan.
Source installation, where used, must preserve the package locks:

```sh
cargo install --locked --version 27.1.0 cargo-mutants
cargo install --locked --version 0.13.2 cargo-fuzz
rustup toolchain install nightly-2026-12-19 --profile minimal
cargo fetch --locked
cargo fetch --locked --manifest-path fuzz/Cargo.toml
```

For the qualified Linux host, the official bounded release downloads avoid
duplicate tool compilation. Both archives contain a top-level executable named
after the tool. Verify the archive before extraction or execution.

| Official release asset | Archive SHA-256 |
| --- | --- |
| [cargo-mutants-x86_64-unknown-linux-gnu.tar.gz](https://github.com/sourcefrog/cargo-mutants/releases/download/v27.1.0/cargo-mutants-x86_64-unknown-linux-gnu.tar.gz) | `dfe6dc37d0342c891d2829b5a695aa57c2d0edecef7e7d0399a30cc6e206411e` |
| [cargo-fuzz-0.13.2-x86_64-unknown-linux-musl.tar.gz](https://github.com/rust-fuzz/cargo-fuzz/releases/download/0.13.2/cargo-fuzz-0.13.2-x86_64-unknown-linux-musl.tar.gz) | `b5b704018b63e0f151c17a057ac53b5111e1db545d1b9f72fee79f08a545931c` |

Proptest is MIT OR Apache-2.0; cargo-mutants is MIT; cargo-fuzz is MIT OR
Apache-2.0; libfuzzer-sys declares `(MIT OR Apache-2.0) AND NCSA`. The development
dependency audit must evaluate the actual locks, including the libFuzzer licence
conjunction. These facts do not select a licence for Align or establish registry
eligibility. The fuzz workspace has `publish = false` and does not become a
runtime dependency of Align.

## Generated and independent tests

`tests/property_contracts.rs` runs four Proptest properties, each with 128
accepted cases. `ALIGN_ASSURANCE_SEED` supplies the replay seed (default
`20261220`). Generators construct valid bounded cases without filtering: at most
24 generated records for round trips, 8 nodes and 15 hyperedges for graph cases,
and 31 generated additional requirements for coverage. Local and global reject
limits are zero. Shrinking is bounded to 4096 iterations. A failure prints the
seed and Proptest's minimized input into the collector's retained test log;
failure persistence is disabled so no regression file is written inside the
checkout. Replay the same seed and test, then add any discovered minimized case
as an ordinary reviewed regression test.

| Property | Independent or metamorphic check |
| --- | --- |
| Versioned round trip | Parse, normalize, parse again; preserve public fields and identities; legal unordered-inventory permutations preserve normalized bytes |
| Directed N:M graph traversal | A bounded bit-mask fixed-point oracle activates an edge only when every premise is present; test both directions, cycles, parallel edges and legal input permutations |
| Coverage accounting | Independently partition generated inventory into applicable/present, inapplicable, missing, unknown and negative; compare exact bucket counts, mapped full coverage and undefined empty denominators |
| Review replay | A method-revision change withdraws the derived decision once while preserving the original history; replay against the exact original snapshot restores its original accepted meaning |

An additional test observes invalid metamorphic relations: removing a required
premise must change reachability, and swapping directional endpoints must change
the normalized document. An invalid relation is not silently admitted as an
invariance. These tests exercise deterministic structure and review binding;
they do not validate a semantic model or authorize scientific use.

The full and minimal-feature Cargo suites both run the generated tests. Native
test logs must use `--nocapture` to retain the `ALIGN_PROPERTY_RESULT` records.
Each success record names the property, seed, accepted case count and zero
rejections. An absent result or failed property is not evidence of 128 completed
cases. The existing native result collector also reconciles actual test totals
against the suite inventory; feature-dependent tests need separate inventories.

## Mutation evidence and controls

The product run deliberately selects a bounded, declared risk area: binary
operator mutations in `AlignmentDocument::from_json`, the contract `text`
validator, and graph `spend`. These are input-byte, text-byte/control-character,
and graph-work guards. It is not a whole-library mutation score. The selection
is fixed in `MUTATION_FILTER` and appears with the exact argv in `result.json`.
The adapter records the enumerated inventory, requires 1..128 unique selected
mutants, and requires the execution inventory and every completed identity to
match. It never removes survivors or marks them equivalent to improve a score.

The unmodified baseline must build and pass its tests. The product run uses all
minimal-feature tests, a copied tree, no configuration overrides, no shuffling,
no cached-result iteration, one mutation worker and two Cargo tasks. Both
`--locked` and `--offline` apply to the child Cargo commands. Per-mutant build and
test bounds are 180 and 60 seconds; the complete tool invocation is bounded to
1200 seconds by the shared collector.

The adapter reconciles tool totals to actual build/test phase statuses and
reports these mutually exclusive outcomes:

| Outcome | Treatment |
| --- | --- |
| Killed | Mutation test phase failed after a viable build |
| Survived | Mutation test phase passed |
| Unviable | Mutation build/check failed; excluded from the viable denominator |
| Timed out | A phase exceeded its bound; excluded from the viable denominator |
| Error or check-only success | No usable mutation-test result; excluded from the viable denominator |

The reported ratio is `killed / (killed + survived)`, with its integer numerator
and denominator retained. When the denominator is zero, the ratio is null.
Equivalent and uncovered counts are null because this invocation does not
measure them. A nonzero exit, compiler error or timeout cannot become a kill.
Product verification fails on any survivor, unviable outcome, timeout or error;
the raw evidence remains available for diagnosis and test improvement.

Four disposable, dependency-free crates test the actual mutation tool. They
have a passing unmodified baseline and exactly one selected mutation each:

| Mode | Deliberate control and expected observation |
| --- | --- |
| `mutation-control-killed` | Change a returned `true` to `false`; an asserting test fails; tool exit 0 and one killed mutant |
| `mutation-control-survived` | The same return change with a test that only calls the function; tool exit 2 and one survivor |
| `mutation-control-unviable` | Change a const array-length function from 1 to 0; the mutated crate fails to compile; tool exit 0 and one unviable mutant |
| `mutation-control-timeout` | The mutation activates a bounded-by-the-tool sleeping loop; tool exit 3 and one timeout |

An expected-negative control succeeds only when the raw classification and
actual tool exit match its declared outcome. Its underlying nonzero exit is
retained. The Python parser-contract unit tests use explicitly synthetic report
objects; those unit tests are not substitutes for these executed tool controls.

## Bounded functional fuzzing

`fuzz/fuzz_targets/contract_roundtrip.rs` consumes public UTF-8 byte inputs of at
most 4096 bytes. It exercises strict parsing and, for valid documents, canonical
normalization, reparse stability and standard identity equality. It does not
generate external requests or use private data. The corpus starts with the
hand-authored version-one compatibility fixture and an empty valid inventory.

The adapter copies only the fuzz manifest, target and admitted lock into a new
external workspace, changing the copied path dependency to the absolute source
checkout. Corpus, artifacts, logs and target output remain external. It checks
the lock with `cargo metadata --locked --offline`, executes offline and rejects
any lock-byte change. This is needed because cargo-fuzz 0.13.2 does not expose a
Cargo `--locked` flag on its run command.

The engine is bounded to 5000 runs, 4096 input bytes, a 2-second input timeout,
512 MB resident memory and 30 seconds of fuzzing; the complete build/run process
has a 600-second collector bound. It uses one worker and an explicit nonzero
32-bit seed. The report's executed-run denominator comes from matching terminal
libFuzzer records, not the configured maximum. A build failure, missing terminal
record, zero inputs, crash artifact, panic or sanitizer failure cannot pass.

LeakSanitizer can fail to initialize or finish in a tracing/ptrace-constrained
interactive workspace. A local run observed 5000 completed inputs followed by
that fatal runtime error and an empty-input artifact. That run remains failed
and inconclusive for product fuzz qualification. Complete qualification needs
the supported hosted Linux environment; disabling leak detection is not an
accepted workaround for this gate.

`fuzz-control` enables only the test workspace's `failure-control` feature and
supplies `align-fuzz-control`. The target intentionally panics with
`ALIGN_EXPECTED_FUZZ_CONTROL`. Success of this control requires an actual
nonzero child exit, the exact marker, a libFuzzer failure and a retained artifact
containing the exact control bytes. A random compiler or configuration failure
does not satisfy the control. This intentional control is labelled separately
from product findings. A real product failure retains its artifact for replay
and, where appropriate, `cargo fuzz tmin` in the external workspace before a
reviewed regression is added.

## Collector integration and retained evidence

Every mode has the same interface. `OUTPUT` must be new and outside the checkout;
`DONOR_ROOT` must contain the exact collector already pinned by `scripts/verify.py`.

```sh
python -I -B scripts/assurance_effectiveness.py mutation \
  --root "$PWD" --donor-root "$DONOR_ROOT" --output-dir "$OUTPUT" --seed 20261220
```

Other modes are `mutation-control-killed`, `mutation-control-survived`,
`mutation-control-unviable`, `mutation-control-timeout`, `fuzz`, and `fuzz-control`.
The main verification plan registers each invocation as an ordinary collector
check. Allow at least 1500 seconds for the product mutation check, 420 seconds
for each mutation control and 840 seconds for each fuzz mode, including version
checks and preflight. Run the generated properties in the normal feature suites
and the actual mutation/fuzz controls in the deep lane.

Retain `result.json`, command logs, `selected.json`, `mutants.out` reports/logs/
diffs, and fuzz corpus/artifacts. `result.json` includes actual argv, environment,
child exit, duration, timeout, bounded-log status and SHA-256 identities of the
logs and raw reports. Exclude `**/cargo-target/**` and disposable `**/tmp/**` build
state from artifact uploads; it is not evidence. The shared collector caps each
direct command log at 128 KiB and the adapter fails on truncation. Mutation JSON
reports are limited to 8 MiB each. Partial and failed runs are kept, not silently
replaced by a later success.

These results establish only the executed candidate's bounded software
behaviour. Receiving-commit reconciliation, dependency admission, release
packaging, external consumers, semantic calibration, runtime commissioning and
operating observation remain distinct evidence obligations in their tracks.
