# Executable acceptance recipes

These recipes bind each task's output to a command or a bounded observation. **R00, the native R01 checks, the core R02 suites, public-reference R03 checks and local R06 measurement now have implementations.** Private historical replay, hosted provider processing and later-stage recipes remain separately qualified implementation deliverables. Create the named suite before using its recipe; a missing target, zero selected tests, unavailable tool or empty result is not acceptance. Commands use the qualified runtime and actual pinned tool versions, not whatever happens to be installed.

Execute only the operation named by a task, not every operation grouped under a recipe. Baseline read-only observations and tabletop exercises do not require a commissioned agent runtime. Use an authorised checkout and an evidence directory outside it. `STANDARDS_ROOT` identifies the reviewed canonical checkout; `ALIGN_EVIDENCE_ROOT` is a private external output directory. Actual argv, values, toolchain, fixture hashes and exits belong in the receipt. Paths/variables below are operator-supplied locations, never model-selected shell commands.

## R00 — Plan, ownership and context

Available now:

```sh
make verify-plan STANDARDS_ROOT=/absolute/path/to/repository-standards
```

This checks pinned producer bytes, requirement/task/link coherence and invokes the existing central resolver. To inspect readiness/context:

```sh
python3 -I -B "$STANDARDS_ROOT/scripts/work_packages.py" --root . --manifest conductor/work-packages.json --dag conductor/dependencies.json ready
python3 -I -B "$STANDARDS_ROOT/scripts/work_packages.py" --root . --manifest conductor/work-packages.json --dag conductor/dependencies.json context WP-A00
python3 -B "$STANDARDS_ROOT/scripts/conductor_cycle.py" plan --root . --config conductor/cycle.json
```

Cycle planning requires a real branch/remote/commit matching the declared package. It runs no model and grants no authority. Actual execution needs the separately qualified canonical Python 3.15.1, official Conductor lock, isolated runtime and A18 commissioning. Align's assurance checks use Python 3.15.3 separately; source-only compatibility is not Conductor commissioning. Record local source-only interpreter checks accurately if the qualified runtime is unavailable.

## R01 — Native library checks

Available native checks:

```sh
make verify-native
```

This runs format, locked Clippy, locked tests and documentation with warnings denied. A16 extends `make verify` to all applicable local gates and canonical receipts. For implemented supported feature sets, run:

```sh
cargo test --locked --no-default-features
cargo test --locked --all-features
cargo test --locked --doc
```

Record actual test names/counts and scope. An empty individual library/doctest target is recorded separately; all required implemented integration suites must collect nonzero tests. A19/A20 define meaningful mutually supported feature/platform combinations rather than assuming all combinations work.

## R02 — Named contract suites

The plan names a Cargo integration-test target, for example `contracts`, `evidence_contracts`, `graph_contracts`, `coverage_contracts`, `bridge_contracts`, `disposition_contracts`, `consumer_contracts`, `compatibility_contracts`, `resource_contracts` or `recovery_contracts`. Add `tests/<target>.rs` with independent positive/negative fixtures, then run the full target:

```sh
cargo test --locked --test contracts -- --nocapture
```

Replace `contracts` with the exact target named by the task. Collect its full inventory and observed pass/fail/skip/timeout outcomes; a substring filter selecting nothing is not sufficient. Keep default features and included optional features separately identifiable. Output semantics—not the shape of implementation—are the oracle.

## R03 — Differential migration and impact

Add `tests/parity.rs` and the retained reference adapter before running:

```sh
cargo test --locked --test parity -- --nocapture
```

Bind each paired run to identical input/edition/rights and exact old/new methods, runtime, lock/configuration/seed. Compare every discrete value exactly and numeric values only within predeclared justified tolerances. Preserve unmatched records, denominators, errors and uncertainty. A public synthetic suite is independent of restricted reference replay; actual private execution stays in its authorised environment. Every material difference gets a versioned impact disposition and consumer rollback evidence.

## R04 — Effective assurance

