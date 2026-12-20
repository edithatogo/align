# Standards applicability and maturity

This is Align's adoption map for `edithatogo/repository-standards` at reviewed
revision `1fea75cea56f0a71a789c62422e32418aff5bcdb` (18 December 2026).
The canonical repository remains the owner of shared policy and automation.
The owning track and its evidence determine acceptance; this map is not a
second completion ledger. Use [acceptance recipes](acceptance-recipes.md) for
execution and the [track index](tracks.md) for dependency and task state.

The A16 implementation separately reviews and qualifies the consumed producer
sources selected in [standards-lock.json](standards-lock.json); its scope and
runtime separation are in [the assurance guide](assurance.md). This dated
applicability baseline remains explicit. A00/A18 still own current estate
enrollment, broader applicability reconciliation and operational commissioning.

## Evidence and applicability

**Required** means applicable to the stated stage. **Conditional** means adopt
when the named capability exists. **Not applicable** records an absent surface,
not a passed test. Reassess conditional controls when scope or dependencies change.
Keep planned, configured, executed, independently verified and operational
states separate. Missing permissions, unavailable providers and stale evidence
remain unknown. A central implementation or passing fixture does not qualify
Align's runtime, hosted settings, release or scientific claims.

At inspected Align commit `695b331fbdf484585d7652dd9b0390cca66de7a1`, the
repository contained a Rust starter, basic CI/privacy/Scorecard callers,
Renovate configuration and a disabled Conductor cycle. These establish source
configuration only. There was no mapping implementation, accepted production
release or operational maturity receipt. The reviewed cumulative profile listed
one other consumer and did not enroll Align. [The existing enrollment issue][enrollment]
owns that cross-repository adoption boundary; an issue alone is not enrollment.

## Control map

