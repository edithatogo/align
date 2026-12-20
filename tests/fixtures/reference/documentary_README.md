# Documentary reference corpus

`documentary_cases.json` contains thirteen authored public synthetic
expectations for the existing core. It complements the retained original DM02
Boolean oracle; it does not replace that independent provider implementation.

The named `reference_contracts` target builds each small documentary case from
the existing `tests/support/mod.rs` source and reviewer helpers. The frozen
matrix supplies expected disposition, coverage bucket, target inventory and
eligible denominator independently of the implementation output.

Cases cover direction, partial and absent mappings, unknown/missing/negative/
inapplicable targets, conflict, complete and incomplete multiple premises,
edition filtering and zero population. A separate N:M check proves that
structural reachability requires every premise and creates no reviewed coverage.

Run:

```sh
cargo test --locked --test reference_contracts
```

These are engineering fixtures with synthetic source text and synthetic review
receipts. They supply no independent scientific gold standard, historical
analytical parity, real consumer cutover or institutional approval.
