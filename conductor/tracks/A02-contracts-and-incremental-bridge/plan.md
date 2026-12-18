# A02 — contracts and incremental bridge

Status: planned; no completed tasks asserted. Prerequisites: A01. Requirements: M05, M08, M09, M10. Work package: WP-A02. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A02.01 Write versioned JSON examples and failing tests for framework, edition, requirement, actor/action/object/context, evidence locator, mapping assertion and review decision.
- [ ] A02.02 Implement serde typed IDs, validated references and explicit missing/conflict/negation/inapplicability; preserve source spans and scope; no permissive defaults.
- [ ] A02.03 Define direction, relation semantics and N:M groups with AND/OR premises; distinguish documentary support, equivalence and actual fulfilment; reject dangling endpoints and unknown enums.
- [ ] A02.04 Reuse existing callable reference through a narrowly scoped local adapter or subprocess exchanging versioned JSON; preserve runtime and error states, bound time/bytes and fail visibly; no silent fallback.
- [ ] A02.05 Implement a minimal Rust facade and deterministic JSON round-trip; cross-language contract tests prove exact identity and stable order.
- [ ] A02.06 Add independently authored two-framework end-to-end example; cargo test --locked contracts and cargo test --locked bridge (create actual named test targets or document equivalent exact commands).

## Phase 2: review and reception

- [ ] A02.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
