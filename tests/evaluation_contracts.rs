use align::contracts::source_digest;
use align::evaluation::*;
use align::graph::Ratio;
use serde::Deserialize;

#[derive(Deserialize)]
struct CaseFixture {
    id: String,
    group_id: String,
    source_family: String,
    edition_id: String,
    source_text: String,
    partition: Partition,
    label: ReferenceLabel,
}

#[derive(Deserialize)]
struct Fixture {
    schema_version: u32,
    provenance: String,
    cases: Vec<CaseFixture>,
    calibration: Vec<Prediction>,
    evaluation: Vec<Prediction>,
}

fn fixture() -> (EvaluationDataset, Vec<Prediction>, Vec<Prediction>) {
    let fixture: Fixture =
        serde_json::from_str(include_str!("fixtures/evaluation/engineering_cases.json")).unwrap();
    assert_eq!(fixture.schema_version, 1);
    assert!(fixture.provenance.contains("synthetic"));
    let dataset = EvaluationDataset {
        schema_version: 1,
        protocol_id: "directional-support.fixture.v1".into(),
        method_revisions: vec!["baseline.v1".into(), "challenger.v1".into()],
        seed: 20261220,
        cases: fixture
            .cases
            .into_iter()
            .map(|case| EvaluationCase {
                provenance: LabelProvenance {
                    origin: LabelOrigin::Synthetic,
                    record_id: format!("reference-{}", case.id),
                    producer_revision: "authored-fixture.v1".into(),
                    reviewer_id: None,
                },
                content_sha256: source_digest(case.source_text.as_bytes()),
                id: case.id,
                group_id: case.group_id,
                source_family: case.source_family,
                edition_id: case.edition_id,
                partition: case.partition,
                label: case.label,
            })
            .collect(),
    };
    (dataset, fixture.calibration, fixture.evaluation)
}

#[test]
fn grouped_partitions_reject_group_family_edition_and_exact_content_leakage() {
    let (dataset, _, _) = fixture();
    let inventory = dataset.validate().unwrap();
    assert_eq!(inventory.partitions[&Partition::Development], 1);
    assert_eq!(inventory.partitions[&Partition::Calibration], 4);
    assert_eq!(inventory.partitions[&Partition::Evaluation], 10);
    for field in 0..4 {
        let mut leaked = dataset.clone();
        match field {
            0 => leaked.cases[1].group_id = leaked.cases[0].group_id.clone(),
            1 => leaked.cases[1].source_family = leaked.cases[0].source_family.clone(),
            2 => leaked.cases[1].edition_id = leaked.cases[0].edition_id.clone(),
            _ => leaked.cases[1].content_sha256 = leaked.cases[0].content_sha256.clone(),
        }
        assert_eq!(
            leaked.validate().unwrap_err().code(),
            "evaluation_partition_leakage"
        );
    }
    let mut missing_partition = dataset;
    missing_partition
        .cases
        .retain(|case| case.partition != Partition::Development);
    assert_eq!(
        missing_partition.validate().unwrap_err().code(),
        "evaluation_empty_partition"
    );
}