| Control | Applicability and owner | Canonical implementation | Acceptance evidence |
| --- | --- | --- | --- |
| Identity, lifecycle and support | Required now; A00, A15 | [Registry contract][registry], [continuous conformance][conformance] | Observed numeric identity/default branch, Rust archetype, solo maintainer, actual release/support/canonical status and owned expiring exceptions. Do not mark mature from planning completion. |
| Deterministic harness | Required for implementation acceptance; A16 | [Archetype profile][archetypes], [verification receipt][receipt] | One command covers format, lint, unit/integration checks, generated drift, security and seed capture. Receipt binds actual commands, exits, toolchain, source and artifact hashes; skipped checks stay visible. |
| Conductor and work ownership | Required; A00, A18 | [Work packages][packages], [cycle][cycle], [agentic solo][solo] | Schema-valid selected unit and context, bounded owned paths, one writer, independent review for material changes, bounded repair, exact-head checks and receiving-main verification. |
| Managed files and cumulative adoption | Required adoption; A18 | [Cumulative maintenance][cumulative], [consumer profile][cumulative-profile], [generator][generator] | Central consumer binding, reviewed immutable pin, generated callers and exact drift check; preserve local extensions. Actual receiving jobs qualify the consumer, not template generation. |
| Repository and standards drift | Required ongoing; A18, A22 | [Conformance][conformance], [managed-file ownership][managed-files] | Fresh observed source/settings, explicit missing or changed controls, semantically reviewed upgrades and exact receiving evidence; no blind overwrite. |
| Dependency selection and updates | Required; A01, A16, A17 | [Rust selection][rust-selection], [agentic solo][solo] | Reuse existing code/stdlib first; current upstream version, license, features, MSRV and transitive inventory. Renovate owns updates; lock, native compatibility and rollback qualify each adoption. |
| Rust supply-chain gate | Required; A17 | [Rust supply chain][rust-supply] | `cargo-deny` checks advisories, licenses, bans and sources. Preserve transitive scanning. Add neither redundant cargo-audit installation nor cargo-vet without a distinct requirement and maintainable audit evidence. |
| Secret and privacy scanning | Required from inception; A17 | [Privacy standard][privacy], [local hooks][hooks] | Pinned scanner and actual supported-scope execution, value-free findings, private handling and separately observed hook installation. Unsupported content is not clean. |
| Native security alert response | Required observation and response; A17, A22 | [Native alerts][alerts] | Complete bounded observations; denied/partial API reads unknown; native finding closure and, for genuine secrets, owning-service rotation/revocation evidence. |
| Workflow and source security | Required by language/risk; A17 | [Cumulative maintenance][cumulative], [OpenGrep][opengrep], [archetypes][archetypes] | Resolvable immutable action pins, minimal permissions, event boundaries, timeouts and actual static-analysis results. CodeQL evidence requires supported current analysis, not a workflow name or SARIF uploader. |
| Stable required checks and protections | Required after checks stabilize; A00, A18 | [Conformance][conformance], [solo][solo] | Observed ruleset/check identities, conversation resolution, force-push/deletion protection and owner recovery; zero mandatory human approvals and no CODEOWNERS dependency. |
| Coverage integrity | Required when executable code exists; A16 | [Cumulative maintenance][cumulative], [archetypes][archetypes] | Locked LLVM report, exact source scope and digest, separate Codecov submission and provider processing receipt; component/patch context. An empty crate supplies no executable coverage denominator. |
| Property, mutation and metamorphic checks | Required where material; A16 | [Language-aware assurance][assurance] | Domain-valid invariants, meaningful high-value mutations, seeds and retained counterexamples. Record operator sets and denominators; errors/timeouts/skips are not killed mutants. |
| Performance and memory budgets | Required for declared targets/claims; A20 | [Assurance][assurance], [scientific/native][native] | Frozen correctness oracle, fixture and environment, repeated comparable uninstrumented runs, elapsed time/peak memory and prespecified practical bounds. Missing or noisy measurement is inconclusive. |
| Platform and native compatibility | Required for advertised support; A19, A20 | [Scientific/native][native], [Rust selection][rust-selection] | Minimal/default/declared feature builds and independent installed consumers on supported platforms/toolchains. Verify ABI, buffer lifetime, errors and unsupported paths where bindings exist. |
| Original analysis and method validity | Required for reuse/migration; A01, A07, A09 | [Scientific/native][native], [modular reasoning][reasoning] | Preserve historical oracles and rights; differential evidence distinguishes engineering parity from a changed method. Runtime success alone does not validate scientific conclusions. |
| Experiment evidence | Required for substantive method trials; A09–A12, A14 | [Research evidence][research] | Immutable definition, distinct attempts, actual input/pipeline/output identities, seeds, failures, exclusions and resources; editable diagrams where useful. Reuse existing manifests and envelope. |
| Durable research datasets | Required preservation plan for eligible experiments; A09, A14 | [Research evidence][research] | Rights-cleared source/derived/result artifacts, immutable Hugging Face references and independently verified transfer receipt. Restricted material is withheld with private provenance; no automatic publication authority. |
| Models and reasoning backends | Conditional; A03, A10, A11 | [Modular reasoning][reasoning] | Reuse qualified providers/evidence-gate where semantics match. Separate proposals, support, uncertainty and authority; qualify exact model/runtime/license/device, refusal cases and incremental benefit. |
| Issue maintenance and closure | Required maintenance plan; runtime conditional; A18, A22 | [Issue lifecycle][issues] | Consumer-specific receiving contract, enrolled bounded issue, durable attempts, independent whole-issue acceptance and native closure readback. A PR description or closing keyword is insufficient. |
| PR intake, branch updates and conflicts | Required maintenance plan; A18, A22 | [Maintenance streams][streams], [conflict workflow][conflicts] | Existing integrator and candidate retained; exact-head preconditions, read-only preview, independent validation and ordinary protection. No second integration writer. |
| Branch hygiene | Required audit; pruning conditional; A22 | [Maintenance streams][streams] | Protected/default/open-PR/stack-retention checks and live revalidation; dry-run evidence before an authorized prune. No implicit source-repository retirement. |
| Natural schedules and recovery | Required before operational maturity; A22 | [Archetypes][archetypes], [estate evidence][estate-evidence], [cumulative maintenance][cumulative] | Observe natural recurrence, schedule freshness, queue/update/repair latency, failure/skip scope, artifact retention and recovery drill. Manual success is not natural recurrence. |
| Package and release assurance | Required before distribution; A19 | [Release supply chain][release], [assurance scorecards][scorecards] | Exact source/toolchain/lock/package identity, source allowlist, install smoke, resolved SBOMs, fresh dependency audit, reproducibility comparison, checksums and independently verified hosted provenance. Build and publication remain separate. |
| Documentation, citation and metadata | Required; A21 | [Product metadata][metadata], [document alignment][doc-alignment] | Accurate status/setup/use/security/rights, actual topics/description, Cargo version authority and warranted citation. Preserve historical claims; no fictional release, DOI or active-service badge. |
| Community and accessibility | Required; surface checks conditional; A21 | [Community/bootstrap][community] | Resolve account defaults and local override precedence, actual local license decision, editor/agent/runtime context. Test readable help/errors/docs without color and actual exported interfaces. |
| Logging and observability | Conditional to delivered surface; A20, A22 | [Product metadata][metadata], [scientific/native][native] | Libraries leave global subscriber configuration to applications. CLI/adapter events use safe structured fields and retention; no raw source-record logging or metrics without a consumer. |
| FAIR and best-practice badges | Optional at appropriate public/research maturity; A21, A15 | [FAIR profile][fair], [scorecards][scorecards] | Actual scoped assessment and rights/reproducibility evidence. Advisory scores are not certification or release gates; no invented registry/license/publication claims. |
| Support, deprecation and retirement | Required maturity plan; A19, A22, A15 | [Registry][registry], [conformance][conformance] | Supported versions/MSRV, compatibility/deprecation and security-response policies, dependency renewal, consumer upgrade/rollback evidence and verified migration before bridge retirement. |

## Cumulative adoption and cross-estate improvements

