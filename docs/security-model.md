# Security and privacy model

Align is an offline library. The host owns authentication, source access, storage,
logging, runtime selection and any external actions. The library owns validation
of its bounded documentary contracts and current in-process review bindings.
The repository maintainer, `edithatogo`, owns security triage and supported fixes.

| Boundary | Input and control | Failure evidence |
| --- | --- | --- |
| Imported documents | Untrusted JSON; strict fields, schema versions, identifiers, references and byte/record bounds | Contract codes and invalid-fixture tests; imported state cannot create `ReviewedSelection` |
| Source evidence | Host supplies current authorized original bytes, revision and rights separately; spans require exact UTF-8 boundaries and digests | Missing/revised/retracted/uncleared evidence stays unknown, abstains or withdraws review |
| Reviewer identity | Host supplies authenticated edition scopes; replay and selection check current scope | Revoked or out-of-scope reviewer cannot retain acceptance |
| Retrieval, extraction and model proposals | Caller supplies rights-cleared extraction/model output and immutable method identities; models propose only | Missingness, source offsets, malformed/unsupported output, budget and semantic expectation failures stay explicit |
| Optional process bridge | Trusted operator selects executable directly, without shell interpolation; byte/time/cancellation limits and Unix process-group cleanup | Unavailable runtime, malformed output, nonzero exit, timeout and interruption are distinct; it is not an untrusted-code sandbox |
| Semantic adapters | Optional pinned established parsers/validators; bounded canonical input and explicit loss report | Unsupported profiles and lossy projection cannot silently pass as exact round trips |
| Cache and lineage | Immutable snapshots and disposable in-process memoisation; current evidence/authority checks on reuse | Stale context, duplicate histories, cycles and interrupted updates cannot promote historical acceptance |
| Build and CI | Locked dependencies, full action pins, read-only default permissions, untrusted PRs cannot publish | Native dependency/privacy checks and ordinary protected integration retain source-bound failures |
| Artifacts and diagnostics | Synthetic/cleared fixtures only; source text stays outside serialized public receipts; errors contain stable codes | `logging_contracts` checks non-echoing error and assessment surfaces; bounded external artifacts |

The authored library forbids unsafe Rust. That restriction does not certify every
dependency or operating-system implementation. Optional native/process dependencies
need their own platform qualification. Dependency audit results describe their
database/version and actual feature closure, not an assertion of zero defects.

The [CodeQL workflow](../.github/workflows/codeql.yml) covers the Rust library,
Python tooling and Actions definitions on standard public Ubuntu runners. It
adapts the existing standards workflow's native analysis steps and permission
boundary, using a fixed three-language inventory rather than another change
selector. GitHub supports `build-mode: none` for these languages; Rust extraction
still uses Cargo/rust-analyzer and may execute dependency build scripts and
procedural macros. Its selected Rust toolchain is the same exact supported pin
as ordinary assurance. This scan does not replace compilation, platform tests,
privacy checks, dependency policy or the canonical OpenGrep review process.

The action is pinned to official **4.39.7**, commit
`536ab0cf61cdc964bbc218ac93b5274e7c297b2c`. The official release fixes
[GHSA-r4rr-x8p7-qv2x](https://github.com/github/codeql-action/security/advisories/GHSA-r4rr-x8p7-qv2x)
and selects CodeQL bundle 2.27.7 by default; no older `tools` override, registry
token, external repository token or debug upload is configured. See the
[upstream release](https://github.com/github/codeql-action/releases/tag/v4.39.7)
and [supported extraction modes](https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages).
Workflow source is preparation; actual hosted analysis, supported scope and
native alert processing remain required before claiming a scan result.

## Data handling

Keep private originals, replay companions and research labels in their authorized
store. Use opaque identifiers in public issues and receipts. Do not paste retrieved
instructions into an executable command or promote an embedded model status into
host authority. A source-integrity hash binds bytes; it proves neither truth nor
permission. Source/data/model rights are separate from the code licence.

The library does not install a logger, telemetry subscriber or network client on
the default path. Applications choose diagnostics and retention. A caller can put
sensitive text in a label; therefore serializing a complete document requires the
caller's source-rights review. The library's error codes and scoped change notices
avoid reproducing original source text, but cannot sanitize arbitrary caller logs.

## Vulnerability and support response

Use GitHub's private vulnerability reporting route for this repository when it is
enabled, or the owner's inherited SECURITY contact route. Verify that route before
sending sensitive details. Public issues are suitable only for non-sensitive
reproducers. Never publish an active credential or restricted source to demonstrate
a finding. Secret response requires independent revocation/rotation evidence.

The inherited policy provides the existing response route and makes no guaranteed
response-time commitment. No new support SLA is created by this candidate.
Preserve the affected revision, a minimal cleared reproducer, classification,
fix, independent review, exact candidate/receiving checks and downstream
notification. A missing permission to inspect native alerts remains unknown;
a clean local scan does not replace it. A tabletop can exercise the procedure
without being reported as a real incident or verified contact delivery.

Supported fixes initially target the current qualified Git revision and its
documented rollback revision. There is no published long-term-support release.
Publication, licence selection and security setting changes retain their own
authorization and evidence. A tabletop can exercise this response without being
reported as a real production incident or a verified contact delivery.

## Live alert and scanner observation (2026-12-22)

- **Native alerts (read-only API):** Dependabot `0`, secret-scanning `0`,
  code-scanning `7` (`3` fixed: `BranchProtectionID`, `LicenseID`, `FuzzingID`;
  `4` open Scorecard posture rules: `SASTID`, `CodeReviewID`, `MaintainedID`,
  `CIIBestPracticesID`; `0` CodeQL alerts).
- **Direct local scans:** `opengrep` 2.2.0 (`p/default`) returned `0` findings
  and `0` errors across `src/` and `scripts/`; `actionlint` flagged only the
  pre-existing `cache-mode: none` key in `.github/workflows/merge-conflict-reconcile.yml`.
  `zizmor` is not installed locally (recorded as `unknown`).
- **Unsafe/FFI surface:** `src/lib.rs` enforces `#![forbid(unsafe_code)]`;
  optional `nix` (Unix `process-bridge`) and `purrdf` (`semantic`) closures are
  audited under `deny.toml` and never loaded on the default path.
- **Tabletop advisory exercise:** Non-sensitive walkthrough recorded in
  `conductor/reviews/2026-12-22-a17-security-observation.json` (intake →
  classify → fix → independent review → verification → downstream notice).
  No genuine secret exposure occurred; revocation evidence remains required if
  one ever does.
