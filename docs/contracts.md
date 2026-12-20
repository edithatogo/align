# Documentary alignment contracts

The initial Rust core accepts versioned structured JSON and checks evidence against
separately supplied source text. It records scoped documentary reviews, then gives
graph and coverage consumers a checked selection. It does not decide institutional
equivalence, credentials, clinical action, publication or repository changes.

## Schema and bounds

`AlignmentDocument` version 1 contains frameworks, editions, sources, requirements,
evidence spans and proposed assertions. Every struct rejects unknown JSON fields;
the decoder rejects duplicate object fields and unsupported schema versions.
Identifiers begin with an ASCII letter or digit, contain only letters, digits,
period, underscore, colon or hyphen, and contain at most 128 bytes. Labels contain
1–4,096 bytes without control characters. Revisions contain 1–256 such bytes.
Error values contain static diagnostic codes and never echo input text or IDs.

The JSON entry point admits at most 2 MiB, with at most 10,000 combined records.
Source metadata admits 1 byte–16 MiB per source and at most 64 MiB in total. An assertion has 1–256 distinct source
requirements and 1–256 distinct target requirements; a requirement cannot occur on
both sides. At most 64 alternative evidence sets are admitted, each with 1–512
distinct span IDs. Duplicate alternatives are rejected even if ordered differently.
An empty alternative list represents an unsupported proposal and cannot be reviewed.

All references resolve within the document. A requirement belongs to one edition;
an edition belongs to one framework and source. An evidence span must name that
requirement's actual edition and source. Offsets are half-open UTF-8 byte offsets,
not code-point indices. Structural validation checks bounds and declared identities;
evidence assessment additionally checks actual UTF-8 boundaries, source bytes,
source revision and span bytes. Source and span SHA-256 values are integrity checks,
not evidence of semantic truth.

`confidence` is optional and, when present, must be finite and between zero and one.
No inferred confidence is manufactured for a missing score. A model revision or
score requires an independently populated calibration registry for the exact scoped
assertion digest before the proposal can become a review candidate. The application
must verify that provenance and calibration records themselves are appropriate;
the core cannot establish scientific calibration from a string or score.

## Direction, applicability and missingness

`source_ids` and `target_ids` retain N:M direction. `full`, `partial`, `related` and
`contradicts` are distinct documentary relations. A graph path never proves a new
correspondence, and a full edge never establishes unrestricted equivalence.

`applicability` is `applicable`, `not_applicable` or `unknown`. The separate
`availability` is `present`, `missing`, `unknown` or `negative`. Negative is an
explicit negative observation, not a substitute for missingness. Only present,
applicable actual premises can support the initial reviewed-selection path.
Coverage retains the other states in their appropriate explicit denominator bins.
Edition `effective_at` and `known_at` use Unix seconds; missing effective time is
`null`, with no guessed chronology.

`normalized_json()` sorts record inventories, premise sets and alternative evidence
sets while retaining text, relation, direction and every missingness distinction.
It normalizes negative zero confidence to zero. This is Align's versioned serialization
contract, not a claim to implement a general canonical JSON standard.

## Separate trust boundary

`SourceMaterial` contains borrowed text, source revision and host-verified rights.
It is neither serializable nor debug-printable. Source text is excluded from the
document, assessment and decision history. Public-safe labels are still the caller's
responsibility: do not put restricted text into labels or identifiers.

`EvidenceContext` is supplied by the host separately from parsed input. It holds
actual source material, calibration observations, known conflicts, additional review
holds and an explicit restricted-material policy. Empty defaults establish none of
these permissions. Declared source rights must match the observed rights. Unknown
rights veto acceptance; restricted material requires an explicitly authorized context.
The library performs no uploads or publication.

Each alternative must independently cover every actual source and target premise.
Incomplete alternatives are never combined into invented support. A valid complete
alternative may support a proposal while invalid alternatives remain visible in the
valid-alternative count. Opposed `contradicts` and `full`/`partial` assertions over
the same directed premise sets cause escalation; broader semantic conflicts still
require explicit host observations and human review.

After validation, the existing pinned `evidence-gate` implementation supplies the
disposition and ordered reasons. The checked-flags adapter preserves all 256 provider
combinations; those are also compared against the retained independent rcagent
oracle. The normal assessment path never sets `eligible_continue`: it cannot turn a
proposal into an external action. `candidate_for_review` is still unreviewed.

`TrustedReviewers` is a separate in-process registry. The host authenticates the
reviewer and authorizes exact edition scopes before registration. The registry is
not an identity provider. Imported JSON cannot populate it or supply trusted decisions.
Unknown reviewers, incomplete edition scopes, absent receipts, stale bindings,
uncertain evidence and unresolved holds reject a review transition.

## Decision history and replay

`DecisionHistory::propose` creates a `proposed` record. Assessment can move the
working history to `needs_review` or `abstain`. `review` returns a new history with a
`reviewed` documentary record only after current evidence, scope and receipt checks.
All transitions return a new value; earlier records remain unchanged and link through
their predecessor's digest. An identical review or replay is idempotent.

Bindings include the actual premises, source metadata and observed bytes, edition,
method, configuration, model and relevant assessment context. Changed bindings or
deleted assertions withdraw an existing review. A new reviewed decision requires
explicit re-review and a receipt; prior conclusions remain in the history. Permissible
ordering changes and unrelated records do not invalidate an unaffected assertion.
Authorized withdrawal and supersession are different states. Supersession requires
a distinct, currently reviewed successor covering the same directed premises.

`ReviewedSelection::from_histories` revalidates current evidence and reviewer scopes.
It excludes non-reviewed histories and rejects stale reviewed records or duplicate
histories for one assertion. `checked_ids_for` binds downstream use to the exact
normalized document. The selection represents the source observations at construction;
rebuild it whenever source context or reviewer permissions change. The host must
supply the current canonical history, not an earlier copied history superseded by a
withdrawal. This single-process library is not a concurrent durable decision service.

Decision records are serializable for audit, but intentionally have no `Deserialize`
implementation. Importing historical receipts as trusted authority, authenticated
persistent history loading, multi-process concurrency and long-term operational
retention remain separate qualification work. The initial core supports immutable
in-process replay and exported audit evidence only.

## Synthetic consumer and validation

Run `cargo run --locked --example documentary_map` for an offline synthetic example.
It prints the proposed state, evidence assessment, reviewed IDs and receipt-linked
history without printing original source text. Its reviewer and receipt are explicitly
synthetic and do not represent real institutional approval.

The `contracts`, `evidence_contracts`, `disposition_contracts` and
`evidence_retraction` integration targets exercise malformed inputs, wrong source
bytes and editions, incomplete N:M evidence, rights mismatches, calibration holds,
reviewer scope, exact provider parity, invalidation and deterministic replay. These
checks establish the tested engineering behavior; they do not establish scientific
equivalence, production operation, distribution readiness or complete track acceptance.

## Evidence work limits

Each assessment checks observed source length, revision and rights before hashing. Source/span observations are cached by source and byte range. The default budget caps cumulative hashing at 128 MiB, hash operations at `MAX_RECORDS + 2`, and evidence references at 32,768. `assess_with_limits` permits tighter bounds only; exhaustion returns `evidence_work_budget_exceeded`. `Assessment.work` records the actual charged work.
