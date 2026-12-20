# Edition lineage and replay

`Snapshot` owns a validated document and exposes immutable access. `Timeline`
returns a new value when appending a snapshot. It rejects duplicate snapshot
identities, non-increasing known-at times, more than 64 snapshots and more than
64 MiB of serialized source contracts. Source text remains in the host's store.

Effective time describes when a snapshot applies; known-at time describes when
the host learned it. A query filters both independently and selects the latest
effective version, then its latest known correction. An unknown effective time
is retained but is not silently treated as zero. Late evidence can correct a
later known-at view without changing any earlier snapshot or earlier query.
These are full document snapshots, not inferred validity intervals for fragments.

Edition links explicitly distinguish one-to-one supersession, one-to-many split
and many-to-one merge. References, cardinalities, duplicate edges and cycles are
checked. An uncertain link remains uncertain. A lineage link does not itself
assert equivalence or transfer the old edition's review authority.

`difference` returns added, removed and changed requirement identities and the
assertions affected by their actual premises, source/edition metadata, rights,
method, model or configuration. It reports both source document digests. A
notification asks for review; it never promotes the changed result.

## Full replay and optional memoisation

`recompute(..., None)` is the full replay oracle. Supplying a `ReplayCache` can
reuse an unchanged transition. Keys bind the assertion's complete scoped
document, current independently supplied source observations and policy context,
and the input history's latest chained record. Source bytes are hashed once for
the context identity and are not retained in cache diagnostics. Any changed source
observation conservatively invalidates the cache. There is no persistent cache
import API or required cache service.

Every returned `ReviewedSelection` rechecks current evidence and reviewer scopes,
even on a cache hit. Revoking a reviewer therefore cannot preserve acceptance.
Changed or removed evidence withdraws a stale review through the existing
append-only history. An unsuccessful recomputation leaves the prior cache and
histories intact; callers replace them only with a completely successful result.
Discarding the cache and rebuilding gives the same histories and selections.

This initial route caps a replay at 512 assertions/histories and enumerates actual
replayed/reused transitions. Cache hits are not a throughput or complexity claim:
current acceptance checks still perform necessary evidence work. No Salsa,
parallel runtime or temporal database is introduced. Benchmark the named
consumer's full and cached paths before selecting further tooling. The
`lineage_contracts` and `incremental_parity` suites cover late corrections,
configuration/model/rights edits, source retraction, duplicate histories,
reviewer revocation and recovery after a rejected update.
