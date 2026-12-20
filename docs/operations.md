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
