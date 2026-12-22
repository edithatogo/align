# Operations, observation and recovery

## Observation contract

The maturity window is **at least 14 consecutive calendar days after the relevant
automation and supported consumers are commissioned**. It additionally needs two
natural scheduled maintenance observations, two accepted relevant dependency,
tooling or supported maintenance changes, and one actual restore/rollback exercise.
Manual dispatches and synthetic empty changes do not count. A material workflow,
policy, runtime or consumer change restarts the affected observation scope.

The window has not started merely because a plan or a PR passes. Record its actual
start, commissioning revision and configuration in the canonical observation
record when those gates are received. The earliest end is the recorded start plus
14 calendar days; acceptance also waits for the required real events. Do not
backdate the start to repository creation or infer observations from badges.

## Initial budgets and ownership

| Item | Declared initial policy |
| --- | --- |
| Evidence freshness | Central eight-day default; stale/missing observations remain unknown |
| PR and receiving checks | Full applicable deterministic surface; zero automatic test retries |
| Scheduled deep assurance | Weekly canonical schedule; extra manual run is labelled manual |
| Public runner budget | Standard free public GitHub runners only; two Cargo build jobs; one current run per ref |
| Assurance wall limit | Workflow and bounded child-command limits; timeout is failure or inconclusive, never pass |
| Raw CI artifacts | Seven-day hosted retention; cleared durable acceptance summaries persist in Git |
| Private evidence | Existing authorized private store and its retention/access contract; never public CI uploads |
| Triage/support owner | Repository maintainer `edithatogo`; security response in `security-model.md` |
| Review cadence | Dependency/health intake weekly; applicability quarterly and before each release/new interface |
| Agent repairs | Canonical maximum three repair rounds and 2700 seconds; no parallel integration writer |

Record actual runner minutes, concurrency, artifact sizes, failures, review rework
and acceptance denominators rather than claiming these initial limits have been
met. New spending, credentials and paid runners are outside this operating scope.

## Recovery procedure

Preserve the immutable source/lock/toolchain and cleared input/result identities
before changing a consumer. Run the candidate in shadow mode into a new external
directory. Compare every output, error, missing value, denominator and provenance
field with its accepted route. Do not overwrite the previous analysis or alter
its frozen runtime.

On a failed candidate, restore the previous consumer binding and reviewed pins,
verify the archived hashes, and execute its real contract again. Discard optional
memoisation and reconstruct from canonical snapshots. An interrupted update must
leave the previously accepted outputs intact. Record recovery duration and any
missing source/output; a source-only hash comparison is not consumer replay.

To disable automation, change only the relevant canonical capability switch or
the local disabled cycle configuration through its existing owner. Preserve
observations and attempts. Re-enable only after bounded canary and receiving
evidence for that capability. Startup retry remains off until the existing F03
pilot independently qualifies it; ordinary test failure is never startup failure.

## Support and retirement

Intake a non-sensitive case with source revision, stable error code and expected
contract. Classify whether it concerns a software defect, rights, an unsupported
interface, scientific interpretation or operational authority. Record remediation,
independent review, protected reception and consumer follow-up separately.

Do not remove the retained bridge until every required caller has migrated and
rollback remains available. Deprecations require a supported alternative and a
versioned notice. No archival, visibility change, deletion, registry publication
or withdrawal of historical analysis is implied by track closure. Sustained
operation and recurring maintenance remain open after an engineering delivery.

## Representative workload budgets and deferrals (2026-12-22)

Observed on two matched uninstrumented `cargo bench --locked --bench recompute`
runs (macOS ARM64, Rust `1.100.1`, `/usr/bin/time -l`, peak RSS `45,678,592` bytes,
peak memory footprint `17,777,336` bytes; Linux RSS collected in
`.github/workflows/release-validation.yml`):

| Workload | Size | Median (µs, run 1 / run 2) | Max (µs, run 1 / run 2) | Wall budget |
| --- | --- | --- | --- | --- |
| `sparse` traversal | 256 nodes, 255 assertions | 246 / 242 | 370 / 258 | 2 s / iter |
| `cyclic` traversal | 256 nodes, 256 assertions | 231 / 233 | 241 / 283 | 2 s / iter |
| `dense` traversal | 32 nodes, 992 assertions | 516 / 512 | 755 / 532 | 2 s / iter |
| `lineage-replay` (full) | 1 / 16 / 64 assertions | 63/62, 1141/1133, 9565/9590 | 71/69, 1229/1192, 10110/10616 | 2 s / iter |
| `lineage-replay` (warm cache) | 1 / 16 / 64 assertions | 45/44, 768/772, 6546/6688 | 47/47, 820/781, 7137/16253 | 2 s / iter |

Hardware/CI timeouts are separate from these per-iteration workload budgets.
Because every workload completes in under ~17 ms (more than 100× below the 2 s
budget), `Rayon` parallelism and `Salsa` incremental recomputation remain
explicitly deferred until a named consumer demonstrates an unmet latency budget.

## Proportionate FAIR and Scorecard assessment

Repository `community/profile` health is `100%` (local + org defaults), license
is `Apache-2.0`, `CITATION.cff` is present without an invented DOI, and
Scorecard reports `BranchProtectionID`, `LicenseID`, and `FuzzingID` fixed.
Open Scorecard posture items (`SASTID`, `CodeReviewID`, `MaintainedID`,
`CIIBestPracticesID`) reflect solo-maintainer workflow / unpublished candidate
status and are tracked as advisory posture signals rather than universal release
blockers.
