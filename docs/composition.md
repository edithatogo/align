# Documentary composition

`composition::evaluate` evaluates a bounded disjunction of conjunctions against
explicit observations. Each premise identifies a requirement, responsibility
and authority. A matching requirement with the wrong responsibility or authority
remains unknown. The result is a review candidate and an explanation of the
supplied assumptions. It cannot construct an evidence review or authorize an
institutional action.

The truth states retain independent positive and negative support: unknown,
supported, refuted and contradictory. Conjunction requires positive support for
every premise and retains any refutation. Disjunction needs support for an
alternative and is refuted only when every alternative is refuted. Contradiction
is visible in the explanation and is never reported as satisfied. Partial support
in an incomplete conjunction remains unknown. A wholly supported alternative may
coexist with a contradictory unused alternative; both are reported.

The evaluator uses ordinary ordered collections and fixed truth tables. It has
at most 64 alternatives and 512 total premises, no recursive expression parser,
and a caller-tightened work ceiling. A real expired deadline returns `timeout`;
work exhaustion returns `resource_exhausted`. Neither returns a truth value or a
partial witness. Duplicate observations, repeated premises, unknown references
and malformed identities are errors. The smallest supplied fully supported
alternative is the witness, with deterministic lexical tie-breaking.

## Reuse and method boundary

This is a small documentary truth-table operation, not a new generic solver.
The existing incidence graph and source/evidence kernel remain authoritative.
The independently written 16-case AND and OR tables in
`tests/composition_contracts.rs` are the correctness oracle.

Z3 addresses actual logical satisfiability; an LP/MIP adapter such as `good_lp`
with HiGHS addresses real allocation/assignment constraints; retained POT methods
address soft transport costs. None is required to evaluate this bounded contract.
There is no admitted optimization objective or independent allocation benchmark
in this candidate, so those conditional experiments remain deferred. Revisit
when a named consumer supplies that problem, its independently labelled reference
and a measured failure of the simpler incidence representation. Check the exact
then-current upstream version, licence, native build and platform before adoption.

Similarity, transport cost, solver satisfiability and graph reachability do not
establish documentary entailment. Minimal witness selection here searches only
the provided alternatives; it does not solve arbitrary set cover, generate new
premises, or advertise a counterfactual as an accepted mapping. Richer graph,
recursive and solver trials retain separate A09/A11/A14 evidence and failed or
inconclusive attempts.