#[test]
fn every_confusion_abstention_missing_label_and_failure_denominator_is_retained() {
    let (dataset, _, predictions) = fixture();
    let result = evaluate(
        &dataset,
        "baseline.v1",
        &predictions,
        Partition::Evaluation,
        0.5,
    )
    .unwrap();
    assert_eq!(result.population, 10);
    assert_eq!(result.labeled, 7);
    assert_eq!(result.answered_labeled, 4);
    assert_eq!(result.answered_unscorable, 1);
    assert_eq!(result.abstained_total, 5);
    assert_eq!(result.below_threshold, 1);
    assert_eq!(
        (
            result.true_positive,
            result.false_positive,
            result.true_negative,
            result.false_negative
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(
        (result.abstained_positive, result.abstained_negative),
        (2, 1)
    );
    assert_eq!(
        result.risk,
        Some(Ratio {
            numerator: 2,
            denominator: 4
        })
    );
    assert_eq!(
        result.coverage,
        Some(Ratio {
            numerator: 4,
            denominator: 7
        })
    );
    assert_eq!(
        result.precision,
        Some(Ratio {
            numerator: 1,
            denominator: 2
        })
    );
    assert_eq!(
        result.recall,
        Some(Ratio {
            numerator: 1,
            denominator: 4
        })
    );
    assert_eq!(result.labels[&ReferenceLabel::Missing], 1);
    assert_eq!(result.labels[&ReferenceLabel::Disagreement], 1);
    assert_eq!(result.labels[&ReferenceLabel::Unknown], 1);
    assert_eq!(result.execution[&PredictionState::TimedOut], 1);
    assert_eq!(result.execution[&PredictionState::Unavailable], 1);
    assert_eq!(result.execution[&PredictionState::Cancelled], 1);
    assert_eq!(result.provenance[&LabelOrigin::Synthetic], 10);
    assert_eq!(result.resources.missing_elapsed, 10);
    assert_eq!(result.resources.missing_peak_memory, 10);
    assert_eq!(result.resources.missing_reviewer_time, 10);
}

#[test]
fn incomplete_duplicate_unexpected_and_nonfinite_predictions_are_rejected() {
    let (dataset, _, predictions) = fixture();
    let run = |values: &[Prediction]| {
        evaluate(&dataset, "baseline.v1", values, Partition::Evaluation, 0.5)
    };
    assert_eq!(
        run(&predictions[..9]).unwrap_err().code(),
        "prediction_inventory_mismatch"
    );
    let mut duplicate = predictions.clone();
    duplicate[1] = duplicate[0].clone();
    assert!(run(&duplicate).is_err());
    duplicate[1].case_id = "not-requested".into();
    assert!(run(&duplicate).is_err());
    for score in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        let mut invalid = predictions.clone();
        invalid[0].confidence = Some(score);
        assert_eq!(
            run(&invalid).unwrap_err().code(),
            "invalid_prediction_confidence"
        );
    }
    let mut inconsistent = predictions;
    inconsistent[0].state = PredictionState::Unavailable;
    assert!(run(&inconsistent).is_err());
}

#[test]
fn threshold_selection_uses_only_calibration_and_cannot_hide_abstentions() {
    let (dataset, calibration, evaluation) = fixture();
    let chosen = calibrate(
        &dataset,
        "challenger.v1",
        &calibration,
        &[0.0, 0.65, 0.85],
        0.0,
        0.5,
    )
    .unwrap()
    .unwrap();
    assert_eq!(chosen.partition, Partition::Calibration);
    assert_eq!(chosen.threshold, 0.65);
    assert_eq!(
        chosen.coverage,
        Some(Ratio {
            numerator: 3,
            denominator: 4
        })
    );
    assert_eq!(
        chosen.risk,
        Some(Ratio {
            numerator: 0,
            denominator: 3
        })
    );
    assert!(
        calibrate(
            &dataset,
            "challenger.v1",
            &evaluation,
            &[0.0, 0.65],
            0.0,
            0.5
        )
        .is_err()
    );
    assert!(
        calibrate(&dataset, "challenger.v1", &calibration, &[0.85], 0.0, 0.5)
            .unwrap()
            .is_none()
    );
    for thresholds in [vec![], vec![0.5, 0.5], vec![0.8, 0.1], vec![f64::NAN]] {
        assert!(
            risk_coverage(
                &dataset,
                "challenger.v1",
                &calibration,
                Partition::Calibration,
                &thresholds
            )
            .is_err()
        );
    }
    let curve = risk_coverage(
        &dataset,
        "baseline.v1",
        &evaluation,
        Partition::Evaluation,
        &[0.0, 0.5, 1.0],
    )
    .unwrap();
    assert!(
        curve
            .windows(2)
            .all(|pair| pair[0].answered_labeled >= pair[1].answered_labeled)
    );
    assert_eq!(curve[2].risk, None);
    assert_eq!(curve[2].abstained_total, 10);
}

#[test]
fn declared_independence_requires_separate_producer_and_reviewer_provenance() {
    let (mut dataset, _, _) = fixture();
    dataset.cases[0].provenance.origin = LabelOrigin::IndependentReview;
    assert!(dataset.validate().is_err());
    dataset.cases[0].provenance.reviewer_id = Some("fixture-reviewer".into());
    dataset.cases[0].provenance.producer_revision = "challenger.v1".into();
    assert_eq!(
        dataset.validate().unwrap_err().code(),
        "independent_label_provenance_required"
    );
    dataset.cases[0].provenance.producer_revision = "external-reference.v1".into();
    dataset.validate().unwrap();
    // This verifies a declared contract only; it does not authenticate the reviewer.
}

#[test]
fn zero_labeled_population_has_no_invented_rate_and_resources_preserve_unknowns() {
    let (mut dataset, _, mut predictions) = fixture();
    for case in &mut dataset.cases {
        if case.partition == Partition::Evaluation {
            case.label = ReferenceLabel::Missing;
        }
    }
    predictions[0].resources = ResourceObservation {
        elapsed_millis: Some(7),
        peak_memory_bytes: Some(128),
        reviewer_millis: Some(11),
    };
    let result = evaluate(
        &dataset,
        "baseline.v1",
        &predictions,
        Partition::Evaluation,
        0.5,
    )
    .unwrap();
    assert_eq!(result.labeled, 0);
    assert_eq!(result.coverage, None);
    assert_eq!(result.risk, None);
    assert_eq!(result.precision, None);
    assert_eq!(result.recall, None);
    assert_eq!(result.resources.observed_elapsed_millis, 7);
    assert_eq!(result.resources.missing_elapsed, 9);
    assert_eq!(result.resources.observed_peak_memory_bytes, Some(128));
    predictions[0].resources.elapsed_millis = Some(u64::MAX);
    predictions[1].resources.elapsed_millis = Some(1);
    assert_eq!(
        evaluate(
            &dataset,
            "baseline.v1",
            &predictions,
            Partition::Evaluation,
            0.5
        )
        .unwrap_err()
        .code(),
        "evaluation_resource_overflow"
    );
}

#[test]
fn frozen_manifest_identity_changes_with_split_method_and_label_not_record_order() {
    let (dataset, _, _) = fixture();
    let identity = dataset.digest().unwrap();
    let mut reordered = dataset.clone();
    reordered.cases.reverse();
    reordered.method_revisions.reverse();
    assert_eq!(reordered.digest().unwrap(), identity);
    for field in 0..3 {
        let mut changed = dataset.clone();
        match field {
            0 => changed.seed += 1,
            1 => changed.method_revisions[0] = "baseline.v2".into(),
            _ => changed.cases[0].label = ReferenceLabel::Unsupported,
        }
        assert_ne!(changed.digest().unwrap(), identity);
    }
}

#[test]
fn canonical_run_links_require_unique_attempt_ids_and_never_overwrite_a_definition() {
    // Identity bookkeeping only: canonical envelope validation is exercised by
    // fixtures/evaluation/research_contracts.py using the pinned shared verifier.
    let run = format!("sha256:{}", source_digest(b"synthetic-canonical-link"));
    let changed = format!("sha256:{}", source_digest(b"changed-definition-link"));
    let mut attempts = ExperimentAttempts::for_canonical_run(&run).unwrap();
    attempts.record(&run, "attempt-1").unwrap();
    attempts.record(&run, "attempt-2").unwrap();
    assert_eq!(attempts.attempt_ids().len(), 2);
    assert_eq!(
        attempts.record(&run, "attempt-1").unwrap_err().code(),
        "duplicate_research_attempt"
    );
    assert_eq!(
        attempts.record(&changed, "attempt-3").unwrap_err().code(),
        "research_definition_changed"
    );
    assert!(ExperimentAttempts::for_canonical_run("latest").is_err());
}

#[test]
fn bounded_manifest_parser_rejects_unknown_fields_and_oversize_inputs() {
    let (dataset, _, _) = fixture();
    let json = serde_json::to_string(&dataset).unwrap();
    assert_eq!(EvaluationDataset::from_json(&json).unwrap(), dataset);
    let invalid = json.replacen('{', "{\"scientifically_accepted\":true,", 1);
    assert_eq!(
        EvaluationDataset::from_json(&invalid).unwrap_err().code(),
        "invalid_evaluation_json"
    );
    assert_eq!(
        EvaluationDataset::from_json(&" ".repeat(align::contracts::MAX_INPUT_BYTES + 1))
            .unwrap_err()
            .code(),
        "evaluation_input_limit"
    );
}

#[test]
fn stratified_sample_is_deterministic_per_stratum_and_rejects_invalid_inputs() {
    let candidates = vec![
        SamplingCandidate {
            assertion_id: "a1".into(),
            stratum: "alpha".into(),
        },
        SamplingCandidate {
            assertion_id: "a2".into(),
            stratum: "alpha".into(),
        },
        SamplingCandidate {
            assertion_id: "a3".into(),
            stratum: "alpha".into(),
        },
        SamplingCandidate {
            assertion_id: "b1".into(),
            stratum: "beta".into(),
        },
    ];
    let first = stratified_sample(&candidates, 2, "seed-2026").unwrap();
    let mut reversed = candidates.clone();
    reversed.reverse();
    let second = stratified_sample(&reversed, 2, "seed-2026").unwrap();
    assert_eq!(first, second);
    assert_eq!(first.frame_candidates, 4);
    assert_eq!(first.selected_ids.len(), 3);
    assert!(!first.human_reviewers_allocated);
    assert_eq!(first.human_judgements_captured, 0);
    assert_eq!(
        first.strata,
        vec![
            StratumCount {
                stratum: "alpha".into(),
                frame_count: 3,
                sample_count: 2,
            },
            StratumCount {
                stratum: "beta".into(),
                frame_count: 1,
                sample_count: 1,
            },
        ]
    );
    assert_eq!(
        stratified_sample(&candidates, 0, "seed-2026")
            .unwrap_err()
            .code(),
        "sampling_invalid_bounds"
    );
    assert_eq!(
        stratified_sample(&candidates, 1, " ").unwrap_err().code(),
        "sampling_invalid_seed"
    );
    let mut dup = candidates.clone();
    dup.push(candidates[0].clone());
    assert_eq!(
        stratified_sample(&dup, 1, "seed-2026").unwrap_err().code(),
        "sampling_duplicate_candidate"
    );
}

#[test]
fn reviewer_agreement_excludes_automated_handles_degenerate_marginals_and_never_validates() {
    let rec =
        |id: &str, rev: &str, decision: ReviewerDecision, origin: ReviewOrigin| ReviewerRecord {
            assertion_id: id.into(),
            reviewer_id: rev.into(),
            source_locator: "doc:p1".into(),
            decision,
            origin,
        };
    let records = vec![
        rec(
            "e1",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e1",
            "r2",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e2",
            "r1",
            ReviewerDecision::Reject,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e2",
            "r2",
            ReviewerDecision::Reject,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e3",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e3",
            "r2",
            ReviewerDecision::Reject,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e4",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "e5",
            "bot",
            ReviewerDecision::Accept,
            ReviewOrigin::Automated,
        ),
        rec(
            "e5",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
    ];
    let report = reviewer_agreement(&records, 6).unwrap();
    assert_eq!(
        report.status,
        AgreementStatus::ProvisionalAgreementEstimateNotAdjudication
    );
    assert!(!report.reviewer_identity_cryptographically_verified);
    assert!(!report.independent_authorisation_verified);
    assert_eq!(report.validated_count, 0);
    assert_eq!(report.paired_count, 3);
    assert_eq!(report.reviewed_unique_count, 5);
    assert_eq!(report.unreviewed_count, 1);
    assert_eq!(report.incomplete_ids, ["e4"]);
    assert_eq!(report.excluded_automated_ids, ["e5"]);
    assert_eq!(report.disagreement_ids, ["e3"]);
    assert_eq!(
        report.observed_agreement,
        Some(align::graph::Ratio {
            numerator: 2,
            denominator: 3,
        })
    );
    assert_eq!(
        report.expected_chance_agreement,
        Some(align::graph::Ratio {
            numerator: 4,
            denominator: 9,
        })
    );
    assert_eq!(report.cohens_kappa, Some(0.4));

    // Degenerate marginals (all Accept)
    let degenerate = vec![
        rec(
            "a",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "a",
            "r2",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "b",
            "r1",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
        rec(
            "b",
            "r2",
            ReviewerDecision::Accept,
            ReviewOrigin::ClaimedHuman,
        ),
    ];
    let deg = reviewer_agreement(&degenerate, 2).unwrap();
    assert_eq!(
        deg.status,
        AgreementStatus::KappaUndefinedDegenerateMarginals
    );
    assert_eq!(deg.cohens_kappa, None);

    // Zero pairs & single pair
    assert_eq!(
        reviewer_agreement(&[], 2).unwrap().status,
        AgreementStatus::BlockedNoIndependentPairs
    );
    assert_eq!(
        reviewer_agreement(&degenerate[..2], 2).unwrap().status,
        AgreementStatus::InsufficientPairsForReliability
    );

    // Error paths
    assert_eq!(
        reviewer_agreement(&degenerate, 1).unwrap_err().code(),
        "agreement_denominator_exceeded"
    );
    assert_eq!(
        reviewer_agreement(
            &[
                rec(
                    "a",
                    "r1",
                    ReviewerDecision::Accept,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "a",
                    "r1",
                    ReviewerDecision::Reject,
                    ReviewOrigin::ClaimedHuman
                ),
            ],
            2
        )
        .unwrap_err()
        .code(),
        "agreement_duplicate_reviewer"
    );
    assert_eq!(
        reviewer_agreement(
            &[
                rec(
                    "a",
                    "r1",
                    ReviewerDecision::Accept,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "a",
                    "r2",
                    ReviewerDecision::Accept,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "a",
                    "r3",
                    ReviewerDecision::Reject,
                    ReviewOrigin::ClaimedHuman
                ),
            ],
            2
        )
        .unwrap_err()
        .code(),
        "agreement_too_many_reviewers"
    );
    assert_eq!(
        reviewer_agreement(
            &[
                rec(
                    "a",
                    "r1",
                    ReviewerDecision::Accept,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "a",
                    "r2",
                    ReviewerDecision::Reject,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "b",
                    "r2",
                    ReviewerDecision::Reject,
                    ReviewOrigin::ClaimedHuman
                ),
                rec(
                    "b",
                    "r3",
                    ReviewerDecision::Accept,
                    ReviewOrigin::ClaimedHuman
                ),
            ],
            2
        )
        .unwrap_err()
        .code(),
        "agreement_inconsistent_reviewer_pair"
    );
}
