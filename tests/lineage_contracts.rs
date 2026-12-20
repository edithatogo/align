mod support;
use align::lineage::*;

#[test]
fn late_evidence_does_not_rewrite_earlier_known_at_view() {
    let (original, _) = support::fixture();
    let mut correction = original.clone();
    correction.requirements[0].label = "Corrected wording".into();
    let timeline = Timeline::default()
        .append(Snapshot::new("original", Some(10), 20, original.clone()).unwrap())
        .unwrap();
    let revised = timeline
        .append(Snapshot::new("correction", Some(10), 30, correction).unwrap())
        .unwrap();
    assert_eq!(revised.at(15, 25).unwrap().id(), "original");
    assert_eq!(revised.at(15, 35).unwrap().id(), "correction");
    assert_eq!(timeline.snapshots().len(), 1);
    assert!(revised.at(9, 35).is_none());
    let uncertain = revised
        .append(Snapshot::new("unknown-time", None, 40, original).unwrap())
        .unwrap();
    assert_eq!(uncertain.at(u64::MAX, u64::MAX).unwrap().id(), "correction");
}

#[test]
fn known_time_and_identity_conflicts_do_not_modify_snapshots() {
    let (document, _) = support::fixture();
    let timeline = Timeline::default()
        .append(Snapshot::new("one", Some(10), 20, document.clone()).unwrap())
        .unwrap();
    for (id, time, expected) in [
        ("one", 30, "duplicate_snapshot"),
        ("two", 20, "non_increasing_known_time"),
        ("two", 19, "non_increasing_known_time"),
    ] {
        assert_eq!(
            timeline
                .append(Snapshot::new(id, Some(10), time, document.clone()).unwrap())
                .unwrap_err()
                .code(),
            expected
        );
    }
    assert_eq!(timeline.snapshots().len(), 1);
}

#[test]
fn explicit_edition_links_reject_cycles_duplicate_edges_and_invalid_splits() {
    let (document, _) = support::fixture();
    let timeline = Timeline::default()
        .append(Snapshot::new("one", Some(10), 20, document).unwrap())
        .unwrap();
    let link = EditionLink {
        id: "next".into(),
        kind: LinkKind::Supersession,
        predecessors: vec!["edition-a".into()],
        successors: vec!["edition-b".into()],
        uncertain: true,
    };
    validate_links(&timeline, std::slice::from_ref(&link)).unwrap();
    let reverse = EditionLink {
        id: "reverse".into(),
        predecessors: link.successors.clone(),
        successors: link.predecessors.clone(),
        ..link.clone()
    };
    assert_eq!(
        validate_links(&timeline, &[link.clone(), reverse])
            .unwrap_err()
            .code(),
        "lineage_cycle"
    );
    let duplicate = EditionLink {
        id: "other".into(),
        ..link.clone()
    };
    assert_eq!(
        validate_links(&timeline, &[link.clone(), duplicate])
            .unwrap_err()
            .code(),
        "duplicate_lineage_edge"
    );
    let split = EditionLink {
        kind: LinkKind::Split,
        ..link
    };
    assert_eq!(
        validate_links(&timeline, &[split]).unwrap_err().code(),
        "lineage_link_arity"
    );
}

#[test]
fn impact_binds_source_rights_method_configuration_and_edition_changes() {
    let (original, _) = support::fixture();
    let same = difference(&original, &original).unwrap();
    assert!(same.affected_assertions.is_empty());
    assert!(!same.review_required);
    for change in 0..5 {
        let mut changed = original.clone();
        match change {
            0 => changed.sources[0].rights = align::contracts::SourceRights::Unknown,
            1 => changed.assertions[0].method_revision = "method.v2".into(),
            2 => {
                changed.assertions[0].configuration_sha256 =
                    align::contracts::source_digest(b"new-config")
            }
            3 => changed.assertions[0].model_revision = Some("model.v2".into()),
            _ => changed.editions[0].revision = "edition.v2".into(),
        }
        let report = difference(&original, &changed).unwrap();
        assert_eq!(report.affected_assertions, ["map-a-b"]);
        assert!(report.review_required);
        assert_ne!(report.previous_digest, report.current_digest);
    }
    let mut changed = original.clone();
    changed.requirements[0].label = "New wording".into();
    assert_eq!(
        difference(&original, &changed)
            .unwrap()
            .changed_requirements,
        ["requirement-a"]
    );
}

#[test]
fn unreferenced_requirement_changes_still_request_denominator_review() {
    let (original, texts) = support::fixture();
    let old_selection = support::reviewed(&original, &texts);
    let mut added = original.clone();
    let mut requirement = original.requirements[0].clone();
    requirement.id = "unmapped-requirement".into();
    added.requirements.push(requirement);
    let mut changed = added.clone();
    changed.requirements[2].label = "Changed unmapped requirement".into();
    for (before, after) in [(&original, &added), (&added, &original), (&added, &changed)] {
        let report = difference(before, after).unwrap();
        assert!(report.affected_assertions.is_empty());
        assert!(report.review_required);
        assert_ne!(report.previous_digest, report.current_digest);
    }
    assert!(old_selection.checked_ids_for(&added).is_err());
    assert!(!difference(&added, &added).unwrap().review_required);
}
