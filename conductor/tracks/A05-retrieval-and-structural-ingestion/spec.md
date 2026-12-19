# A05 — Optional structural ingestion and candidate retrieval: specification

## Outcome

Deliver and qualify src/ingestion.rs and optional retrieval adapters for the **Optional capability** gate. Requirements: M05, M10, M25, S01, S02. Prerequisites: A02, A03.

## Scope and acceptance

The [task plan](plan.md) names each output and executable check or observed external action. Apply the shared [requirements](../../requirements.md), [design](../../design.md), [acceptance recipes](../../acceptance-recipes.md), [maturity](../../maturity.md) and [standards applicability](../../standards-applicability.md).

Conditional dependency rule: Required only for releases that include ingestion/retrieval. The typed JSON core accepts already extracted inputs without this track.

Implementation, native execution, independent evaluation, hosted reception, release publication and operating maturity are separate evidence scopes. Retain the core offline path, previous analyses, rights and rollback. Select the narrow work package at execution time; there is no automatic writer or publication authority.
