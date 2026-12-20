# Public synthetic interchange fixtures

All content in this directory was created for Align contract testing. It contains
no real clinical records, private framework text, production labels or review
authority. No third-party source text is embedded. The repository owner's
license and distribution choice still governs reuse of these authored fixtures;
synthetic provenance does not select that license.

`valid.ttl` is an independently handwritten data fixture for Align's fixed
documentary SHACL shape, not output captured from the implementation under test.
Its repeated digest characters and synthetic URNs are deliberate. They test
shape constraints, not matching original source bytes.

`skos.tsv` is an external-style SSSOM fixture containing a supplied
`skos:exactMatch` claim and an unknown extension column. The importer must preserve
both without turning either into a trusted Align assertion. The URI
`https://example.org/` is a reserved documentation namespace.

Positive and negative behavior is exercised by `tests/semantic_validation.rs`
and `tests/interchange_contracts.rs`. Negative cases are explicit test mutations
of these fixtures. No scientific recall, rights clearance or independent review
result is represented here.
