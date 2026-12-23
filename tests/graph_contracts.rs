mod support;
use align::contracts::*;
use align::graph::*;

fn graph(nodes: usize, edges: &[(&[usize], &[usize])]) -> AlignmentDocument {
    let (mut document, _) = support::fixture();
    let template = document.requirements[0].clone();
    let assertion = document.assertions[0].clone();
    document.requirements = (0..nodes)
        .map(|i| Requirement {
            id: format!("n{i}"),
            ..template.clone()
        })
        .collect();
    document.evidence.clear();
    document.assertions = edges
        .iter()
        .enumerate()
        .map(|(i, (from, to))| Assertion {
            id: format!("e{i}"),
            source_ids: from.iter().map(|n| format!("n{n}")).collect(),
            target_ids: to.iter().map(|n| format!("n{n}")).collect(),
            evidence_sets: vec![],
            ..assertion.clone()
        })
        .collect();
    document
}
fn walk(document: &AlignmentDocument, seeds: &[&str]) -> Reachability {
    traverse(
        document,
        seeds,
        &[Relation::Full],
        Direction::Forward,
        TraversalLimits::default(),
    )
    .unwrap()
}

#[test]
fn directed_cycles_isolates_and_parallel_edges_are_bounded() {
    let doc = graph(5, &[(&[0], &[1]), (&[1], &[2]), (&[2], &[0]), (&[0], &[1])]);
    let result = walk(&doc, &["n0"]);
    assert_eq!(result.requirement_ids, ["n0", "n1", "n2"]);
    assert_eq!(result.assertion_ids, ["e0", "e1", "e2", "e3"]);
    assert_eq!(walk(&doc, &["n4"]).requirement_ids, ["n4"]);
    let reverse = traverse(
        &doc,
        &["n1"],
        &[Relation::Full],
        Direction::Reverse,
        TraversalLimits::default(),
    )
    .unwrap();
    assert_eq!(reverse.requirement_ids, ["n0", "n1", "n2"]);
}

#[test]
fn all_hyperedge_premises_are_required_and_relations_are_explicit() {
    let mut doc = graph(4, &[(&[0, 1], &[2, 3])]);
    assert_eq!(walk(&doc, &["n0"]).requirement_ids, ["n0"]);
    assert_eq!(
        walk(&doc, &["n0", "n1"]).requirement_ids,
        ["n0", "n1", "n2", "n3"]
    );
    doc.assertions[0].relation = Relation::Related;
    assert_eq!(walk(&doc, &["n0", "n1"]).requirement_ids, ["n0", "n1"]);
}

#[test]
fn explicit_limits_and_unknown_nodes_never_produce_successful_empty_answers() {
    let doc = graph(3, &[(&[0], &[1]), (&[1], &[2])]);
    for (limits, code) in [
        (
            TraversalLimits {
                max_work: 1,
                ..Default::default()
            },
            "graph_work_limit",
        ),
        (
            TraversalLimits {
                max_depth: 1,
                ..Default::default()
            },
            "graph_depth_limit",
        ),
        (
            TraversalLimits {
                max_requirements: 1,
                ..Default::default()
            },
            "graph_output_limit",
        ),
        (
            TraversalLimits {
                max_work: 0,
                ..Default::default()
            },
            "graph_invalid_bounds",
        ),
    ] {
        assert_eq!(
            traverse(&doc, &["n0"], &[Relation::Full], Direction::Forward, limits)
                .unwrap_err()
                .code(),
            code
        );
    }
    assert_eq!(
        traverse(
            &doc,
            &["absent"],
            &[Relation::Full],
            Direction::Forward,
            TraversalLimits::default()
        )
        .unwrap_err()
        .code(),
        "graph_unknown_requirement"
    );
}

#[test]
fn exhaustive_three_node_digraphs_match_an_independent_transitive_closure() {
    for bits in 0u16..512 {
        let mut pairs = Vec::new();
        for a in 0..3 {
            for b in 0..3 {
                if bits & (1 << (a * 3 + b)) != 0 {
                    pairs.push((vec![a], vec![b]));
                }
            }
        }
        let edges: Vec<_> = pairs
            .iter()
            .map(|(a, b)| (a.as_slice(), b.as_slice()))
            .collect();
        let doc = graph(3, &edges);
        // Documentary correspondences require disjoint premises. Self-loops are
        // invalid contracts; cycles across distinct requirements are supported.
        if bits & 273 != 0 {
            assert_eq!(doc.validate().unwrap_err().code(), "overlapping_premises");
            continue;
        }
        for start in 0..3 {
            let mut known = [false; 3];
            known[start] = true;
            for _ in 0..3 {
                for (a, b) in &pairs {
                    if known[a[0]] {
                        known[b[0]] = true;
                    }
                }
            }
            let expected: Vec<_> = (0..3)
                .filter(|&i| known[i])
                .map(|i| format!("n{i}"))
                .collect();
            assert_eq!(
                walk(&doc, &[&format!("n{start}")]).requirement_ids,
                expected,
                "bits={bits},start={start}"
            );
        }
    }
}

#[test]
fn input_permutation_and_disconnected_nodes_preserve_reachability() {
    let mut doc = graph(4, &[(&[0], &[1]), (&[1], &[2])]);
    let original = walk(&doc, &["n0"]);
    // Display labels carry no graph identity; preserve IDs and every endpoint.
    for requirement in &mut doc.requirements {
        requirement.label = format!("Renamed label for {}", requirement.id);
    }
    assert_eq!(walk(&doc, &["n0"]), original);
    doc.requirements.reverse();
    doc.assertions.reverse();
    assert_eq!(walk(&doc, &["n0"]), original);
    let mut node = doc.requirements[0].clone();
    node.id = "isolated".into();
    doc.requirements.push(node);
    assert_eq!(walk(&doc, &["n0"]), original);
    // A connected node violates the disconnected-node precondition.
    let mut edge = doc.assertions[0].clone();
    edge.id = "new-edge".into();
    edge.source_ids = vec!["n2".into()];
    edge.target_ids = vec!["isolated".into()];
    doc.assertions.push(edge);
    assert_ne!(
        walk(&doc, &["n0"]).requirement_ids,
        original.requirement_ids
    );
}

