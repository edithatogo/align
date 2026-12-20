mod support;

use align::contracts::*;
use align::evidence::{DecisionState, ReviewedSelection};
use align::graph::{Direction, Ratio, TraversalLimits, coverage, traverse};
use proptest::prelude::*;
use proptest::test_runner::{Config, RngSeed, TestCaseResult, TestRunner};

const CASES: u32 = 128;

fn check<S: Strategy>(name: &str, strategy: S, test: impl Fn(S::Value) -> TestCaseResult) {
    let seed = std::env::var("ALIGN_ASSURANCE_SEED")
        .map(|value| value.parse::<u64>().expect("invalid property seed"))
        .unwrap_or(20261220);
    let config = Config {
        cases: CASES,
        max_local_rejects: 0,
        max_global_rejects: 0,
        max_shrink_iters: 4096,
        // The collector retains the seed and minimized TestError in its external
        // log. Never create proptest-regressions inside a verified checkout.
        failure_persistence: None,
        rng_seed: RngSeed::Fixed(seed),
        ..Config::default()
    };
    let result = TestRunner::new(config).run(&strategy, test);
    if let Err(error) = result {
        panic!("property={name}; seed={seed}; {error}");
    }
    eprintln!(
        "ALIGN_PROPERTY_RESULT {{\"name\":\"{name}\",\"seed\":{seed},\"cases\":{CASES},\"rejected\":0}}"
    );
}

fn availability(state: u8) -> Availability {
    match state {
        0 => Availability::Present,
        1 => Availability::Missing,
        2 => Availability::Unknown,
        _ => Availability::Negative,
    }
}

#[test]
fn generated_roundtrips_preserve_fields_and_legal_permutations() {
    check(
        "roundtrip",
        (proptest::collection::vec(0u8..4, 1..24), any::<u32>()),
        |(states, time)| {
            let (mut document, _) = support::fixture();
            document.editions[0].effective_at = None;
            document.editions[0].known_at = u64::from(time);
            let template = document.requirements[1].clone();
            for (index, state) in states.iter().enumerate() {
                document.requirements.push(Requirement {
                    id: format!("generated-{index:02}"),
                    label: format!("Invented requirement {index}: λ"),
                    availability: availability(*state),
                    ..template.clone()
                });
            }
            let encoded = document.normalized_json()?;
            let decoded = AlignmentDocument::from_json(&encoded)?;
            prop_assert_eq!(decoded.normalized_json()?, encoded.clone());
            prop_assert_eq!(&decoded.assertions[0].source_ids, &["requirement-a"]);
            prop_assert_eq!(&decoded.assertions[0].target_ids, &["requirement-b"]);
            prop_assert_eq!(decoded.editions[0].effective_at, None);
            prop_assert_eq!(decoded.editions[0].known_at, u64::from(time));
            for (index, state) in states.iter().enumerate() {
                let id = format!("generated-{index:02}");
                let record = decoded.requirements.iter().find(|r| r.id == id).unwrap();
                prop_assert_eq!(record.availability, availability(*state));
            }
            document.frameworks.reverse();
            document.sources.reverse();
            document.editions.reverse();
            document.requirements.reverse();
            document.evidence.reverse();
            document.assertions[0].evidence_sets[0].reverse();
            prop_assert_eq!(document.normalized_json()?, encoded);
            Ok(())
        },
    );
}

type Edge = (u16, u16, u8);

fn generated_graph(nodes: usize, edges: &[Edge]) -> AlignmentDocument {
    let (mut document, _) = support::fixture();
    let template = document.requirements[0].clone();
    document.requirements = (0..nodes)
        .map(|index| Requirement {
            id: format!("node-{index}"),
            ..template.clone()
        })
        .collect();
    document.evidence.clear();
    let template = document.assertions[0].clone();
    document.assertions = edges
        .iter()
        .enumerate()
        .map(|(index, (left, right, relation))| Assertion {
            id: format!("edge-{index:02}"),
            source_ids: node_ids(nodes, *left),
            target_ids: node_ids(nodes, *right),
            relation: match relation {
                0 => Relation::Full,
                1 => Relation::Partial,
                2 => Relation::Related,
                _ => Relation::Contradicts,
            },
            evidence_sets: vec![],
            ..template.clone()
        })
        .collect();
    document
}

