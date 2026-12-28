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

## Local repair proposals

The integrator assigns one writer, a task and a list of paths on a fresh
branch from the current public default branch. An assigned agent can edit
source, tests and documentation to address a public issue, resolve a
conflict, prepare a merge, fix quality, safety or privacy problems, or
implement a ready Conductor task. Keep review and acceptance records,
workflow changes, PR actions and merging with the integrator.

Use the [assurance environments](../conductor/assurance.md). Keep
`STANDARDS_ROOT` at the plan lock. For the proposal check only, point
`REPOSITORY_STANDARDS` at a separate clean checkout of
`edithatogo/repository-standards` at
`06cbb4d763719f0ef00ea22b519c9f496482b8de`.

```sh
export REPOSITORY_STANDARDS ALIGN_PRIVACY_PYTHON STANDARDS_ROOT
make maintenance-check PYTHON="$ALIGN_TOOLS/bin/python"
```

Run this before committing. It uses the existing privacy environment for
the YAML reader and the assurance environment for planning tests. Compare
every reported path with the assignment. Stop on any mismatch or failed
check. Run the affected tests, commit the reviewed changes on the task
branch, then run `make verify-deep` on that clean commit with fresh
external evidence. Follow the [review and receiving steps](../conductor/workflow.md).

This path uses public or synthetic inputs and requires no paid review,
model API or hosted write token. The disabled Conductor cycle and its
commissioning requirements are unchanged.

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

## Measured CI baseline on `main` (`a5ad95e60eb2be576e0dea27da755f8658f2cf6a`, 2026-12-22)

Measured from the 12 completed GitHub Actions workflow runs on protected `main`
commit `a5ad95e60eb2be576e0dea27da755f8658f2cf6a` (via GitHub REST job
`started_at`/`completed_at` and artifact `size_in_bytes` metadata):

| Workflow | Event | Run ID | Executed / skipped jobs | Runner time (s) | Artifacts (bytes) |
| --- | --- | --- | --- | --- | --- |
| `CI` | `push` | `51170838255` | 6 / 0 | 1,096.0 | 5 (556,943) |
| `CodeQL` | `dynamic` | `51170839544` | 3 / 0 | 406.0 | 0 (0) |
| `Release validation` | `push` | `51170838163` | 1 / 0 | 306.0 | 1 (324,991) |
| `Standards automation` | `push` | `51170838324` | 6 / 8 | 103.0 | 4 (16,231) |
| `Scorecard supply-chain security` | `push` | `51170837752` | 1 / 0 | 38.0 | 1 (16,783) |
| `Privacy and secrets` | `push` | `51170837820` | 1 / 0 | 27.0 | 0 (0) |
| `Conductor plan` | `push` | `51170837778` | 1 / 0 | 19.0 | 0 (0) |
| `Maintenance events` | `workflow_run` | `51170934762` | 1 / 2 | 16.0 | 1 (541) |
| `Maintenance events` | `workflow_run` | `51173208694` | 1 / 2 | 15.0 | 1 (541) |
| `Merge conflict reconciliation` | `workflow_run` | `51171020899` | 1 / 0 | 21.0 | 1 (628) |
| `Merge conflict reconciliation` | `push` | `51170838494` | 1 / 0 | 15.0 | 1 (628) |
| `Merge conflict reconciliation` | `workflow_run` | `51173209036` | 1 / 0 | 14.0 | 1 (628) |

Totals for this single `main` commit cycle: **`2,076.0 s` (`34.60` runner-minutes)**
across **24 executed jobs** (12 expected event-skipped jobs), peak observed
concurrency **`16` concurrent jobs** (within the 20-job free-tier cap), and
**`917,914` bytes (~0.88 MiB)** across **16 hosted artifacts**. Natural weekly
scheduled runs and multi-week trend baselines remain `unknown` until `A18.04`
and `A22.04` observe them.

## Scoped maintenance incident response record (`held_unreviewed_workflow`, 2026-12-22)

- **Intake:** `Maintenance events` failed `observe-startup` on `main`
  `5ff21f3b9e399c996bc0e0b9867b8b3f540ba80c` in runs `51095680493`
  (`2026-12-22T15:26:58Z`) and `51097858570` (`2026-12-22T15:36:25Z`) with
  `outcome: "held_unreviewed_workflow"`.
- **Classification & owner:** Standards-pin workflow blob drift (not a library
  defect or security vulnerability); owner `edithatogo`.
- **Root cause:** `edithatogo/repository-standards@44a0142a` still recorded the
  pre-PR-#15 `ci.yml` blob (`5e1b01e5b99318a5878c3f0397191e32d62236d6`) and
  `conductor-plan.yml` blob (`6b3d3dd2cc21dd1a0c0460bf590f3edb0b913083`) while
  `align` `main` carried `f8f35c515f93b5e3a4a9446cdc6cc57e7ddecdef` and
  `128c948663003a024454f4750e2f786a5dbb9582`.
- **Decisions:** Update the canonical reviewed workflow blobs upstream in
  `edithatogo/repository-standards#652` (`51e0e66f7c0d21245e1812523ddf4da1328ad043`)
  rather than weakening `observe-startup`; leave `ci.yml`, `conductor-plan.yml`,
  and `conductor/standards-lock.json` untouched; regenerate managed callers with
  `managed_drift: []` in `edithatogo/align#18`; accept both Codex P1 findings
  (`67531066`, keeping `A22.02` and `A22.06` open until measured evidence existed).
- **Review & protected reception:** Squash-merged `align#18` without `--admin`
  as `a5ad95e60eb2be576e0dea27da755f8658f2cf6a` (`2026-12-22T21:10:53Z`) after
  18/18 executed PR checks passed and Codex code review returned zero findings.
- **Follow-up verification:** Post-merge `Maintenance events` runs `51170934762`
  (completed `2026-12-22T21:11:40Z`, for `Conductor plan`) and `51173208694`
  (completed `2026-12-22T21:22:35Z`, for `CI`) both passed with
  `observe-startup: success`.
- **Elapsed times:** Active remediation `33m 25s` (`20:49:10Z` to `21:22:35Z`);
  total time from first failed run to verified recovery `5h 55m 37s`
  (`15:26:58Z` to `21:22:35Z`).
- **Unresolved follow-ups:** `A18.04` (natural scheduled runs),
  `A18.06`/`A18.07` (isolated Conductor controller runtime and canary),
  `A22.04`/`A22.05`/`A22.07`–`A22.10` (14-day window, restore/rollback, and
  effectiveness tracking), and the pre-existing `actionlint` `cache-mode`
  warning in `merge-conflict-reconcile.yml`. One resolved scoped incident does
  not establish production incident frequency.
