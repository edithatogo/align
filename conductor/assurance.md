# Deterministic assurance

This harness qualifies Align's implemented control surface and deterministic Rust capability contracts. It covers the documentary core, structural input/retrieval/interchange, evaluation/model-output boundaries, composition, lineage and focused test effectiveness. The selected original baseline has been replayed and independently reviewed. The registered native consumer check has separate [cleared receiving acceptance](reviews/2026-12-20-native-consumer-status.json). Broader consumer adoption, scientific results and operating maturity have separate gates. Passing the implemented-scope harness does not close A16 prerequisites or confer scientific authority.

The [foundation candidate index](reviews/2026-12-20-a16-foundation.json) preserves
earlier hosted attempts and review history. The [foundation receiving evidence](reviews/2026-12-20-a16-reception.json)
records ordinary integration at `7c3cb90bec9845a913174ec3faac32f79c604d0b`,
all 18 deep checks, 101 tests without skips and verified artifact digests.
WP-A16-ASSURANCE and A16.01/A16.03/A16.07 are received for that implemented
surface; the remaining A16 tasks retain their own gates.

Core PR6 was received on main; its [exact candidate and receiving evidence](reviews/2026-12-20-core-reception.json) and [receiving observation](reviews/2026-12-20-core-receiving-observation.json) independently bind the actual native/domain suites, source, runs, artifacts and provider processing. The registered A07 native check has separate independently reviewed receiving acceptance; its exact restricted evidence stays private. Expanded capability source was merged through PR8. The same active WP-CORE-IMPLEMENTATION integrator retains its unfulfilled gates, and this combined metadata candidate requires fresh hosted and receiving evidence. Earlier core results are not reused as proof that the expanded features executed.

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
| Semantic reference Python | 3.15.1, separate isolated environment | RDFLib 7.6.0 / pySHACL 0.40.2 and their eight-package hash-locked closure |
| Rust | 1.100.1 | Native core and its contract suites |
| cargo-llvm-cov | 0.8.7 | Actual native source coverage |
| cargo-deny | 0.22.2, SHA-bound official release binary | Advisories, licences, bans and sources for both root and fuzz locks |
| Proptest | 1.12.0, development only | Four native properties, 128 actual accepted cases each |
| cargo-mutants / cargo-fuzz | 27.1.0 / 0.13.2, SHA-bound official binaries | Bounded product runs and real sensitivity/denominator controls |
| Fuzz Rust | nightly-2026-12-19, explicit GNU target | Sanitized bounded parser round trips; no stable fallback |
| coverage | 7.18.0, canonical hash lock | Actual Python source measurement |
| fastjsonschema | 2.22.3, canonical hash lock | Existing receipt validator |
| uv / Gitleaks | 0.14.0 / 8.30.1 | Canonical privacy provisioning |

The verification tooling adds no runtime dependency to the library. Its deliberately selected Rust dependencies are recorded in [dependency admission](../docs/dependency-admission.md). Reusable collector
improvements should eventually move to the existing standards owner; that
migration belongs with A18 and must preserve receiving consumer tests.

The assurance interpreter remains exactly Python 3.15.3. The canonical privacy guard and Conductor runtime are separately qualified on Python 3.15.1. The privacy wheel builder belongs to the mandatory source inventory. The controller remains disabled.

CI provisions both Python versions without changing the ambient environment, uses their absolute executable paths, and clears inherited shared-library overrides for Python invocations. The assurance, privacy and semantic reference environments have separate prefixes. CI checks their compiled standard-library imports, exact versions and private prefixes before running the assurance command.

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
installer uses Python 3.15.1 and uv 0.14.0 in CI.

~~~sh
bash "$STANDARDS_ROOT/privacy/install.sh" "$PRIVACY_PYTHON" "$ALIGN_PRIVACY_ROOT"
export ALIGN_PRIVACY_PYTHON="$ALIGN_PRIVACY_ROOT/venv/bin/python"
export ALIGN_GITLEAKS="$ALIGN_PRIVACY_ROOT/bin/gitleaks"
~~~

For the deep lane, create the separate Python 3.15.1 reference environment from
the same admitted base interpreter. Its RDFLib/pySHACL dependencies are test-only
and do not enter the Rust library, privacy environment or application runtime:

