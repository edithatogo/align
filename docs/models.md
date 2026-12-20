# Optional model output contracts

The `models` module validates outputs from an existing operator-selected model
adapter. It introduces no model, inference framework, download, service or
credential requirement. The deterministic core remains usable without an
inference runtime.

The new boundary reuses `AlignmentDocument`, source/span assessment,
`DecisionHistory` and the pinned evidence-gate. It does not duplicate their
review or evidence semantics.

## Exact selected tuple

`ModelIdentity` binds the model identity and revision, model-asset digest,
tokenizer digest, runtime revision, device, licence declaration, method revision
and configuration digest. Every output must match the independently selected
tuple exactly. Mutable revision labels, missing/zero digests, invalid bounds
and changed tuple components are rejected.

These are identity and consistency checks. Actual assets, applicable licence
rights, runtime installation and device execution need their own receipts.
No syntax check admits a model or activates a runtime.

## Structured expectations and evidence

The host supplies a `ProposalExpectation` independently of the model response.
It includes the exact document identity, assertion, relation, evidence-span
inventory and source/target actor/action/object/polarity/condition/exception
tuples. This host type is deliberately not deserializable from model output.

The model's `StructuredModelOutput` has strict fields and the existing 2 MiB
wire limit. Imported approval flags are invalid. Conditions and exceptions are
bounded sets of controlled identifiers; this module performs no general natural
language interpretation.

Validation requires all of the following:

1. Exact model tuple, document, assertion, method, configuration and confidence
   binding to the proposed documentary assertion.
2. Agreement with the independently supplied source and target expectations.
   Actor swaps, changed negation, omitted exceptions and changed conditions
   remain mismatches even when the output is valid JSON.
3. The complete expected evidence-span inventory, matching the assertion's
   retained alternatives.
4. Current actual source/span validation and a review-candidate disposition
   from the existing evidence assessment. Calibration comes from the host's
   separately obtained assertion-bound context. The model cannot set a trusted
   calibration or conflict flag.

The supported full-match profile is deliberately conservative: both structured
tuples must match in actor, action, object, polarity, conditions and exceptions;
the actor must be known and polarity must be determinate. This establishes
structural agreement with the declared profile, not universal semantic
equivalence. Qualified partial/related proposals preserve their declared
relation. General synonyms, role substitution or unstated exceptions require
independent domain evaluation before widening this profile.

## Outcomes and authority

Existing runtime adapters supply `ObservedModelRun`. Unavailable, failed,
timed-out, cancelled and unsupported outcomes remain distinct `ModelCheck`
variants; none falls back to a successful empty mapping. This contract preserves
observed failure states. Actual deadline enforcement, cancellation and resource
containment remain obligations of the chosen runtime adapter; the existing
retained-process bridge is available for its supported trusted local boundary.

A successful check returns `ModelCheck::Proposed` containing only a newly
proposed `DecisionHistory`. It contains no review record, reviewer authority
or receipt granting action. Independent documentary review uses the existing
core API. Scientific, institutional, repository, release and operational
authority are never generated from model output.

## Admission remains staged

| Stage | Required evidence outside this output validator |
| --- | --- |
| Candidate | Exact tuple, source rights, explicit baseline error and scoped task |
| Fixture-qualified | Positive and negative contract execution on that tuple |
| Independently evaluated | Frozen source-family holdouts, independent labels, complete errors/abstentions and uncertainty |
| Shadow observed | Actual consumer comparison, runtime cost, failures and rollback |
| Operationally admitted | Existing owner accepts the runtime, monitoring and retirement contract |
| Retired | Caller verification and preserved historical methods/results |

Record experiments and their attempts using the canonical research envelope
described in [research-experiments.md](research-experiments.md). The fixture
corpus neither installs nor commissions a model.

## Checks

```sh
cargo test --locked --test model_contracts
```

The public synthetic corpus covers tuple drift, actor/polarity/condition/
exception negatives, unknown roles, unsupported full matches, stale editions,
wrong actual source bytes, omitted spans, absent calibration, conflicts and
distinct runtime failures. Synthetic asset identities are test values, not
claims that a model artifact exists or ran.
