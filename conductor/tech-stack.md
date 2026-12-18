# Technology stack

Start with one Rust 2024 crate, an exact reviewed toolchain and Cargo.lock. Initially there are no runtime dependencies; add serde/serde_json/thiserror or other libraries only when a selected contract needs them. Keep publish=false until distribution, licensing and package qualification are received.

Retain useful existing implementations behind bounded adapters. Python/native references stay in their qualified environment. Optional research does not add mandatory Python, GPU, inference, database or network dependencies to the core. Test default/no-default/supported feature combinations separately.

Use repository-standards at [standards-lock.json](standards-lock.json) for resolution, Conductor, verification/research/release evidence and cumulative maintenance. Its canonical Python 3.15.3 is developer tooling, not a Rust runtime dependency. Keep official Conductor at the standards checkout's own lock; do not copy its controller or prompts here.

The [dependency review](dependencies-review.md) records candidates, dated version observations, limits and alternatives. Resolve latest stable compatible releases when adopting, lock native/model assets, and review necessary prerelease/older-version exceptions. Latest alone means neither compatible nor qualified.

`make verify` runs current plan/native foundation checks. Receipt-producing full assurance, deep tests, platforms and maintained coverage are A16–A20 deliverables. Future targets/adapters in plans are not claimed implemented today.