fn node_ids(nodes: usize, mask: u16) -> Vec<String> {
    (0..nodes)
        .filter(|index| mask & (1 << index) != 0)
        .map(|index| format!("node-{index}"))
        .collect()
}

fn closure(edges: &[Edge], seeds: u16, reverse: bool) -> u16 {
    // Independent small-set oracle: repeatedly apply every selected implication.
    // It shares no queue, index, depth accounting or document traversal code.
    let mut known = seeds;
    loop {
        let previous = known;
        for &(left, right, relation) in edges {
            let (premises, conclusions) = if reverse {
                (right, left)
            } else {
                (left, right)
            };
            if relation < 2 && known & premises == premises {
                known |= conclusions;
            }
        }
        if known == previous {
            return known;
        }
    }
}

#[test]
fn generated_hypergraphs_match_independent_fixed_point_in_both_directions() {
    let strategy = (2usize..9).prop_flat_map(|nodes| {
        let mask = (1u16 << nodes) - 1;
        (
            Just(nodes),
            proptest::collection::vec((1u16..mask, 1u16..=mask, 0u8..4), 0..16),
            1u16..=mask,
        )
            .prop_map(move |(nodes, edges, seeds)| {
                let edges = edges
                    .into_iter()
                    .map(|(left, right, relation)| {
                        let disjoint = right & !left & mask;
                        let right = if disjoint == 0 {
                            1u16 << ((!left & mask).trailing_zeros())
                        } else {
                            disjoint
                        };
                        (left, right, relation)
                    })
                    .collect::<Vec<_>>();
                (nodes, edges, seeds)
            })
    });
    check("hypergraph", strategy, |(nodes, edges, seed_mask)| {
        let mut document = generated_graph(nodes, &edges);
        let seeds = node_ids(nodes, seed_mask);
        let borrowed: Vec<_> = seeds.iter().map(String::as_str).collect();
        for (reverse, direction) in [(false, Direction::Forward), (true, Direction::Reverse)] {
            let expected = closure(&edges, seed_mask, reverse);
            let result = traverse(
                &document,
                &borrowed,
                &[Relation::Full, Relation::Partial],
                direction,
                TraversalLimits::default(),
            )?;
            prop_assert_eq!(&result.requirement_ids, &node_ids(nodes, expected));
            let activated: Vec<_> = edges
                .iter()
                .enumerate()
                .filter(|(_, (left, right, relation))| {
                    let premises = if reverse { *right } else { *left };
                    *relation < 2 && expected & premises == premises
                })
                .map(|(index, _)| format!("edge-{index:02}"))
                .collect();
            prop_assert_eq!(&result.assertion_ids, &activated);
            document.requirements.reverse();
            document.assertions.reverse();
            prop_assert_eq!(
                traverse(
                    &document,
                    &borrowed,
                    &[Relation::Full, Relation::Partial],
                    direction,
                    TraversalLimits::default(),
                )?,
                result
            );
        }
        Ok(())
    });
}

