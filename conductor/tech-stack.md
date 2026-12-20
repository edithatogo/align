# Technology stack

Use one Rust 2024 crate, the exact reviewed Rust 1.100.1 toolchain and Cargo.lock. The Cargo package is `align-frame`, its library import is `align`, and authored code is Apache-2.0. The default runtime reuses Serde, serde_json, SHA-2 and the pinned shared evidence gate. Optional semantic and process features reuse the selected PurRDF components and Unix process controls; Proptest is development-only. Keep publish=false until distribution and package qualification are received.

Retain useful existing implementations behind bounded adapters. Python/native references stay in their qualified environment. Optional research does not add mandatory Python, GPU, inference, database or network dependencies to the core. Test default/no-default/supported feature combinations separately.

Use repository-standards at [standards-lock.json](standards-lock.json) for resolution, Conductor, verification/research/release evidence and cumulative maintenance. Its canonical Python 3.15.3 is developer tooling, not a Rust runtime dependency. Keep official Conductor at the standards checkout's own lock; do not copy its controller or prompts here.

The [dependency review](dependencies-review.md) records candidates, dated version observations, limits and alternatives. Resolve latest stable compatible releases when adopting, lock native/model assets, and review necessary prerelease/older-version exceptions. Latest alone means neither compatible nor qualified.

`make verify` runs current plan/native foundation checks. Receipt-producing full assurance, deep tests, platforms and maintained coverage are A16–A20 deliverables. Future targets/adapters in plans are not claimed implemented today.