`make verify-deep` is implemented; use the three root/output arguments and qualified runtimes in [assurance](assurance.md). It runs bounded native Proptest, focused cargo-mutants and cargo-fuzz targets, their real sensitivity controls and additional seeds. The full hosted lane runs for every candidate because schema/dependency/shared-fixture changes affect the entire supported surface. Tool versions, operator/target corpus, workers, timeouts and seeds are explicit. Preserve known-failing controls and any minimized counterexamples; a local sanitizer environment failure remains failed until a supported hosted run succeeds.

Run the full affected suite and meaningful property/metamorphic corpus. Report coverage, generated/executed/selected tests, mutation killed/surviving/equivalent/uncovered/error/timeout counts and fuzz failures separately. Quarantine has an owner/expiry. No skipped/timeout result is counted as a killed mutant or a successful proof. Performance measurement runs separately from these instruments.

## R05 — Security, privacy and dependencies

Use the existing pinned central `rust-dependency-policy.yml` and privacy action; when the admitted CLI is available, `cargo deny check` checks advisories, licences, bans and sources. Review the actual feature/dependency tree with `cargo tree --locked -d` and `cargo tree --locked -e features`.

A17 qualifies relevant OpenGrep/workflow scanning and native alert observation using existing pinned direct/local/read-only controls. A18 later receives their cumulative-profile orchestration; A17 does not depend on that enrollment. Capture scanner/tool/database identities, actual scope/exits and redacted findings. Acknowledge inaccessible alerts as unknown. Use positive/benign negative fixtures at trust boundaries; never conceal a failed scan or infer a release licence. The unpublished authored-source exception requires `publish=false`; transitive licence checks remain in force.

## R06 — Coverage and provider evidence

The core implementation has replaced the empty-source guard with measured LLVM coverage. With the admitted cargo-llvm-cov and external output directory, measure:

```sh
cargo llvm-cov --locked --workspace --all-features --lcov --output-path "$ALIGN_EVIDENCE_ROOT/lcov.info"
```

Verify nonzero in-scope source inventory, report paths/counts and digest. Retain the exact report artifact and measured commit; do not relabel a PR merge ref as head. Use the canonical separate Codecov OIDC submission with that artifact, then independently observe provider processing and required statuses. A successful upload/config validator alone is not provider acceptance. Audit uncovered critical logic instead of pursuing a misleading universal percentage.

## R07 — Performance and native resource budgets

A20 adds real benchmark targets and a matched baseline/candidate protocol using Criterion or an existing qualified harness. Run `cargo bench --locked` for the selected targets on comparable hardware, uninstrumented and with a predeclared warmup/repetition/cache policy. Record correctness first, wall time, actual peak-memory/disk/thread observations and missing counters. Bound expensive work and treat noisy/missing measurements as inconclusive. Compare improvements only within the declared supported workload and uncertainty rule.

## R08 — Docs and user experience

Run `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps`, `cargo test --locked --doc`, and the documented packaged example in a clean consumer. Validate local links and actual product/version/citation metadata using canonical tools. Observe terminal/docs accessibility: meaningful text and labels, no color-only meaning, usable error/recovery guidance. Browser/UI tests become applicable only if those surfaces exist.

## R09 — Canonical adoption and live observations

Before enrollment, independently inspect the exact repository snapshot, existing workflow runs, inherited community files, source applicability and read-only settings/alert observations. Record unavailable or partial permissions as unknown. These baseline observations satisfy the relevant A00/A17/A21 task scope without requiring A18.

For A18's generation/commissioning operations only: after Align is actually enrolled in the **received** cumulative profile, from a clean standards checkout whose HEAD matches the reviewed pin:

```sh
python3 -I scripts/maintenance_profile.py --repo edithatogo/align --pin "$REVIEWED_STANDARDS_SHA" --output ../align-callers-candidate
python3 -I scripts/maintenance_profile.py --repo edithatogo/align --pin "$REVIEWED_STANDARDS_SHA" --check ../align
```

