# Design

## Architecture and ownership

```mermaid
flowchart TD
  S[Rights-cleared source or local private reference] --> X[Existing extraction adapter]
  D[Searchright discovery] --> X
  V[Sourceright source verification] --> E[Evidence contract]
  X --> E
  E --> C[Typed requirement and edition graph]
  C --> B[Deterministic candidate baseline]
  C --> N[Optional qualified model adapter]
  B --> P[Proposed correspondence]
  N --> P
  P --> Q[Context and evidence checks]
  Q --> G[Shared evidence-gate disposition]
  G --> R[Review or abstain]
  R --> A[Versioned accepted documentary map]
  A --> H[Coverage and change analysis]
  H --> I[Loss-aware SSSOM RDF or consumer export]
```

## Migration (do not replace oracle)

```mermaid
flowchart TD
  F[Frozen local reference and permitted fixture] --> O[Existing callable reference]
  F --> C[Incremental Rust candidate]
  O --> D[Discrete and numeric differential tests]
  C --> D
  D --> J{Parity within preregistered bounds?}
  J -->|Yes| S[Shadow consumer and rollback test]
  J -->|No| N[Versioned discrepancy analysis]
  N --> H[Defect review or prospective method study]
  S --> R[Explicit receiving and cutover]
```

## Automation boundary

```mermaid
flowchart TD
  C[Canonical standards and pinned Conductor] --> P[Selected ready work package]
  P --> T[Tests first and bounded implementation]
  T --> V[Native deterministic checks]
  V --> Q[Fresh read-only review]
  Q -->|Findings| T
  Q -->|Accepted| G[Existing PR lane and exact-head checks]
  G --> M[Receiving main verification]
  M --> A[Archive eligible completed task]
  V -->|Exhausted or missing| H[Hold with evidence]
```

## Core data model

```mermaid
erDiagram
  FRAMEWORK ||--o{ EDITION : contains
  EDITION ||--o{ REQUIREMENT : defines
  REQUIREMENT ||--o{ ASSERTION : subject
  ASSERTION ||--o{ PREMISE : requires
  PREMISE }o--|| REQUIREMENT : references
  ASSERTION ||--o{ EVIDENCE : supported_by
  EVIDENCE }o--|| EDITION : locates
  ASSERTION ||--o{ DECISION : reviewed_as
```

Use a single crate and versioned JSON contracts initially. Select one optional backend per capability. Preserve scope, typed direction, many-to-many premises, effective and known-at time, source rights, alternatives, missingness, uncertainty, model/runtime and review provenance. Never treat graph path, citation, model score or checksum as equivalence or authority. Full deterministic recompute is reference; selective incremental execution only after profiling and exact retraction parity.

## Delivery and maturity dependencies

```mermaid
flowchart TD
  F[Foundation and reuse] --> C[Deterministic core and parity]
  C --> H[Assurance and security]
  C --> P[Packaging and portability]
  C --> D[Docs and compatibility]
  H --> R[Release candidate]
  P --> R
  D --> R
  R --> U[Two consumer domains]
  F --> A[Canonical maintenance adoption]
  A --> O[Commissioning and recovery]
  U --> S[Sustained observation]
  O --> S
  S --> M[Dated maturity acceptance]
  C --> E[Optional independent research]
  E --> Q{Useful and qualified?}
  Q -->|Selected feature| H
  Q -->|No| B[Retained findings and deferral]
```

The DAG defines exact prerequisites. Optional research is not a core-release prerequisite; every shipped optional feature returns through applicable engineering gates. Observation and support remain real work after release.

## Failure and recovery states

```mermaid
stateDiagram-v2
  [*] --> Proposed
  Proposed --> Validated: Input and evidence checks
  Proposed --> Held: Invalid or unknown
  Validated --> Reviewed: Independent scoped decision
  Validated --> Held: Conflict or uncertainty
  Reviewed --> Superseded: New version accepted
  Reviewed --> Withdrawn: Evidence invalidated
  Held --> Proposed: New evidence or repaired input
  Superseded --> [*]
  Withdrawn --> [*]
```

Previous records remain immutable. Recovery creates a new run or restores a known version; incomplete work never silently becomes accepted output. Automation uses bounded attempts and retained failures, with authority held by its existing canonical owner.
