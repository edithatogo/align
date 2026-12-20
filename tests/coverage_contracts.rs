mod support;
use align::contracts::*;
use align::evidence::ReviewedSelection;
use align::graph::*;

#[test]
fn exact_inventory_denominators_preserve_all_missing_states() {
    let (mut doc, texts) = support::fixture();
    let template = doc.requirements[1].clone();
    for (id, applicability, availability) in [
        ("gap", Applicability::Applicable, Availability::Present),
        ("na", Applicability::NotApplicable, Availability::Present),
        ("missing", Applicability::Applicable, Availability::Missing),
        ("unknown", Applicability::Unknown, Availability::Present),
        (
            "negative",
            Applicability::Applicable,
            Availability::Negative,
        ),
    ] {
        doc.requirements.push(Requirement {
            id: id.into(),
            applicability,
            availability,
            ..template.clone()
        });
    }
    let selection = support::reviewed(&doc, &texts);
    let result = coverage(&doc, &selection, "edition-a", "edition-b").unwrap();
    assert_eq!(result.target_inventory, 6);
    assert_eq!(result.eligible, 2);
    assert_eq!(result.full, ["requirement-b"]);
    assert_eq!(result.gap_ids(), ["gap"]);
    assert_eq!(result.inapplicable, ["na"]);
    assert_eq!(result.missing, ["missing"]);
    assert_eq!(result.unknown, ["unknown"]);
    assert_eq!(result.negative, ["negative"]);
    assert_eq!(
        result.full_fraction,
        Some(Ratio {
            numerator: 1,
            denominator: 2
        })
    );
    assert_eq!(
        result.eligible
            + result.inapplicable.len()
            + result.missing.len()
            + result.unknown.len()
            + result.negative.len(),
        result.target_inventory
    );
}

#[test]
fn proposals_partial_related_and_wrong_direction_never_become_full_coverage() {
    let (mut doc, texts) = support::fixture();
    let empty = ReviewedSelection::from_histories(
        &doc,
        &support::context(&texts),
        &support::reviewers(&doc),
        &[],
    )
    .unwrap();
    let proposed = coverage(&doc, &empty, "edition-a", "edition-b").unwrap();
    assert!(proposed.full.is_empty());
    assert_eq!(proposed.unresolved, ["requirement-b"]);
    doc.assertions[0].relation = Relation::Partial;
    let selection = support::reviewed(&doc, &texts);
    let partial = coverage(&doc, &selection, "edition-a", "edition-b").unwrap();
    assert!(partial.full.is_empty());
    assert_eq!(partial.partial, ["requirement-b"]);
    assert_eq!(
        coverage(&doc, &selection, "edition-b", "edition-a")
            .unwrap()
            .unmatched,
        ["requirement-a"]
    );
    doc.assertions[0].relation = Relation::Related;
    let selection = support::reviewed(&doc, &texts);
    assert_eq!(
        coverage(&doc, &selection, "edition-a", "edition-b")
            .unwrap()
            .unmatched,
        ["requirement-b"]
    );
}

#[test]
fn zero_population_and_stale_reviews_are_explicit() {
    let (mut doc, texts) = support::fixture();
    doc.assertions.clear();
    doc.evidence.retain(|e| e.requirement_id != "requirement-b");
    doc.requirements.retain(|r| r.id != "requirement-b");
    let empty = ReviewedSelection::from_histories(
        &doc,
        &support::context(&texts),
        &support::reviewers(&doc),
        &[],
    )
    .unwrap();
    let result = coverage(&doc, &empty, "edition-a", "edition-b").unwrap();
    assert_eq!(result.target_inventory, 0);
    assert_eq!(result.full_fraction, None);
    assert!(coverage(&doc, &empty, "not-an-edition", "edition-b").is_err());
    let (mut doc, texts) = support::fixture();
    let current = support::reviewed(&doc, &texts);
    doc.assertions[0].method_revision = "changed.v2".into();
    assert!(coverage(&doc, &current, "edition-a", "edition-b").is_err());
}

#[test]
fn permutations_and_duplicate_support_do_not_double_count() {
    let (mut doc, texts) = support::fixture();
    let mut second = doc.assertions[0].clone();
    second.id = "second-independent-proposal".into();
    doc.assertions.push(second);
    let original = coverage(
        &doc,
        &support::reviewed(&doc, &texts),
        "edition-a",
        "edition-b",
    )
    .unwrap();
    assert_eq!(original.full.len(), 1);
    doc.requirements.reverse();
    doc.assertions.reverse();
    doc.sources.reverse();
    let reordered = coverage(
        &doc,
        &support::reviewed(&doc, &texts),
        "edition-a",
        "edition-b",
    )
    .unwrap();
    assert_eq!(original, reordered);
}

#[test]
fn missing_source_premises_remain_unresolved_and_mixed_editions_are_filtered() {
    let (mut doc, texts) = support::fixture();
    doc.requirements[0].availability = Availability::Missing;
    let empty = ReviewedSelection::from_histories(
        &doc,
        &support::context(&texts),
        &support::reviewers(&doc),
        &[],
    )
    .unwrap();
    assert_eq!(
        coverage(&doc, &empty, "edition-a", "edition-b")
            .unwrap()
            .unresolved,
        ["requirement-b"]
    );
    doc.requirements[0].availability = Availability::Present;
    let mut foreign = doc.requirements[1].clone();
    foreign.id = "other-source-premise".into();
    doc.requirements.push(foreign);
    doc.assertions[0]
        .source_ids
        .push("other-source-premise".into());
    let empty = ReviewedSelection::from_histories(
        &doc,
        &support::context(&texts),
        &support::reviewers(&doc),
        &[],
    )
    .unwrap();
    let summary = coverage(&doc, &empty, "edition-a", "edition-b").unwrap();
    assert!(summary.full.is_empty());
    assert!(summary.unresolved.is_empty());
    assert!(summary.unmatched.contains(&"requirement-b".to_string()));
}
