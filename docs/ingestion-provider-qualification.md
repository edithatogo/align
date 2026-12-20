# Existing ingestion and discovery callables

This A05 receiving experiment inspects the actual neutral interfaces in
CiteWeft, Sourceright and Searchright. Its executable scope is a small,
self-authored scholarly-reference fixture passed through the existing CiteWeft
implementation and Align's existing ingestion validator. It does not admit a
general document parser, a search provider or a new supported library feature.

## Observed upstream source

The public default-branch revisions below were read on 20 December 2026. Source
links use those immutable revisions; README maturity language is not substituted
for execution evidence.

| Repository | Observed revision | Declared package/runtime |
| --- | --- | --- |
| [CiteWeft](https://github.com/edithatogo/citeweft/tree/dfd4ab466ae21f8d6a5091487823737fe1f1aac5) | `dfd4ab466ae21f8d6a5091487823737fe1f1aac5` | `citeweft` 0.1.0, Rust 1.88; technical preview |
| [Sourceright](https://github.com/edithatogo/sourceright/tree/99fcb7d11e3191fbc921dfa125126ccf8731ce07) | `99fcb7d11e3191fbc921dfa125126ccf8731ce07` | `sourceright` 0.1.20, Rust 1.94; technical preview |
| [Searchright](https://github.com/edithatogo/searchright/tree/b3a0435d45fcb8d0268bf3a2c4b71e0c5fd7e593) | `b3a0435d45fcb8d0268bf3a2c4b71e0c5fd7e593` | Workspace 0.1.0-alpha.1, Rust 1.97.1; neutral contracts/core declare Rust 1.88 |

### CiteWeft

The concrete callable selected for this experiment is
[`DeterministicReferenceModel::extract(&[u8])`](https://github.com/edithatogo/citeweft/blob/dfd4ab466ae21f8d6a5091487823737fe1f1aac5/src/reference_model.rs).
It returns `ReferenceModelReport`, containing reference entries, field evidence,
numeric citation callouts, extraction status, confidence, diagnostics and engine
provenance. `SourceSpan` contains `start`, `end` and the original `text`; the Rust
implementation uses UTF-8 byte coordinates. The receiving tests check that each
returned range actually selects that surface from the supplied source.

The implementation recognizes the English reference headings `References`,
`Bibliography` and `Works Cited`. It accepts UTF-8 and recognizes bounded numeric
callout groups. The inspected implementation limits input to 25 MiB and expansion
to 256 members per numeric group. These facts do not establish language coverage,
field accuracy, general citation support or extraction recall. The receiving
fixture is only 111 bytes; its Unicode/CRLF perturbation is a byte-coordinate
control, not a multilingual evaluation.

The distinct
[`FixtureTextLayoutExtractor::extract`](https://github.com/edithatogo/citeweft/blob/dfd4ab466ae21f8d6a5091487823737fe1f1aac5/src/layout.rs)
implements `LayoutExtractor`. It creates synthetic line/token geometry for
self-authored text fixtures, accepts explicit byte/page/token limits, and rejects
PDF input. This experiment exercises its unsupported-input and input-limit
results. Its synthetic boxes are never represented as observed page geometry.

The separate
[`ScholarlyDocumentExtractor`](https://github.com/edithatogo/citeweft/blob/dfd4ab466ae21f8d6a5091487823737fe1f1aac5/src/citeweft.rs)
trait returns `ScholarlyDocument`. Its `TextSpan` has a surface and optional source
ID, without numeric byte coordinates. That surface alone is insufficient for
Align's exact-byte `TextRange` contract. The experiment calls the concrete
reference model directly; it does not invent a trait implementation.

CiteWeft has three direct dependencies: serde, sha2 and thiserror. Its Cargo
manifest declares MIT OR Apache-2.0, and its observed
[LICENSE](https://github.com/edithatogo/citeweft/blob/dfd4ab466ae21f8d6a5091487823737fe1f1aac5/LICENSE)
contains the MIT grant. This experiment selects MIT. It adds no dependency to
Align's root manifest, lockfile or feature matrix.

### Sourceright

Actual public functions include
[`read_manuscript_text`, `extract_intake`, `extract_references_from_text` and `extract_in_text_citations`](https://github.com/edithatogo/sourceright/blob/99fcb7d11e3191fbc921dfa125126ccf8731ce07/src/intake.rs).
The manuscript reader has a native DOCX ZIP/XML path and otherwise reads UTF-8
text. Intake distinguishes pasted text, plain text, Markdown, supplied DOCX text,
supplied PDF text and scanned PDFs. Supplied derived text gets diagnostic
provenance; unavailable PDF text and scanned input get explicit extraction/OCR
diagnostics.

Its intake candidates carry textual location descriptors such as `line:N`, not
the numeric original-source byte ranges required by Align. DOCX conversion
produces derived text and does not preserve a table/hierarchy/page mapping for
Align. Any future use must register that text separately, retain the original
artifact relationship, and qualify a faithful span map. No line descriptor is
silently converted to an original DOCX byte offset here.

[`adapt_scholarly_document`](https://github.com/edithatogo/sourceright/blob/99fcb7d11e3191fbc921dfa125126ccf8731ce07/src/citeweft_adapter.rs)
already maps neutral extraction into Sourceright candidates and queued review
evidence. Its existing
[`VerificationSidecar::validate`](https://github.com/edithatogo/sourceright/blob/99fcb7d11e3191fbc921dfa125126ccf8731ce07/src/sidecar.rs)
checks bibliographic sidecar invariants. Those review labels do not construct an
Align trusted reviewer, source-rights approval or correspondence decision.

Sourceright already re-exports CiteWeft modules, pinned in its manifest to
`e9e85feee92ea12319e0c17d99b70129fa18dcbe`. Its broader crate also includes HTTP,
TLS, DOCX ZIP/XML and provider dependencies. This experiment does not build that
broader runtime or claim its compatibility at the newly observed CiteWeft head.

### Searchright

The neutral
[`evidence-search-contracts`](https://github.com/edithatogo/searchright/blob/b3a0435d45fcb8d0268bf3a2c4b71e0c5fd7e593/crates/evidence-search-contracts/src/lib.rs)
exports `SearchRequest`, `ProviderPage`, `SourceReceipt`, `SearchRun`,
`BibliographicRecord` and semantic `Validate` contracts. The actual
[`SearchProvider` and `ProviderRegistry::execute`](https://github.com/edithatogo/searchright/blob/b3a0435d45fcb8d0268bf3a2c4b71e0c5fd7e593/crates/evidence-search-core/src/provider.rs)
boundary accepts bounded search requests and returns records plus a receipt.
`ExecutionResult.complete` concerns one query's pagination/budgets, not document
coverage or scientific recall. The receipt's result digest binds a returned
record sequence; it does not establish an Align source edition or the rights to
the original document. No live provider or replay cache is invoked here.

The retained optional leaf
[`searchright-citeweft::from_reference_model_report`](https://github.com/edithatogo/searchright/blob/b3a0435d45fcb8d0268bf3a2c4b71e0c5fd7e593/crates/searchright-citeweft/src/lib.rs)
preserves reference/callout byte ranges, raw surfaces, confidence and diagnostics
in Searchright `DocumentEvidence`, with `canonical_write_permitted: false`.
`from_scholarly_document` retains absent numeric offsets as absent. These existing
adapters should be reused if a future consumer needs Searchright evidence; they
are not reimplemented here. Searchright currently pins CiteWeft to
`8c8932976250f9ca91c2bbda28ed68eeb191fa42`, distinct from both other observed pins.
An inspected conversion function is not a measured cross-repository cutover.

## Fixture and projection boundary

The retained
[`basic.txt`](../tests/fixtures/ingestion/citeweft/basic.txt)
is copied byte-for-byte from Sourceright's existing reference-model fixture.
Its upstream manifest explicitly declares self-authored fixture data. The
[provenance record](../tests/fixtures/ingestion/citeweft/provenance.json) records
both repository revisions and the exact fixture, manifest, source and licence
Git blobs. The original [MIT notice](../tests/fixtures/ingestion/citeweft/LICENSE-MIT.txt)
is retained. These observations do not approve unrelated source material.

The fixture projection keeps reference entries as paragraph units. Their
coordinates and hashes refer to the registered, unchanged UTF-8 fixture. It
marks extraction `Partial` and supplies `PartialExtraction`; body text,
citations as typed links, scholarly fields, confidence and diagnostic text are
not silently described as complete structural extraction. The complete supplier
report remains a separate artifact. No heading/table/actor/action/condition
inference, physical page coordinates, OCR confidence or alignment assertions are
created.

The five native cases cover actual supplier calls and receiving validation:

1. Exact reference/field/callout surfaces, known independent fixture offsets,
   partial sidecar validation and JSON round-trip.
2. UTF-8/CRLF byte offsets and refusal after source normalization.
3. A passing control followed by missing loss diagnostics, altered span bounds,
   and unknown source-rights refusals.
4. Invalid UTF-8, unsupported PDF for the fixture layout adapter, a small explicit
   byte limit, and visible missing-reference-section diagnostics.
5. Unknown callout abstention, malformed-group diagnostics and retained supplier
   status/confidence. Those statuses grant no Align authority.

## Reproduce the bounded receiving experiment

Use an isolated Align checkout, Rust 1.100.1, an existing Python interpreter with
the standard library, and the already pinned Digital Equity collector. The
[driver](../tests/provider_qualification/qualify.py) imports Align's existing
`verify.load_collector`, `limited_environment` and the collector's `run_checks`.
It does not implement another command runner. Its only native test source is
[`citeweft.rs`](../tests/provider_qualification/citeweft.rs).

Prepare a fresh external directory; the command performs no provisioning:

```sh
python -I -B tests/provider_qualification/qualify.py prepare \
  --donor-root /absolute/pinned-digitalequity \
  --output /absolute/fresh-citeweft-evidence
```

Provision the fixed Git dependency separately, retaining the command and log.
The generated manifest disables Align's optional backends. The root lock is
copied as a starting point; Cargo alone updates the external lock for the new
harness and CiteWeft package. No Align manifest or lockfile is changed.

```sh
cargo fetch --manifest-path /absolute/fresh-citeweft-evidence/Cargo.toml \
  > /absolute/fresh-citeweft-evidence/provisioning.log 2>&1
```

Then execute with a dedicated or released external minimal target cache:

```sh
python -I -B tests/provider_qualification/qualify.py execute \
  --donor-root /absolute/pinned-digitalequity \
  --output /absolute/fresh-citeweft-evidence \
  --target-dir /absolute/external-minimal-target
```

Execution uses `--locked --offline`, one build job, no debug symbols or
incremental compilation, a 300-second command limit, and the collector's bounded
logs. Rustup automatic installation is disabled. Source identity and the external
manifest and lock hashes must remain unchanged across execution; a mismatch or
unreadable final binding is retained in a failed receipt. The selected in-process
callables have no HTTP/provider/model runtime.
The driver requires all five named cases, zero failed/ignored/filtered cases,
an observed Rust 1.100.1 compiler, and all five report artifacts. Failed or
unavailable execution remains failed; reruns require fresh evidence directories.

Retain the generated `Cargo.toml`, resolved `Cargo.lock`, preparation identity,
provisioning log and entire `execution/` directory. `qualification.json` records
the actual commands, toolchain logs, source identity, collector identity and
artifact digests. Preparation alone is not execution evidence. This narrow
receipt is not the full Align assurance receipt or provider-feature admission.

## Admission decision

The inspected CiteWeft reference model is a suitable candidate for this bounded
byte-span receiving experiment. Only an actual passing receipt establishes that
fixture compatibility for its recorded source. General PDF/DOCX extraction,
table hierarchy, OCR, language coverage, independent labels, retained retrieval
baselines, recall, review effort and real-source rights remain separate work.

The owning Align integrator retains admission and receiving responsibility.
Revisit a broader adapter when an actual competency-document format or consumer
needs one of these upstream surfaces and supplies a rights-reviewed source plus
a measurable span/structure contract. Preserve the existing supplier adapters
and qualify the exact consumer/supplier revisions before adding a supported
feature or changing a scientific method.
