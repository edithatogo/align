# Deterministic assurance

This harness qualifies Align's implemented control surface and deterministic Rust core. The core supplies versioned mapping contracts, evidence review, bounded graph/coverage and independent public retained-function parity. The selected original baseline has been replayed and independently reviewed. The registered native consumer check has separate [cleared receiving acceptance](reviews/2026-12-20-native-consumer-status.json). Broader consumer adoption and the remaining deep-assurance criteria retain their own gates. Passing the implemented-scope harness does not close A16 or confer scientific authority.

The [foundation candidate index](reviews/2026-12-20-a16-foundation.json) preserves
earlier hosted attempts and review history. The [foundation receiving evidence](reviews/2026-12-20-a16-reception.json)
records ordinary integration at `7c3cb90bec9845a913174ec3faac32f79c604d0b`,
all 18 deep checks, 101 tests without skips and verified artifact digests.
WP-A16-ASSURANCE and A16.01/A16.03/A16.07 are received for that implemented
surface; the remaining A16 tasks retain their own gates.

Core PR6 has been received with the [exact candidate and receiving evidence](reviews/2026-12-20-core-reception.json). The independent checks bind native/domain suites, source and artifact identities, the receiving deep lane and provider processing. The registered A07 native check has separate independently reviewed receiving acceptance; its exact restricted evidence stays private. WP-CORE-IMPLEMENTATION remains active for the continuing PR8 candidate and its unfulfilled gates.

## Reuse and source identities