~~~sh
"$PRIVACY_PYTHON" -m venv --copies "$ALIGN_SEMANTIC_ROOT"
"$ALIGN_SEMANTIC_ROOT/bin/python" -m pip install --only-binary=:all: --require-hashes \
  -r tests/requirements-semantic-reference.lock
export ALIGN_SEMANTIC_PYTHON="$ALIGN_SEMANTIC_ROOT/bin/python"
~~~

All environment and output locations must be outside the Align checkout. The
evidence directory must be new; an existing directory or symlink is rejected.

~~~sh
make verify-deep \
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
| make verify-deep | Full implemented scope, independent semantic comparison, two additional plan/property seeds, mutation and fuzz product/control runs | Pass for that implemented scope |
| make verify-a16 | Deep checks plus Conductor prerequisites and task readiness | Partial/nonzero while A16 remains unfulfilled |

For the last four targets provide the same three root/output arguments as in
the example. Native-only development checks need an explicit external
CARGO_TARGET_DIR. Local Python 3.12 source checks are supplementary evidence;
they are not the qualified hosted Python execution.

## Check semantics

Every discovered test_*.py suite is included, and the mandatory tooling suites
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

The empty-source bootstrap guard is removed. Twenty-six named integration targets
must be present. Each feature set has its own actual collected inventory;
the disabled bridge is the only permitted empty target in the minimal set.
The native lane requires actual all-feature and minimal-feature execution,
warning-free format/lint/documentation, retained-reference replay, canonical
research-envelope consumption, both lockfile SBOMs and source-bound LLVM coverage.
Missing targets, zero required tests, skipped tests or an empty measured source
denominator cannot pass. Hosted PR, merge-group, main, manual, schedule and
release observations all run deep; local `make verify` remains a development lane.

The deep semantic comparison consumes the actual all-feature log and its complete
collected native inventory. It compares the 22 fixed profile cases with independent
RDFLib/pySHACL outcomes and both native RDF exports with the independently authored
complete graph. Its eight reader controls run in the exact reference environment;
missing runtime, dependencies, fixtures, native outcomes or source bindings fail.
The comparison reuses the existing native execution and collector, adding no
second build or runner. See [the bounded qualification](../docs/semantic-differential.md)
for the supported profile, independent oracles and limits.

Native properties emit their actual accepted/rejected case counts, seed and
names. Four properties each execute 128 accepted cases, with zero rejects;
deep runs add seeds 20261221 and 20261222. Mutation controls separately prove
killed, survived, unviable and timeout handling. Product mutation is restricted
to declared input/text/work guards. Fuzz execution uses the admitted nightly,
explicit GNU target and fixed bounds. The [effectiveness contract](../docs/native-effectiveness.md)
documents complete denominators, sanitizer failures and retained counterexamples.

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
| A16.02 | Independent documentary/reference, directions/conflict/missingness/denominator and domain fixtures; the selected original reference replay is verified and remains separately scoped |
| A16.03 | Complete deep lane on every hosted event, with actual runtime and failures retained |
| A16.04 | Native bounded graph/round-trip/coverage/replay Proptest plus independent invalid-relation controls and actual case counts |
| A16.05 | Product mutation and four outcome controls; bounded sanitized fuzz and intentional failure control; actual hosted qualification required |
| A16.06 | Source-bound Python and LLVM measurement are implemented; Codecov processing is a separate observation |
| A16.07 | Real failure/timeout/skip/empty-suite controls, external bounded retention and zero retries |
| A16.08 | Independent review and repairs bind to each exact candidate |
| A16.09 | The public core prerequisites have receiving evidence; receive the remaining implemented work package and keep unfulfilled A16 criteria and prerequisites open |

Native property, mutation, fuzz and historical-parity commands require
nonempty named suites and independent oracles. Record killed, surviving,
uncovered, equivalent, error and timeout counts separately; retain minimized
counterexamples. Their absence is a required hold, not an optional deferral.

The [A16 plan](archive/A16-deterministic-assurance/plan.md) owns acceptance
markers. The DAG owns milestone readiness. This document and passing
infrastructure checks grant no scientific, clinical, publication or operating
authority.

The six-column track summary, totals, prerequisites and requirement ownership are checked against the plans and DAG. Receiving-main pushes also run the two extra permutation corpora. Post-measurement source checks cover the complete tracked and untracked inventory, including tests, coverage configuration and producer manifests. Ignored external-tool checkouts remain outside that inventory.
