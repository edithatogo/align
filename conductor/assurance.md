# Deterministic assurance

This harness qualifies Align's implemented control surface. A16 also requires
real mapping contracts, evidence semantics and retained-reference parity. At the received
foundation source those components are absent, so A16 remains blocked by
A00, A02 and A03. That source has zero Rust behavior tests. Passing the implemented-scope harness does not
close the track.

The [candidate evidence index](reviews/2026-12-20-a16-foundation.json) preserves
earlier hosted attempts and review history. The [receiving evidence](reviews/2026-12-20-a16-reception.json)
records ordinary integration at `7c3cb90bec9845a913174ec3faac32f79c604d0b`,
all 18 deep checks, 101 tests without skips and verified archive/artifact
digests. WP-A16-ASSURANCE and A16.01/A16.03/A16.07 are received for that
implemented surface; six A16 tasks and the prerequisite gates remain open.
Concurrent core PR #6 has separate domain/native qualification and ownership.

## Reuse and source identities

Align imports the command collector from
[Digital Equity at 0abdd804](https://github.com/edithatogo/digitalequity/blob/0abdd804f40105f76027c4324607b619c7006b44/tools/verify.py).
The adapter verifies its SHA-256 before import and rejects symlink components.
It reuses command deadlines, process-group termination, bounded logs, check
dependencies, source identities and fresh external evidence directories. It
does not copy the donor implementation or infer a distribution licence.

The [standards lock](standards-lock.json) identifies the consumed producer.
Updating that pin requires reviewing and requalifying the changed contract.
The receipt schema/verifier, coverage normalizer and tooling locks remained
byte-identical in the 20 December review; privacy and Conductor source changes
require their separate compatibility checks. Source hashes cover the consumed privacy
wrappers, policy registries, configuration, installer and dependency locks. The
full cleartext digests use the standard sha256sum layout in
[standards-source.sha256](standards-source.sha256); parsing rejects malformed,
duplicate, escaping or missing entries. Historical scanner findings remain
subject to the unchanged canonical exact-finding review process.

| Tool | Admitted version or identity | Use |
|---|---|---|
| Main Python | 3.15.3 | Hosted assurance and coverage |
| Privacy Python | 3.15.1, isolated | Canonical scanner qualification |
| Rust | 1.100.1 | Existing bootstrap toolchain |
| cargo-deny | 0.22.2, locked source installation | Advisories, licences, bans and sources |
| coverage | 7.18.0, canonical hash lock | Actual Python source measurement |
| fastjsonschema | 2.22.3, canonical hash lock | Existing receipt validator |
| uv / Gitleaks | 0.13.10 / 8.30.1 | Canonical privacy provisioning |

No additional runtime dependency is added to the library. Reusable collector
improvements should eventually move to the existing standards owner; that
migration belongs with A18 and must preserve receiving consumer tests.

The primary assurance interpreter remains 3.15.3. The canonical privacy guard
has a separately qualified CPython 3.15.1 builder; its new builder source is
part of the mandatory inventory. The producer's older offline-image builder
does not select this consumer's privacy runtime. The Conductor cycle stays
disabled: source adoption does not commission the newer hosted agent adapter.

CI provisions both Python versions with `update-environment: false` and uses
their absolute executable paths. Each explicit provisioning or Python shell
unsets `LD_LIBRARY_PATH`; restricted child environments also exclude loader
variables. A preflight imports compiled standard-library modules with each
private interpreter and checks its exact version and prefix before native
tooling is installed. This prevents one patch release's shared library from
being loaded by the other interpreter.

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

Provision the pinned Rust toolchain and cargo-deny 0.22.2. The canonical privacy
installer needs Python 3.15.1 and uv 0.13.10; `ASSURANCE_PYTHON` is the absolute
Python 3.15.3 path for the hosted qualification:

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
| make verify | Control surface, exact native bootstrap, dependency policy and privacy | Pass for that implemented scope |
| make verify-deep | Full implemented scope plus two additional real permutation corpora | Pass for that implemented scope |
| make verify-a16 | Deep checks plus Conductor prerequisites and task readiness | Partial/nonzero while A16 remains unfulfilled |

For the last four targets provide the same three root/output arguments as in
the example. Native-only development checks need an explicit external
CARGO_TARGET_DIR. Local Python 3.12 source checks are supplementary evidence;
they are not the qualified hosted Python execution.

## Check semantics

Every discovered test_*.py suite is included, and the four required suites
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

The six-column track summary and its totals are checked against the plans,
DAG and requirement ownership. A plausible but incorrect task count, missing
row, duplicate prerequisite or changed requirement cannot silently pass.

The primary permutation seed is 20261220. Deep runs additionally use 20261221
and 20261222. Each actual corpus records its seed, round and normalized digest.
A positive control demonstrates replay, and a negative control changes
ownership to prove semantic sensitivity. Separate subprocesses use explicit
Python hash seeds with -s and a clean environment; -I is not claimed to honor
PYTHONHASHSEED. These relations apply only to unordered plan inventories.

PRs run the complete implemented surface. Receiving-main pushes, manual runs,
the weekly schedule and releases also run the two additional permutation
corpora. Selection and command durations are retained in each manifest.

The unchanged empty-Rust source guard is retained. Adding executable Rust,
integration targets or Cargo-discoverable ignored sources fails it until the
real native contracts and measured LLVM coverage replace the guard. No dummy
Rust function is added to manufacture a test or coverage percentage.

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

CI measures the two Python programs, including isolated test children, using
the canonical private-interpreter coverage setup. The existing coverage
normalizer binds source paths and bytes to the actual tested commit. A PR
merge commit is never relabeled as its head. A separate job with OIDC receives
only the validated measurement artifact and submits it to Codecov. Provider
processing must be observed independently; submission alone is not acceptance.
Uncovered critical branches receive review rather than an arbitrary universal
percentage target.

The post-measurement cleanliness check covers the complete tracked and
untracked source inventory, including tests, coverage configuration and
producer manifests. Ignored external-tool checkouts remain excluded.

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
| A16.02 | Independent plan/harness fixtures exist; directions, conflict/unknown states, mapping denominators and retained legacy parity await A02/A03/A07 |
| A16.03 | Full PR lane; deep receiving-main, manual, weekly and release lanes; actual runtime retained |
| A16.04 | Meaningful plan permutations/replay controls exist; native proptest requires real bounded domain structures |
| A16.05 | Real evidence/parsing/serialization targets needed before native mutation/fuzz qualification |
| A16.06 | Source-bound Python coverage is implemented; LLVM measurement awaits executable Rust; Codecov processing is a separate observation |
| A16.07 | Real failure/timeout/skip/empty-suite controls, external bounded retention and zero retries |
| A16.08 | Independent review and repairs bind to each exact candidate |
| A16.09 | Receive the implemented work package; keep the unfulfilled track and its prerequisites open |

Native property, mutation, fuzz and parity commands must be added with
nonempty named suites and independent oracles. Record killed, surviving,
uncovered, equivalent, error and timeout counts separately; retain minimized
counterexamples. Their absence is a required hold, not an optional deferral.

The [A16 plan](tracks/A16-deterministic-assurance/plan.md) owns acceptance
markers. The DAG owns milestone readiness. This document and passing
infrastructure checks grant no scientific, clinical, publication or operating
authority.