#[test]
fn generated_coverage_matches_an_independent_inventory_partition() {
    check(
        "coverage",
        (proptest::collection::vec(0u8..6, 0..32), any::<bool>()),
        |(states, retain_mapped)| {
            let (mut document, texts) = support::fixture();
            let template = document.requirements[1].clone();
            if !retain_mapped {
                document.assertions.clear();
                document
                    .evidence
                    .retain(|e| e.requirement_id != "requirement-b");
                document.requirements.retain(|r| r.id != "requirement-b");
            }
            let mut expected: [Vec<String>; 6] = Default::default();
            for (index, state) in states.iter().enumerate() {
                let id = format!("inventory-{index:02}");
                expected[usize::from(*state)].push(id.clone());
                let (applicability, availability) = match state {
                    0 => (Applicability::Applicable, Availability::Present),
                    1 => (Applicability::NotApplicable, Availability::Present),
                    2 => (Applicability::Applicable, Availability::Missing),
                    3 => (Applicability::Applicable, Availability::Unknown),
                    4 => (Applicability::Applicable, Availability::Negative),
                    _ => (Applicability::Unknown, Availability::Present),
                };
                document.requirements.push(Requirement {
                    id,
                    applicability,
                    availability,
                    ..template.clone()
                });
            }
            let result = coverage(
                &document,
                &support::reviewed(&document, &texts),
                "edition-a",
                "edition-b",
            )?;
            let mapped = usize::from(retain_mapped);
            let eligible = mapped + expected[0].len();
            prop_assert_eq!(result.target_inventory, mapped + states.len());
            prop_assert_eq!(result.eligible, eligible);
            prop_assert_eq!(&result.unmatched, &expected[0]);
            prop_assert_eq!(&result.inapplicable, &expected[1]);
            prop_assert_eq!(&result.missing, &expected[2]);
            prop_assert_eq!(&result.negative, &expected[4]);
            let mut unknown = expected[3].clone();
            unknown.extend(expected[5].clone());
            unknown.sort();
            prop_assert_eq!(&result.unknown, &unknown);
            prop_assert_eq!(result.full.len(), mapped);
            prop_assert!(result.partial.is_empty() && result.unresolved.is_empty());
            prop_assert_eq!(
                result.full_fraction,
                (eligible > 0).then_some(Ratio {
                    numerator: mapped,
                    denominator: eligible
                })
            );
            Ok(())
        },
    );
}

#[test]
fn generated_method_changes_withdraw_and_restore_without_rewriting_history() {
    check("replay", any::<u32>(), |revision| {
        let (document, texts) = support::fixture();
        let frozen = document.normalized_json()?;
        let history = support::history(&document, &texts, "map-a-b");
        let prior_records = serde_json::to_string(&history).unwrap();
        let mut changed = document.clone();
        changed.assertions[0].method_revision = format!("changed.v{revision}");
        let replay = history.replay(&changed, &support::context(&texts))?;
        prop_assert_eq!(replay.latest().state(), DecisionState::Withdrawn);
        prop_assert_eq!(replay.records().len(), history.records().len() + 1);
        prop_assert_eq!(replay.replay(&changed, &support::context(&texts))?, replay);
        prop_assert_eq!(serde_json::to_string(&history).unwrap(), prior_records);
        let restored = AlignmentDocument::from_json(&frozen)?;
        let selection = ReviewedSelection::from_histories(
            &restored,
            &support::context(&texts),
            &support::reviewers(&restored),
            &[history],
        )?;
        let result = coverage(&restored, &selection, "edition-a", "edition-b")?;
        prop_assert_eq!(result.full, vec!["requirement-b".to_string()]);
        prop_assert_eq!(restored.normalized_json()?, frozen);
        Ok(())
    });
}

#[test]
fn invalid_metamorphic_relations_have_observed_negative_controls() {
    let edges = [(0b011, 0b100, 0)];
    let document = generated_graph(3, &edges);
    let run = |seeds: &[&str]| {
        traverse(
            &document,
            seeds,
            &[Relation::Full],
            Direction::Forward,
            TraversalLimits::default(),
        )
        .unwrap()
        .requirement_ids
    };
    assert_eq!(run(&["node-0"]), ["node-0"]);
    assert_ne!(run(&["node-0"]), run(&["node-0", "node-1"]));
    let (document, _) = support::fixture();
    let mut reversed = document.clone();
    let assertion = &mut reversed.assertions[0];
    std::mem::swap(&mut assertion.source_ids, &mut assertion.target_ids);
    assert_ne!(
        document.normalized_json().unwrap(),
        reversed.normalized_json().unwrap()
    );
}
