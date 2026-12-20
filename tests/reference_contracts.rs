mod support;
use align::contracts::*;
use align::evidence::{ReviewedSelection, assess};
use align::graph::{Direction, Ratio, TraversalLimits, coverage, traverse};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Corpus {
    schema_version: u32,
    provenance: String,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    scenario: String,
    source_edition: String,
    target_edition: String,
    reviewed: bool,
    assessment: Option<String>,
    bucket: String,
    ids: Vec<String>,
    eligible: usize,
    target_inventory: usize,
}

fn documentary_fixture(scenario: &str) -> (AlignmentDocument, BTreeMap<String, String>) {
    let (mut document, texts) = support::fixture();
    match scenario {
        "full" => {}
        "partial" => document.assertions[0].relation = Relation::Partial,
        "no_match" => document.assertions.clear(),
        "unknown" => document.requirements[1].availability = Availability::Unknown,
        "missing" => document.requirements[1].availability = Availability::Missing,
        "negative" => document.requirements[1].availability = Availability::Negative,
        "inapplicable" => document.requirements[1].applicability = Applicability::NotApplicable,
        "conflict" => {
            let mut opposite = document.assertions[0].clone();
            opposite.id = "opposed-assertion".into();
            opposite.relation = Relation::Contradicts;
            document.assertions.push(opposite);
        }
        "many_complete" | "many_incomplete" => {
            let mut premise = document.requirements[0].clone();
            premise.id = "requirement-c".into();
            premise.label = "Additional synthetic premise".into();
            document.requirements.push(premise);
            let mut span = document.evidence[0].clone();
            span.id = "evidence-c".into();
            span.requirement_id = "requirement-c".into();
            document.evidence.push(span);
            document.assertions[0]
                .source_ids
                .push("requirement-c".into());
            if scenario == "many_complete" {
                document.assertions[0].evidence_sets[0].push("evidence-c".into());
            }
        }
        "zero_population" => {
            document.assertions.clear();
            document
                .evidence
                .retain(|span| span.requirement_id != "requirement-b");
            document
                .requirements
                .retain(|requirement| requirement.id != "requirement-b");
        }
        _ => panic!("unknown frozen documentary scenario"),
    }
    (document, texts)
}

#[test]
fn frozen_documentary_reference_matrix_preserves_direction_scope_missingness_and_denominators() {
    let corpus: Corpus =
        serde_json::from_str(include_str!("fixtures/reference/documentary_cases.json")).unwrap();
    assert_eq!(corpus.schema_version, 1);
    assert!(corpus.provenance.contains("synthetic"));
    assert_eq!(corpus.cases.len(), 13);
    for case in corpus.cases {
        let (document, texts) = documentary_fixture(&case.scenario);
        document.validate().unwrap();
        let restored = AlignmentDocument::from_json(&document.normalized_json().unwrap()).unwrap();
        assert_eq!(restored.digest().unwrap(), document.digest().unwrap());
        let context = support::context(&texts);
        if let Some(expected) = &case.assessment {
            assert_eq!(
                assess(&document, "map-a-b", &context).unwrap().disposition,
                *expected,
                "{}",
                case.id
            );
        }
        let reviewed = if case.reviewed {
            support::reviewed(&document, &texts)
        } else {
            ReviewedSelection::from_histories(
                &document,
                &context,
                &support::reviewers(&document),
                &[],
            )
            .unwrap()
        };
        let summary = coverage(
            &document,
            &reviewed,
            &case.source_edition,
            &case.target_edition,
        )
        .unwrap();
        let observed = match case.bucket.as_str() {
            "full" => &summary.full,
            "partial" => &summary.partial,
            "unresolved" => &summary.unresolved,
            "unmatched" => &summary.unmatched,
            "unknown" => &summary.unknown,
            "missing" => &summary.missing,
            "negative" => &summary.negative,
            "inapplicable" => &summary.inapplicable,
            _ => panic!("unknown expected documentary bucket"),
        };
        assert_eq!(*observed, case.ids, "{}", case.id);
        assert_eq!(summary.eligible, case.eligible, "{}", case.id);
        assert_eq!(
            summary.target_inventory, case.target_inventory,
            "{}",
            case.id
        );
        assert_eq!(
            summary.eligible
                + summary.missing.len()
                + summary.unknown.len()
                + summary.negative.len()
                + summary.inapplicable.len(),
            summary.target_inventory,
            "{}",
            case.id
        );
        let fraction = (case.eligible != 0).then_some(Ratio {
            numerator: summary.full.len(),
            denominator: case.eligible,
        });
        assert_eq!(summary.full_fraction, fraction, "{}", case.id);
    }
}

#[test]
fn multiple_premise_reference_does_not_activate_from_one_premise_or_create_review_authority() {
    let (document, texts) = documentary_fixture("many_complete");
    let partial = traverse(
        &document,
        &["requirement-a"],
        &[Relation::Full],
        Direction::Forward,
        TraversalLimits::default(),
    )
    .unwrap();
    assert_eq!(partial.requirement_ids, ["requirement-a"]);
    let reached = traverse(
        &document,
        &["requirement-a", "requirement-c"],
        &[Relation::Full],
        Direction::Forward,
        TraversalLimits::default(),
    )
    .unwrap();
    assert_eq!(
        reached.requirement_ids,
        ["requirement-a", "requirement-b", "requirement-c"]
    );
    let empty = ReviewedSelection::from_histories(
        &document,
        &support::context(&texts),
        &support::reviewers(&document),
        &[],
    )
    .unwrap();
    let summary = coverage(&document, &empty, "edition-a", "edition-b").unwrap();
    assert!(summary.full.is_empty());
    assert_eq!(summary.unresolved, ["requirement-b"]);
}