The output directory must be new. Enrollment must first exist centrally; the generator correctly refuses an unenrolled consumer. Receive the coordinated profile, generated callers, local collector/advisory and source checks. Record actual workflow names/IDs/blob identities, events, head/base, runs/jobs/artifacts, provider observations and all skips/failures. Independently re-observe settings/rulesets, inherited community applicability and permissions. Keep unqualified retry/agentic controls disabled and preserve the existing F03/integration owner.

## R10 — Review, receipts and receiving evidence

Reuse `schemas/verification-receipt.schema.json` and the existing verifier. Do not invent a replacement receipt or infer authentic execution from its schema. A16's collector must retain exact repository/revision, command argv/exits/duration, environment/toolchain, inputs/configuration/seed, artifact hashes, failures/skips/unknowns and scope. A minimal verification invocation is:

```sh
python3 -I "$STANDARDS_ROOT/scripts/verify_receipt.py" "$ALIGN_EVIDENCE_ROOT/verification.json" --sha256 "$TRUSTED_RECEIPT_SHA256" --repository edithatogo/align --revision "$TESTED_REVISION" --require-check native --not-before "$TRUSTED_FRESHNESS_CUTOFF"
```

Use independently established expected digests/revision/cutoff and all actually required check names, not values copied uncritically from the same receipt. Fresh independent read-only review records findings/disposition for exact bytes. Reconcile protected checks, ordinary integration and receiving main; an exact-head pass does not attest later changed bytes. Store sensitive raw evidence privately and publish only cleared references. No empty or generated receipt closes a gate.

## R11 — Reuse and dependency decisions

For each actual reuse/adoption: inspect callers and existing alternatives; read primary upstream release/licence/security/platform information; resolve the latest stable compatible candidate; record exact version/commit/features/lock, source rights, MSRV, dependency closure/native builds, provider evidence, Align receiving tests and rollback. Choose retain/wrap/extract/port/reject/defer with a concrete reason. Upstream generic fixes stay in their existing owner's candidate; Align imports the received revision and tests its own contract.

## R12 — Research and model evidence

Use the canonical research definition/attempt contract. After constructing a real record, run:

```sh
python3 -I "$STANDARDS_ROOT/scripts/research_evidence.py" verify "$ALIGN_EVIDENCE_ROOT/research-run.json"
```

Retain preregistered estimand/task, independent reference provenance, grouped holdouts, exclusions/missingness, method/model/runtime/device/configuration/seed, raw attempts, resource use, effects/uncertainty/negative findings and review cost. Independently verify eligible archival transfers and immutable Hugging Face revisions through the existing authorised pipeline. Restricted assets remain withheld. Model stages are candidate → fixture-qualified → independently-evaluated → shadow-observed → operationally-admitted → monitored/retired; each transition has its own evidence.

## R13 — Package, provenance and distribution

After resolving name/licence/dependency distribution, inspect/build:

```sh
cargo package --locked --list
cargo package --locked
```

Compare package contents to an explicit source allowlist, extract the real artifact into a clean consumer and run supported examples/contracts. Compare repeated clean builds and retain justified nondeterminism separately from reproducibility. Reuse the canonical release-supply-chain assembly/verification and independently verified hosted attestation for exact artifacts/source/toolchain/lock/SBOM/fresh audit. Verify publication authorisation only at the actual release transaction. Test reinstall/rollback and document yank/revocation; offline consistency establishes no SLSA level or registry publication.

## R14 — Operational exercises and observation

For commissioning and sustained operation, execute A18's real bounded authorised canary and A22's declared observation window. Earlier tasks may execute their own specified non-sensitive tabletop or local failure/rollback exercise independently; those do not attest commissioned operation. Collect natural schedules, accepted update/change cycles, controller success/rejection/exhaustion/timeout/interruption/resume, stale-head refusal, retention/restore and rollback. Observe actual downstream replay and support/incident handling with non-sensitive scenarios. Report CI time, costs, review rework, acceptance denominators, failures and unknowns. Disable/revert controls without losing durable evidence. A manual success, dry run, tabletop or plan result is labelled accurately and never substitutes for the corresponding real observation.