#[test]
fn multi_premise_depth_uses_the_latest_premise_and_shortest_available_derivation() {
    let doc = graph(5, &[(&[0], &[1]), (&[0, 1], &[2]), (&[2, 3], &[4])]);
    let result = walk(&doc, &["n0", "n3"]);
    assert_eq!(result.depths["n1"], 1);
    assert_eq!(result.depths["n2"], 2);
    assert_eq!(result.depths["n4"], 3);
    let shortcut = graph(
        5,
        &[(&[0], &[1]), (&[0, 1], &[2]), (&[2, 3], &[4]), (&[0], &[2])],
    );
    let result = walk(&shortcut, &["n0", "n3"]);
    assert_eq!(result.depths["n2"], 1);
    assert_eq!(result.depths["n4"], 2);
}

#[test]
fn output_limit_and_coverage_filters_skip_inapplicable_and_cross_edition_targets() {
    let doc = graph(4, &[(&[0], &[1]), (&[1], &[2]), (&[2], &[3])]);
    let limits = TraversalLimits {
        max_requirements: 2,
        ..Default::default()
    };
    assert_eq!(
        traverse(&doc, &["n0"], &[Relation::Full], Direction::Forward, limits)
            .unwrap_err()
            .code(),
        "graph_output_limit"
    );

    let (mut cov_doc, texts) = support::fixture();
    cov_doc.assertions[0].applicability = Applicability::NotApplicable;
    let empty_sel = align::evidence::ReviewedSelection::from_histories(
        &cov_doc,
        &support::context(&texts),
        &support::reviewers(&cov_doc),
        &[],
    )
    .unwrap();
    let summary = coverage(&cov_doc, &empty_sel, "edition-a", "edition-b").unwrap();
    assert!(summary.full.is_empty());

    let (mut cross_doc, cross_texts) = support::fixture();
    let mut extra_target = cross_doc.requirements[0].clone();
    extra_target.id = "requirement-a2".into();
    let mut extra_span = cross_doc.evidence[0].clone();
    extra_span.id = "evidence-a2".into();
    extra_span.requirement_id = "requirement-a2".into();
    cross_doc.requirements.push(extra_target);
    cross_doc.evidence.push(extra_span);
    cross_doc.assertions[0]
        .target_ids
        .push("requirement-a2".into());
    cross_doc.assertions[0].evidence_sets[0].push("evidence-a2".into());
    let cross_sel = support::reviewed(&cross_doc, &cross_texts);
    let cross_summary = coverage(&cross_doc, &cross_sel, "edition-a", "edition-b").unwrap();
    assert_eq!(cross_summary.full, ["requirement-b"]);
}

#[test]
fn network_topology_projects_degrees_parallel_surplus_components_and_scope() {
    let (mut doc, texts) = support::fixture();
    // Add an isolated requirement and a parallel assertion on the same directed dyad.
    doc.requirements.push(Requirement {
        id: "requirement-iso".into(),
        edition_id: "edition-b".into(),
        label: "Isolated".into(),
        applicability: Applicability::Applicable,
        availability: Availability::Present,
    });
    let mut parallel = doc.assertions[0].clone();
    parallel.id = "assertion-parallel".into();
    doc.assertions.push(parallel);

    let proposed = network_topology(
        &doc,
        None,
        &[Relation::Full],
        ProjectionScope::ProposedAndReviewed,
    )
    .unwrap();
    assert_eq!(proposed.loaded_nodes, 3);
    assert_eq!(proposed.active_nodes, 2);
    assert_eq!(proposed.isolated_nodes, ["requirement-iso"]);
    assert_eq!(proposed.assertion_edges, 2);
    assert_eq!(proposed.unique_directed_dyads, 1);
    assert_eq!(proposed.self_loop_assertions, 0);
    assert_eq!(proposed.parallel_edge_surplus, 1);
    assert_eq!(
        proposed.weakly_connected_components,
        vec![
            vec!["requirement-a".to_string(), "requirement-b".to_string()],
            vec!["requirement-iso".to_string()],
        ]
    );
    assert_eq!(proposed.strongly_connected_components.len(), 3);

    // ReviewedOnly fails closed when ReviewedSelection is missing.
    assert_eq!(
        network_topology(&doc, None, &[Relation::Full], ProjectionScope::ReviewedOnly)
            .unwrap_err()
            .code(),
        "graph_missing_reviewed_selection"
    );

    // ReviewedOnly with an empty selection leaves every node isolated.
    let empty = align::evidence::ReviewedSelection::from_histories(
        &doc,
        &support::context(&texts),
        &support::reviewers(&doc),
        &[],
    )
    .unwrap();
    let rev_only = network_topology(
        &doc,
        Some(&empty),
        &[Relation::Full],
        ProjectionScope::ReviewedOnly,
    )
    .unwrap();
    assert_eq!(rev_only.assertion_edges, 0);
    assert_eq!(rev_only.active_nodes, 0);
    assert_eq!(rev_only.isolated_nodes.len(), 3);

    // Invalid relation bounds rejected.
    assert_eq!(
        network_topology(&doc, None, &[], ProjectionScope::ProposedAndReviewed)
            .unwrap_err()
            .code(),
        "graph_invalid_bounds"
    );
}