Align imports the command collector from
[Digital Equity at 0abdd804](https://github.com/edithatogo/digitalequity/blob/0abdd804f40105f76027c4324607b619c7006b44/tools/verify.py).
The adapter verifies its SHA-256 before import and rejects symlink components.
It reuses command deadlines, process-group termination, bounded logs, check
dependencies, source identities and fresh external evidence directories. It
does not copy the donor implementation or infer a distribution licence.

The [standards lock](standards-lock.json) identifies the received producer at d88303bf. Updating a pin requires reviewing and requalifying the changed contract. The receipt schema/verifier, coverage normalizer and tooling locks remained byte-identical in the 20 December review; privacy and Conductor changes require separate compatibility checks. Source hashes cover the consumed privacy
wrappers, policy registries, configuration, installer and dependency locks. The
full cleartext digests use the standard sha256sum layout in
[standards-source.sha256](standards-source.sha256); parsing rejects malformed,
duplicate, escaping or missing entries. Historical scanner findings remain
subject to the unchanged canonical exact-finding review process.

| Tool | Admitted version or identity | Use |
|---|---|---|
| Main Python | 3.15.3 | Hosted assurance and coverage |
| Privacy Python | 3.15.1, isolated | Canonical scanner qualification |
| Rust | 1.100.1 | Native core and its contract suites |
| cargo-llvm-cov | 0.8.7 | Actual native source coverage |
| cargo-deny | 0.22.2, locked source installation | Advisories, licences, bans and sources |
| coverage | 7.18.0, canonical hash lock | Actual Python source measurement |
| fastjsonschema | 2.22.3, canonical hash lock | Existing receipt validator |
| uv / Gitleaks | 0.13.10 / 8.30.1 | Canonical privacy provisioning |

The verification tooling adds no runtime dependency to the library. Its deliberately selected Rust dependencies are recorded in [dependency admission](../docs/dependency-admission.md). Reusable collector
improvements should eventually move to the existing standards owner; that
migration belongs with A18 and must preserve receiving consumer tests.

The assurance interpreter remains exactly Python 3.15.3. The canonical privacy guard and Conductor runtime are separately qualified on Python 3.15.1. The privacy wheel builder belongs to the mandatory source inventory. The controller remains disabled.

CI provisions both Python versions without changing the ambient environment, uses their absolute executable paths, and clears inherited shared-library overrides for Python invocations. It checks compiled standard-library imports, exact versions and private prefixes before running the assurance command.

## Provision and run

Use a clean committed checkout. Obtain producer sources at the exact revisions
above; the commands below assume their absolute paths have already been set.
Install the canonical hash-locked Python tooling in a separate environment:

~~~sh
unset LD_LIBRARY_PATH
"$ASSURANCE_PYTHON" -m venv --copies "$ALIGN_TOOLS"
"$ALIGN_TOOLS/bin/python" -m pip install --only-binary=:all: --require-hashes \
  -r "$STANDARDS_ROOT/tooling/estate-evidence-requirements.txt" \
  -r "$STANDARDS_ROOT/tooling/coverage-requirements.txt"
~~~

Provision the pinned Rust toolchain with llvm-tools-preview, cargo-llvm-cov 0.8.7 and cargo-deny 0.22.2. Fetch the locked Cargo dependencies before the offline native lane. The canonical privacy
installer needs Python 3.15.1 and uv 0.13.10:

~~~sh
bash "$STANDARDS_ROOT/privacy/install.sh" "$PRIVACY_PYTHON" "$ALIGN_PRIVACY_ROOT"
export ALIGN_PRIVACY_PYTHON="$ALIGN_PRIVACY_ROOT/venv/bin/python"
export ALIGN_GITLEAKS="$ALIGN_PRIVACY_ROOT/bin/gitleaks"
~~~

All environment and output locations must be outside the Align checkout. The
evidence directory must be new; an existing directory or symlink is rejected.

~~~sh
make verify \
  PYTHON="$ALIGN_TOOLS/bin/python" \
  STANDARDS_ROOT="$STANDARDS_ROOT" \
  DONOR_ROOT="$DONOR_ROOT" \
  ALIGN_EVIDENCE_ROOT="$NEW_EXTERNAL_EVIDENCE"
~~~

| Target | Scope | Expected result when fully provisioned |
|---|---|---|
| make verify-plan | Plan/source pin/central ownership plus independent plan tests | Pass for a coherent source plan |
| make verify-control | All implemented Python suites and canonical receipts | Pass for a clean current control surface |
| make verify | Control surface, nonempty native suites and LLVM coverage, dependency policy and privacy | Pass for that implemented scope |
| make verify-deep | Full implemented scope plus two additional real permutation corpora | Pass for that implemented scope |
| make verify-a16 | Deep checks plus Conductor prerequisites and task readiness | Partial/nonzero while A16 remains unfulfilled |

For the last four targets provide the same three root/output arguments as in
the example. Native-only development checks need an explicit external
CARGO_TARGET_DIR. Local Python 3.12 source checks are supplementary evidence;
they are not the qualified hosted Python execution.

## Check semantics

Every discovered test_*.py suite is included, and the five required suites
remain in the plan even if deleted. Missing files/tools, zero cases, skipped
cases, expected failures, timeouts and absent required output cannot pass.
There is no change-based selection: every candidate takes the full implemented
suite, including shared fixture, schema, dependency, native, packaging and
ambiguous changes.

Plan fixtures are independently authored five-track examples with explicit
expected counts. Invalid controls test ownership, task denominators, local
links, transitive dependencies, producer integrity and malformed canonical
responses. Canonical authority fields must be explicitly false; an empty
object cannot be mistaken for successful validation.

The primary permutation seed is 20261220. Deep runs additionally use 20261221
and 20261222. Each actual corpus records its seed, round and normalized digest.
A positive control demonstrates replay, and a negative control changes
ownership to prove semantic sensitivity. Separate subprocesses use explicit
Python hash seeds with -s and a clean environment; -I is not claimed to honor
PYTHONHASHSEED. These relations apply only to unordered plan inventories.

The empty-source bootstrap guard is removed. Nine named integration suites must be present and nonempty. The native lane requires actual all-feature and minimal-feature execution, warning-free format/lint/documentation, retained-reference replay and source-bound LLVM coverage. Missing targets, zero tests, skipped tests or an empty measured source denominator cannot pass.

## Receipt, coverage and retention

Each run creates verification.json using the canonical v1 schema, plus
manifest.json, source-inventory.json, bounded per-command logs and a separate
receipt-validation.json. The evidence includes actual argv, exits, elapsed
time, source commit/tree and file digests, seed, tool output and failed/skipped
outcomes. Producer identities and explicit environment overrides are retained.
Ignored research data and build caches are outside the declared source scope.

A dirty or changed checkout cannot receive a passing receipt. Failure records
are retained even for malformed prerequisites. The canonical validator checks
offline consistency; authenticity still comes from observed commands and
hosted run/job/artifact identities. The receipt's own digest is not an
independent attestation.

CI measures the Python verification programs, including isolated test children, using
the canonical private-interpreter coverage setup. The existing coverage
normalizer binds source paths and bytes to the actual tested commit. The native lane separately measures the Rust library source and retains its LCOV inventory. A PR
merge commit is never relabeled as its head. A separate job with OIDC receives
only the validated measurement artifact and submits it to Codecov. Provider
processing must be observed independently; submission alone is not acceptance.
Uncovered critical branches receive review rather than an arbitrary universal
percentage target.

The public runner keeps bounded JSON/log artifacts for seven days. Cargo
outputs, scanner environments, caches and raw private inputs are excluded.
Inherited credential variables are removed from command execution; privacy
wrappers retain safe summaries. Local evidence remains local until reviewed
for its destination. There are no automatic retries and no quarantine
exemption: a skipped required proof fails. Any later quarantine needs a named
owner, expiry and separate replacement proof.

## Remaining A16 acceptance

| Criteria | Current implementation or required prerequisite |
|---|---|
| A16.01 | One-command adapter, canonical receipts and complete implemented-scope checks |
| A16.02 | Independent plan/harness fixtures and public directions/conflict/missingness/denominator/retained-function cases exist; the selected original reference replay is verified separately; broader required independent oracles remain with A16 |
| A16.03 | Full PR lane; deep receiving-main, manual, weekly and release lanes; actual runtime retained |
| A16.04 | Meaningful plan permutations/replay controls exist; broader native property campaigns remain required |
| A16.05 | Eight declared evidence/review guard mutations were detected; broader mutation and fuzz qualification remain open |
| A16.06 | Source-bound Python and LLVM measurement and actual Codecov processing are verified separately; broader coverage-effectiveness criteria remain with A16 |
| A16.07 | Real failure/timeout/skip/empty-suite controls, external bounded retention and zero retries |
| A16.08 | Independent review and repairs bind to each exact candidate |
| A16.09 | The public core prerequisites have receiving evidence; keep the unfulfilled A16 criteria open |

Broader native property, mutation, fuzz and historical-parity commands require
nonempty named suites and independent oracles. Record killed, surviving,
uncovered, equivalent, error and timeout counts separately; retain minimized
counterexamples. Their absence is a required hold, not an optional deferral.

The [A16 plan](tracks/A16-deterministic-assurance/plan.md) owns acceptance
markers. The DAG owns milestone readiness. This document and passing
infrastructure checks grant no scientific, clinical, publication or operating
authority.

The six-column track summary, totals, prerequisites and requirement ownership are checked against the plans and DAG. Receiving-main pushes also run the two extra permutation corpora. Post-measurement source checks cover the complete tracked and untracked inventory, including tests, coverage configuration and producer manifests. Ignored external-tool checkouts remain outside that inventory.
