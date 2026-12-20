# Exact-byte structural ingestion

`align::ingestion` accepts plain UTF-8 text and typed structural JSON from an
external extractor. Its output is a verifiable structural sidecar. It preserves
source identity, revision, rights, the exact source digest, extractor revision,
configuration digest, language, hierarchy, table coordinates, reading order,
page coordinates, OCR confidence and supplied semantic role spans.

The source text remains in the caller's `EvidenceContext`; the sidecar stores
coordinates and digests. Every coordinate refers to the registered text before
normalization. A PDF or DOCX extractor must register its derived UTF-8 text as a
separate source and retain the relationship to the original artifact outside
this sidecar. `DerivedText` makes that distinction visible. A text offset is not
a byte offset into a PDF container.

## Public boundary

`ExtractedDocument::plain_text` represents a whole registered source as one
paragraph. It makes no heading, table or role guesses.
`ExtractedDocument::from_json` accepts the strict, versioned structural schema;
`ExtractedDocument::validate` binds it to an `AlignmentDocument` and the current
trusted `EvidenceContext`. Parsing alone does not validate source access or
structure. A successful validation returns counts and charged work, not an
alignment assertion or review decision.

The core JSON contract, source metadata, rights model, digest implementation and
errors are reused from `contracts` and `evidence`. Serde owns JSON parsing. No
general-purpose document parser is reimplemented here. The external extraction
seam is intentional: the source discovery, scholarly extraction and verification
repositories in the existing [reuse ledger](reuse-ledger.md) must still qualify
any actual format adapter against these original-text coordinates.

## Structural rules

Unit IDs are unique. `reading_order` is an explicit permutation of all unit IDs;
storage order has no meaning. Parent chains must exist, remain acyclic and obey
the depth limit. A child's source range must fit within every immediate parent.
Page boxes use a one-based page number and finite normalized coordinates in
`[0, 1]`, with positive width and height contained within the page.

Table coordinates are zero-based. A row belongs to a table, and a cell belongs to
the row on which it starts. Row and column spans must fit the table. Occupancy
expansion is charged before allocating cell positions; overlapping cells are
rejected. This validates a supplied table representation, not the correctness of
an OCR system's interpretation of the page.

Actor, action, object, condition and exception annotations cite exact spans
within their unit. Negation is an explicit optional supplied annotation. None of
these labels is inferred or promoted to reviewed truth. Partial extraction
requires a document-level `PartialExtraction` diagnostic. OCR confidence below
one requires an `OcrUncertain` diagnostic on the unit. An uncertain role annotation
requires `RoleUncertain` on the same unit. Reading-order and derived-text
diagnostics are retained when supplied.

## Limits and failure behavior

| Admission limit | Default | Hard ceiling |
| --- | ---: | ---: |
| Structural JSON input | 2 MiB | 2 MiB |
| Source text | 2 MiB | Core source ceiling, 16 MiB |
| Units, role records or diagnostics | 4,096 each | 4,096 each |
| Parent depth | 32 | 64 |
| Work units | 100,000 | 1,000,000 |
| Bytes hashed, including overlapping ranges | 16 MiB | 128 MiB |
| Conditions or exceptions per role | 64 each | 64 each |

All ranges must be nonempty, in bounds and on UTF-8 boundaries. Source bytes,
revision, rights and digest must match both the core metadata and the trusted
context. Unknown rights and unapproved restricted rights fail visibly. Hash work
is charged before hashing; depth traversal and merged-cell expansion are charged
before continuing. Cancellation is observed between these bounded steps. These
are deterministic resource admission limits, not a wall-clock deadline.

The structural schema can represent incomplete or ambiguous extraction. Its
successful validation establishes internal consistency and byte provenance; it
does not establish extraction recall, semantic correctness, source ownership,
publication permission or independent researcher acceptance.

## Executable evidence

`tests/ingestion_contracts.rs` uses only synthetic public text. It covers exact
bytes, UTF-8 boundary rejection, changed-source rejection, hierarchy cycles,
table coordinates, storage permutation, uncertainty diagnostics, strict JSON,
cancellation and resource refusal. Run it without optional dependencies:

```sh
cargo test --locked --no-default-features --test ingestion_contracts
```

PDF/DOCX adapters, OCR engines and measured extraction quality require their own
qualified implementations and independently labelled corpora. This module does
not claim those track acceptance results.
