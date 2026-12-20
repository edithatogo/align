# Deterministic proposal retrieval

`align::retrieval` returns ranked requirement candidates from verified evidence
text in one target edition. It does not create assertions, assign coverage,
accept evidence or alter review history. Results retain evidence IDs and report
the full inventory, eligible records, missing evidence, and unavailable or
inapplicable records. An empty result can therefore be distinguished from a
missing or excluded corpus.

## Corpus and identity

Before every call, including a cache hit, the adapter validates the core
document and the target source's current bytes, revision, digest and rights in
the caller's `EvidenceContext`. It gathers evidence belonging to each applicable,
present requirement in that edition, verifies every span against the original
UTF-8 source, and concatenates excerpts in source-coordinate and ID order with a
single newline separator. Requirement labels are never used as a substitute for
missing source evidence. Records are ordered by requirement ID before indexing.

The result contains the normalized document digest, query digest and method
revision. Its snapshot digest also binds the request, including target edition,
top-k and method. `RetrievalCache` stores one disposable result. Reordering the
input collections does not change a normalized snapshot. Changed source bytes,
rights, edition, evidence, applicability or request invalidate the result or
produce a visible error. The cache is not an evidence store.

## Methods and dependency reuse

| Method | Availability | Meaning |
| --- | --- | --- |
| `RetrievalMethod::Exact` | Default build | Exact equality with the complete assembled evidence text; deterministic ID order for ties; score `"1"` |
| `RetrievalMethod::Bm25` | `semantic` feature | PurRDF's native BM25 implementation over one explicitly constructed text partition; upstream fixed decimal scores |

BM25 uses the exact published `purrdf-text =5.1.2` and `purrdf-core =5.1.2`
components. The inspected upstream tag `rust-v5.1.2` resolves to
[`0192b0254d3ca6cac61b27516cff85705c2275d4`](https://github.com/Blackcat-Informatics/purrdf/tree/0192b0254d3ca6cac61b27516cff85705c2275d4).
The adapter calls the public `TextIndex`, `TextIndexConfig`, `Analyzer`,
`PartitionKey` and `rank_partition` APIs. Ranking, Unicode analysis, fixed-point
scoring and the index implementation remain upstream; Align supplies the bounded
verified corpus and maps returned subjects back to requirement IDs. The exact
baseline is a string comparison, not a replacement generic ranker.

All indexed literals have no language tag and occupy the default graph with one
predicate. Their scores are therefore compared only within one partition.
`Analyzer::empty_lexicon()` is explicit: it requires no asset download, and this
configuration makes no claim to complete dictionary-based multilingual
segmentation. The method revision records that configuration. A query producing
no index terms fails visibly. A valid query with no matching posting returns an
empty candidate list.

The component crates have no optional feature table at the inspected revision.
Disabling their default features would not reduce their dependency graph. The
single Align `semantic` feature is opt-in and also supports interchange. Its
complete transitive license and attribution admission belongs to the repository
dependency gate; direct crate source inspection alone is not an admission pass.
See [interchange](interchange.md) for that boundary.

## Limits and cancellation

| Limit | Default | Hard ceiling |
| --- | ---: | ---: |
| Requirements in target edition | 1,000 | 2,000 |
| Source bytes and total assembled excerpt bytes | 1 MiB each | 2 MiB each |
| Query bytes | 4,096 | 4,096 |
| Admission work units | 1,000,000 | 2,000,000 |

`top_k` is positive and cannot exceed the admitted record limit. Admission work
charges assembled text and query bytes, evidence references and an upper bound
on query scalars times corpus records. These are bounded admission estimates,
not measured CPU instructions or an elapsed-time guarantee. The core document
also has its existing size limits.

Cancellation is checked before preparation, during corpus construction, between
native index/query phases and while materializing candidates. PurRDF is called
synchronously; an in-progress upstream indexing or ranking call is not forcibly
interrupted. Callers needing a strict wall-clock boundary must isolate this
bounded work in their own process supervisor. Failed or cancelled work never
returns a partial candidate list.

Selecting BM25 without the `semantic` feature returns
`optional_backend_unavailable`. Exact retrieval and typed JSON remain usable.
There is no silent change of method.

## Qualification scope

`tests/retrieval_contracts.rs` verifies evidence binding, missing-data
denominators, deterministic ties, permutation invariance, cache/full agreement,
rights withdrawal, bounds and actual native BM25 execution. It uses synthetic
public examples and does not establish corpus-level recall or calibration.

```sh
cargo test --locked --no-default-features --test retrieval_contracts
cargo test --locked --no-default-features --features semantic --test retrieval_contracts
```

Historical TF-IDF/LSA comparisons, field-aware retrieval, measured recall@k on
held-out independent labels, embeddings, language qualification and model
experiments remain separate evidence requirements. BM25 similarity is not a
probability or a directional coverage judgment.
