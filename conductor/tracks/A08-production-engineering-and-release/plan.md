# A08 — production engineering and release

Status: planned; no completed tasks asserted. Prerequisites: A00, A03, A04, A06, A07. Requirements: M01, M02, M03, M04, M13, M14. Work package: WP-A08. Each task has an observable artifact/test; implement named checks before marking complete. Preserve prior evidence and hold missing external approvals.

## Phase 1: implementation and qualification

- [ ] A08.01 Review API and data schema compatibility, documented errors, bounds, resource usage, offline defaults, no implicit downloads; version migrations and changelog.
- [ ] A08.02 Apply central Rust dependency selection standard: cargo tree -d, cargo metadata --locked, licence/advisory/feature/MSRV checks, exact stable toolchain and current stable compatible versions; test rollback.
- [ ] A08.03 Run cargo fmt/clippy/test/doc with lock and default/all features; integration/consumer tests, proptest or equivalent seeded invariants; fuzz/mutation for material parsers and reasoning.
- [ ] A08.04 Qualify Linux, macOS, Windows native targets and actual packaging/install; record coverage, benchmark budget, determinism and generated-artifact drift.
- [ ] A08.05 Adopt central receipt schema, SBOM/checksums/provenance and build-only release path; verify hosted checks at exact head, independently review and receive main.
- [ ] A08.06 Keep Cargo publish=false until naming, rights, release authority and artifact provenance approved; no new paid provider, token, publication or production-equivalence claim.

## Phase 2: review and reception

- [ ] A08.07 Run affected native checks, review exact candidate independently, repair findings, verify receiving-main evidence, reconcile acceptance markers and archive only if all applicable criteria pass.

## Completion evidence

Record exact candidate and receiving SHA, command argv/status/runtime, fixture/method hashes, applicable rights, independent review findings and disposition. A blocked task stays unchecked; no generated receipt or plan constitutes native/scientific evidence.
