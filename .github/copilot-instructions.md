# Copilot instructions for align

Read [AGENTS.md](../AGENTS.md), [conductor/index.md](../conductor/index.md),
[conductor/workflow.md](../conductor/workflow.md), and
[conductor/standards-lock.json](../conductor/standards-lock.json) before making
changes. Keep the offline Rust core `#![forbid(unsafe_code)]`, never log raw
submitted source text, preserve deterministic contracts, and verify with
`make verify-deep` or the CI feature matrix (`--all-features` and
`--no-default-features`).
