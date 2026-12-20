# Align

Align is a planned Rust library for evidence-grounded alignment between requirements, competency frameworks and other structured standards. It will preserve provenance, distinguish proposed and reviewed correspondences, and explain coverage, gaps and changes.

**Current status: planning and engineering foundation.** This repository contains a Rust package shell and an executable Conductor planning contract. It does not yet implement a mapping engine or demonstrate production, scientific or operational maturity. The package is unpublished; licence and distribution decisions remain open.

## Delivery plan

The [Conductor system](conductor/index.md) contains:

- [43 MoSCoW requirements](conductor/requirements.md) and [Mermaid designs](conductor/design.md).
- [23 tracks with 196 acceptance tasks](conductor/tracks.md), through retained-code reuse, incremental Rust migration, hardening, release and sustained operation.
- [Standards applicability](conductor/standards-applicability.md), [acceptance recipes](conductor/acceptance-recipes.md) and [maturity criteria](conductor/maturity.md).
- [Dependency comparisons](conductor/dependencies-review.md) and independently gated optional model/semantic/frontier studies.

Start with qualified existing implementations and small Rust boundaries. Preserve analyses and migrate one component at a time with differential checks and rollback. Reuse shared extraction/evidence/search/maintenance code where contracts fit. Public source and fixtures are synthetic or explicitly rights-cleared.

## Verify the foundation

Use the [deterministic assurance guide](conductor/assurance.md) to provision the pinned standards and existing Digital Equity collector, Python 3.15.3, the native toolchain and canonical privacy tools. Keep build and evidence directories outside the checkout:

~~~sh
make verify \
  PYTHON=/absolute/path/to/assurance-python/bin/python \
  STANDARDS_ROOT=/absolute/path/to/repository-standards \
  DONOR_ROOT=/absolute/path/to/digitalequity \
  ALIGN_EVIDENCE_ROOT=/new/external/evidence-directory
~~~

The harness runs all implemented Python suites, locked native bootstrap checks, dependency policy and privacy; it retains actual command/source evidence in canonical receipts. The verify-deep target adds reproducible permutation corpora. The verify-a16 target also checks track readiness and remains nonzero while domain/native/parity acceptance is missing. The empty Rust source guard remains in force.

A16's implementation is tracked separately from its blocked full acceptance. Supported platforms, central enrollment, hosted provider acceptance and bounded agentic commissioning have separate gates. The cycle is disabled. [Enrollment issue 565](https://github.com/edithatogo/repository-standards/issues/565) is the central boundary; [workflow](conductor/workflow.md) explains ownership and verification.