A18 extends the existing enrollment issue to cover the cumulative consumer
profile, actual workflow IDs and blobs, Rust toolchain, reviewed Conductor
gitlink/alias, collector, advisory configuration and generated callers together.
Use `scripts/maintenance_profile.py --repo edithatogo/align --pin <reviewed-sha>
--output <new-directory>`, then its `--check <consumer-checkout>` mode from the
matching received standards checkout. The generator rejects unenrolled consumers;
hand-copied templates are not a substitute. Exact commands and prerequisites
belong in the acceptance recipes and owning work package.

The cumulative callers already compose drift, synthetic mutation checks, privacy,
Cargo.lock inventory, LLVM coverage and isolated Codecov submission, PR/branch
intake, conflict reconciliation, Conductor plan, community/universal health,
ALint, OpenGrep, cargo-deny, Grype, Zizmor, Scorecard and aggregate evidence.
Review event-specific applicability and replace overlapping local callers when
the coordinated adoption is received; do not run duplicate gates by default.

Shared improvements found in Align go to the existing standards owner/track,
with positive and refusal tests, immutable reception and a consumer pin update.
The canonical [reference-source registry][maintenance-sources] and existing
estate workflow discover reusable improvements in public references and rotating
registry cohorts. Their observations are review leads; no fetched code is
automatically imported or executed. Align-specific mapping semantics stay here.

Issue events may add existing taxonomy labels. Startup recovery requires both
central `startup_retry_qualified` evidence and the existing
`MAINTENANCE_CI_RETRY_ENABLED` switch. Keep them off until a qualifying fresh-main,
first-attempt, zero-job startup failure and retry readback are observed. An
ordinary failed test never triggers this retry route.

Conductor execution needs the commissioned isolated host, durable private state,
selected unit and existing receiving writer. Models cannot approve merges,
change their own acceptance gates or acquire account-wide credentials. Preserve
existing authority without inventing another approval loop. Read-only observation,
deterministic development and manual receipt gathering can progress while a
separate runtime remains unavailable.

## Conditional and excluded surfaces

- No web/mobile application is currently part of the library contract. Browser,
  device and WCAG conformance suites apply only if those surfaces are delivered;
  documentation/CLI accessibility remains applicable.
- No mandatory Python/GPU/model service, Colab/HPC bootstrap, database, container,
  cryptographic primitive or generic rules engine is introduced by adopting
  standards. Qualify each optional adapter when a consumer needs it.
- No paid service, new credential, release publication, repository visibility
  change, donor retirement or autonomous writer is implied by this plan.
- License choice remains explicit. The canonical unpublished-package exception
  may be used only for verified `publish = false` authored packages; third-party
  license scanning remains active. It does not supply a release license or satisfy
  the community gate's local license requirement.
- FAIR/badge enrollment and experimental models remain conditional; negative,
  deferred or inconclusive studies do not block deterministic core maturity.

## Maturity acceptance

A15 reconciles the applicable A16–A22 receipts alongside core and consumer
acceptance. A22 predeclares the operational observation interval, budgets,
support owner and renewal triggers, then records actual recurrence, upgrades,
failure handling and recovery. A useful metric is accepted capability with its
maintenance cost and observed reliability, not number of workflows or badges.
Keep unresolved Must requirements open; explicitly disposition conditional work
with rationale and revisit conditions. Requalify changed source, providers and
toolchains without rewriting historical evidence.

[enrollment]: https://github.com/edithatogo/repository-standards/issues/565
[registry]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/schemas/repository-entry.schema.json
[conformance]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/continuous-conformance-standard.md
[archetypes]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/profiles/archetype-profiles.json
[receipt]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/schemas/verification-receipt.schema.json
[packages]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/work-package-standard.md
[cycle]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/conductor-cycle.md
[solo]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/profiles/agentic-solo.json
[cumulative]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/cumulative-maintenance.md
[cumulative-profile]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/profiles/cumulative-maintenance.json
[generator]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/scripts/maintenance_profile.py
[managed-files]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/managed-files/manifest.json
[rust-selection]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/rust-dependency-selection-standard.md
[rust-supply]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/rust-supply-chain-policy.md
[privacy]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/privacy-secrets-standard.md
[hooks]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/privacy/local-hooks.md
[alerts]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/native-security-alerts.md
[opengrep]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/opengrep-sast-standard.md
[assurance]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/language-maintenance-assurance.md
[native]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/scientific-native.md
[reasoning]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/neurosymbolic-standard.md
[research]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/research-experiment-evidence-standard.md
[issues]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/issue-lifecycle.md
[streams]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/estate-maintenance-streams.md
[conflicts]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/merge-conflict-workflow.md
[estate-evidence]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/estate-evidence-standard.md
[release]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/release-supply-chain-standard.md
[scorecards]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/assurance-scorecards.md
[metadata]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/repository-product-metadata-standard.md
[doc-alignment]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/document-alignment-maintenance.md
[community]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/community-bootstrap-standard.md
[fair]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/docs/fair-research-software-standard.md
[maintenance-sources]: https://github.com/edithatogo/repository-standards/blob/1fea75cea56f0a71a789c62422e32418aff5bcdb/profiles/maintenance-sources.json
