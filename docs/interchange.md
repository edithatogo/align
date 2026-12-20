# Recoverable JSON and semantic interchange

`align::interchange` packages a complete canonical Align JSON document with
optional SSSOM and RDF projections. Canonical JSON carries every core field. A
loss report states what the projections cannot express. Import recovers the
document and exposes exported review labels only as untrusted provenance;
it never constructs `ReviewedSelection` or grants documentary, clinical,
institutional or operational authority.

## Public operations

| Operation | Default build | With `semantic` |
| --- | --- | --- |
| `export_bundle(..., false, ...)` and `InterchangeBundle::to_json` | Canonical JSON plus loss report | Same |
| `export_bundle(..., true, ...)` | Explicit backend-unavailable error | Native SSSOM/RDF projection and SHACL check |
| `recover_bundle` | Canonical recovery, hashes checked; existing projection marked `BackendUnavailable` | Also re-derive projections and require exact correspondence |
| `inspect_sssom` | Explicit backend-unavailable error | Native parse, validation, normalization and predicate inspection |
| `validate_documentary_rdf` | Explicit backend-unavailable error | Native SHACL report for fixed Align documentary shapes |

`NotIncluded`, `BackendUnavailable`, `UnsupportedBackend` and `VerifiedCorrespondence` refer to the
projection check. Even a matching re-derived projection authenticates neither
its author nor the exported review claim. Removing an optional backend or
encountering a different recorded backend revision does not make the canonical
JSON unreadable. An unsupported revision is recovered with explicit status and
integrity checks, without interpreting its projection.

## Relations and preservation

Core `Full` is directional documentary coverage. Its projection uses
`urn:align:v1:full`, never an automatic `skos:exactMatch`. The other predicates
are `partial`, `related` and `contradicts` in the same namespace. Incoming SSSOM
predicates, including supplied SKOS mappings, are retained by the upstream codec
and are not converted into trusted core assertions. Inspection reports whether
the SKOS exact-match IRI is present, including declared CURIE aliases; it does not validate the
claim's scientific meaning.

SSSOM represents binary mappings. Compound N:M assertions are explicitly omitted
from that projection and named in `CompoundMappingOmitted` losses. RDF reifies
all assertions, including their multiple source and target IDs, directional
relation, method/configuration revision, review label and PROV `wasDerivedFrom`
evidence references. The canonical companion preserves source rights, editions,
contexts, evidence alternatives, scope, temporal fields, uncertainties and all
other core data. The projection does not flatten alternatives into an apparent
single sufficient evidence set.

SSSOM carries assertion ID, method/configuration/model revision and review label
in extension columns. The justification is `semapv:UnspecifiedMatching` because
an arbitrary method revision does not establish a particular matching process.
SSSOM source metadata and unknown extra columns are retained on inspection and
normalization. Non-finite or out-of-range confidence values are rejected
explicitly, in addition to upstream structural validation.

All bundle schemas reject unknown fields. Recovery checks the normalized JSON,
document digest, loss report, review-claim membership and projection digests.
With the recorded backend installed it re-derives the entire projection from the
companion, including review provenance, and rejects a mismatch. A caller should
use the recovered document's ordinary evidence and review gates before relying
on it. Export never fetches source content, contacts a service or publishes data.

## Real semantic validation

PurRDF parses the input Turtle and evaluates the fixed Align shapes with the
SHACL Recommendation profile `REC_20170720`. The shape explicitly targets
`urn:align:document`; an unrelated graph cannot pass merely by having no focus
nodes. It requires a document digest and schema version, and validates assertion
sources, targets, relation, method, configuration digest and review-state
datatypes and cardinalities.

The validator accepts only data and the repository's fixed shapes. It exposes no
caller-supplied queries, rules, imports or network resolution. Parse failure,
resource refusal, backend failure and a completed nonconforming report are
different outcomes. A conforming report proves only these documentary shape
constraints. It does not prove source truth, coverage, permission or acceptance.

The RDF serializer is PurRDF's public `emit_quad` Turtle codec. This projection
uses only the default graph; it makes no named-graph preservation claim. SSSOM
uses the public `sssom::parse_tsv`, `validate` and `serialize_tsv` APIs. No custom
general-purpose RDF, TSV or SHACL implementation is introduced.

## Dependency qualification and rollback

The optional components are exactly `purrdf-core`, `purrdf-text` and
`purrdf-shapes` version `5.1.2`. The upstream source inspected for their APIs and
manifests is
[`rust-v5.1.2` at `0192b0254d3ca6cac61b27516cff85705c2275d4`](https://github.com/Blackcat-Informatics/purrdf/tree/0192b0254d3ca6cac61b27516cff85705c2275d4).
Its workspace declares Rust 1.98 and edition 2024. Native integration targets
the repository's pinned Rust 1.100.1. Published API references are
[core](https://docs.rs/purrdf-core/5.1.2/purrdf_core/),
[text](https://docs.rs/purrdf-text/5.1.2/purrdf_text/) and
[shapes](https://docs.rs/purrdf-shapes/5.1.2/purrdf_shapes/).

The facade crate is not needed, but the component closure still includes RDF,
SPARQL, Datalog, GTS and other shared components. These are not featureless or
dependency-free substitutes. In particular, direct MIT/Apache/Mulan and Unicode
license expressions do not settle all transitive obligations: the resolved
closure includes CC-BY-4.0, BSD, ICU and Unicode attribution requirements. The
repository dependency admission and attribution review must qualify that exact
closure before any acceptance claim. This implementation does not claim that a
license gate passed. Disabling `semantic` provides the rollback: canonical JSON,
ingestion and exact retrieval remain available with explicit projection status.

## Resource boundaries

Defaults admit 2 MiB input or serialized bundle, 1,000 mappings and 10,000 RDF
triples. Hard ceilings are 2 MiB, 2,000 mappings and 20,000 triples. Bounds are
checked before returning a result. Input bytes bound parser admission; native
parsing finishes before its resulting triple count can be checked. Projection
generation checks triple capacity before each insertion.

Cancellation is observed before operations and between native phases. The
synchronous codec and SHACL calls are not forcibly interrupted. A strict elapsed
time limit requires caller-owned process isolation. These limits contain normal
resource admission; they do not assert arbitrary-document performance or a
wall-clock guarantee.

## Executable fixtures

`tests/fixtures/interchange` contains only public synthetic examples. The Turtle
fixture was authored independently of the export function. Tests mutate it to
remove a required field, change a datatype, or force a SKOS exact-match predicate
and require native nonconformance. Malformed Turtle, unrelated data and triple
budget refusal are tested separately. The external-style SSSOM fixture contains
an explicit SKOS claim and an extension column to check their preservation.

```sh
cargo test --locked --no-default-features --test interchange_contracts --test semantic_validation
cargo test --locked --no-default-features --features semantic --test interchange_contracts --test semantic_validation
```

These tests qualify executable boundaries and synthetic interoperability. They
do not substitute for independent researchers, real source rights clearance,
benchmark labels, ontology equivalence decisions or a scientific acceptance
study.
