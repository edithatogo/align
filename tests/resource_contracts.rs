mod support;

use align::contracts::*;
use align::evidence::{EvidenceLimits, assess_with_limits};
use align::graph::{Direction, TraversalLimits, traverse};

#[test]
fn input_and_output_byte_bounds_are_independent_visible_errors() {
    let (boundary, _) = support::fixture();
    let mut exact_input = boundary.normalized_json().unwrap();
    exact_input.push_str(&" ".repeat(MAX_INPUT_BYTES - exact_input.len()));
    assert_eq!(exact_input.len(), MAX_INPUT_BYTES);
    assert_eq!(
        AlignmentDocument::from_json(&exact_input).unwrap(),
        boundary
    );
    assert_eq!(
        AlignmentDocument::from_json(&" ".repeat(MAX_INPUT_BYTES + 1))
            .unwrap_err()
            .code(),
        "input_too_large"
    );
    let (mut document, _) = support::fixture();
    let template = document.requirements[0].clone();
    document
        .requirements
        .extend((0..600).map(|index| Requirement {
            id: format!("large-{index}"),
            label: "x".repeat(4096),
            ..template.clone()
        }));
    assert!(document.validate().is_ok());
    assert_eq!(
        document.normalized_json().unwrap_err().code(),
        "output_too_large"
    );
}

#[test]
fn aggregate_records_and_premises_are_bounded_before_graph_work() {
    let (mut document, _) = support::fixture();
    let template = document.requirements[0].clone();
    document
        .requirements
        .extend((0..MAX_RECORDS).map(|index| Requirement {
            id: format!("record-{index}"),
            ..template.clone()
        }));
    assert_eq!(document.validate().unwrap_err().code(), "record_limit");
    let (mut document, _) = support::fixture();
    for index in 0..256 {
        let id = format!("premise-{index}");
        document.requirements.push(Requirement {
            id: id.clone(),
            ..template.clone()
        });
        document.assertions[0].source_ids.push(id);
    }
    assert_eq!(document.validate().unwrap_err().code(), "premise_limit");
}

#[test]
fn evidence_budget_exact_boundary_passes_and_one_less_fails() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let measured =
        assess_with_limits(&document, "map-a-b", &context, EvidenceLimits::default()).unwrap();
    let work = measured.work;
    assert!(work.hash_bytes > 1 && work.hash_operations > 1 && work.evidence_references > 1);
    let exact = EvidenceLimits {
        max_hash_bytes: work.hash_bytes,
        max_hash_operations: work.hash_operations,
        max_evidence_references: work.evidence_references,
    };
    assert_eq!(
        assess_with_limits(&document, "map-a-b", &context, exact).unwrap(),
        measured
    );
    for limits in [
        EvidenceLimits {
            max_hash_bytes: exact.max_hash_bytes - 1,
            ..exact
        },
        EvidenceLimits {
            max_hash_operations: exact.max_hash_operations - 1,
            ..exact
        },
        EvidenceLimits {
            max_evidence_references: exact.max_evidence_references - 1,
            ..exact
        },
    ] {
        assert_eq!(
            assess_with_limits(&document, "map-a-b", &context, limits)
                .unwrap_err()
                .code(),
            "evidence_work_budget_exceeded"
        );
    }
}

#[test]
fn graph_budget_exhaustion_is_not_partial_success_and_input_is_unchanged() {
    let (document, _) = support::fixture();
    let frozen = document.normalized_json().unwrap();
    let result = traverse(
        &document,
        &["requirement-a"],
        &[Relation::Full],
        Direction::Forward,
        TraversalLimits::default(),
    )
    .unwrap();
    let exact = TraversalLimits {
        max_work: result.work,
        max_requirements: 2,
        max_depth: 1,
    };
    assert_eq!(
        traverse(
            &document,
            &["requirement-a"],
            &[Relation::Full],
            Direction::Forward,
            exact
        )
        .unwrap(),
        result
    );
    for (limits, code) in [
        (
            TraversalLimits {
                max_work: exact.max_work - 1,
                ..exact
            },
            "graph_work_limit",
        ),
        (
            TraversalLimits {
                max_requirements: 1,
                ..exact
            },
            "graph_output_limit",
        ),
        (
            TraversalLimits {
                max_depth: 0,
                ..exact
            },
            "graph_depth_limit",
        ),
    ] {
        assert_eq!(
            traverse(
                &document,
                &["requirement-a"],
                &[Relation::Full],
                Direction::Forward,
                limits
            )
            .unwrap_err()
            .code(),
            code
        );
        assert_eq!(document.normalized_json().unwrap(), frozen);
    }
}
