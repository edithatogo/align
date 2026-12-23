# Evaluation contracts

The `evaluation` module measures a predeclared binary question: whether a
particular directional documentary assertion is supported. It supplies bounded
input checks and exact counts for A09/A14 engineering work. It does not establish
scientific validity, independence of a reviewer, population representativeness,
transportability or an improvement over another method.

## Freeze inputs before comparing methods

`EvaluationDataset` links a protocol ID, the included method revisions, a seed
and an explicit inventory of cases. Each case carries its group, source family,
edition, exact source-content digest, partition, reference label and label
provenance. The protocol supplies the directional question and meaning of
supported versus unsupported; a missing label is never treated as unsupported.

`EvaluationDataset::from_json` uses the existing 2 MiB wire bound and strict
fields. `validate` permits at most 10,000 cases and eight method identities.
Every development, calibration and evaluation partition must be nonempty.
Case IDs must be unique. A group, source family, edition or identical content
digest cannot cross partitions. Multiple questions from one source may remain
together within a partition.

These checks detect declared identity overlap. The host must independently
establish content identities and inspect near-duplicate wording, shared labels,
derivation leakage and population selection. A seed records the chosen protocol;
this module does not randomly split observations or pretend that row-level
randomization separates shared sources.

`digest` normalizes case and method ordering. Changes to labels, partitions,
method identities, seed or provenance change the manifest identity. Link these
bytes from the existing canonical research envelope as a versioned input.

## Label provenance

The labels are `Supported`, `Unsupported`, `Unknown`, `Disagreement` and
`Missing`. Provenance explicitly distinguishes `IndependentReview`,
`Synthetic` and `ModelGenerated`. A declared independent review requires a
reviewer reference and a producer distinct from every evaluated method.
This is a consistency check. A caller can supply a false declaration, so actual
independent authentication and labeling-process review remain external evidence.

The public engineering corpus is entirely synthetic. Its known answers test
the software contract; they are not a scientific gold standard. Unknown,
disagreement and missing labels remain separately counted and cannot become
correct or incorrect predictions.

## Complete result inventory and denominators

Call `evaluate` with one result for every requested case in a single partition.
Omitted, duplicate, extra and wrong-partition results are errors. An unavailable
result must be present with its actual state. The supported states preserve
predicted support, predicted no support, abstention, unavailable runtime,
failure, timeout, cancellation and unsupported input separately.

Predictions need finite confidence in [0, 1]. Non-prediction states must have
no confidence. The threshold refers low-confidence predictions for review;
it does not turn them into negative answers.

| Output | Exact denominator or interpretation |
| --- | --- |
| Confusion matrix | TP, FP, TN and FN among answered cases with supported/unsupported references |
| Positive/negative abstentions | Labeled cases referred by threshold or having any non-answer execution state |
| Coverage | Answered labeled cases / all labeled cases |
| Risk | FP + FN / answered labeled cases |
| Exactness | TP + TN / answered labeled cases |
| Precision | TP / all answered positive predictions with known binary references |
| Recall | TP / all supported references, including abstained/unavailable positives |
| Answered unscorable cases | Predictions whose labels are unknown, disputed or missing |
| Zero denominator | `None`, never an invented 0% or 100% |

All execution, label and provenance counts remain in each result. Unsupported
matches correspond to false positives for the frozen question; missed supported
cases include false negatives and positive abstentions. There is no automatic
scientific acceptance field.

Runtime and reviewer-time observations use checked integer sums; peak memory
uses the maximum observed value. Missing counters have explicit counts.
An observed subtotal with missing counters is not a complete cost measurement.

## Select thresholds without using the evaluation set

`risk_coverage` accepts up to 64 strictly increasing predeclared thresholds.
Each point retains the full confusion, failure, missingness and resource
inventory. `calibrate` accepts only calibration-case results. It chooses the
first supplied threshold meeting the predeclared empirical risk and coverage
criteria, or returns `None`. With increasing thresholds this chooses the
highest available coverage satisfying those criteria.

A calibration call cannot consume evaluation-case results because the complete
case inventory must match the calibration partition. The result remains tied to
the frozen dataset, selected method and calibration partition. Empirical
selection on synthetic or dependent labels supplies no conformal guarantee,
confidence interval or out-of-distribution assurance. Independent source-family
evaluation and uncertainty analysis remain required for a scientific claim.

## Adjudication sampling and reviewer agreement

`evaluation::stratified_sample` creates a reproducible, reviewer-neutral
sampling frame without replacement ranked by SHA-256(`seed\0assertion_id`)
within each stratum. It allocates no human reviewers and captures no
judgements.

`evaluation::reviewer_agreement` summarizes claimed two-reviewer records
conservatively, reporting exact `Ratio` values for observed and chance
agreement plus rounded Cohen's kappa when marginals are non-degenerate. Any
assertion carrying `ReviewOrigin::Automated` provenance is excluded from human
pairing. The report never validates assertions, authenticates reviewer
identities or resolves disagreements.

## Checks

```sh
cargo test --locked --test evaluation_contracts
```

The corpus in `tests/fixtures/evaluation/engineering_cases.json` includes all
four confusion cells, threshold referral, missing labels, disagreement, unknown
labels, timeout, cancellation and unavailable execution. Tests separately reject
leakage, false independence declarations, incomplete predictions, malformed
confidence, unknown fields and oversized input. Native execution and receiving
evidence belong to the existing verification harness.
