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
