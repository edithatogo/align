mod support;
use align::composition::*;

fn premise(id: &str) -> Premise {
    Premise {
        requirement_id: id.into(),
        responsibility: "assessor".into(),
        authority: "documentary".into(),
    }
}

#[test]
fn exhaustive_conjunction_and_disjunction_preserve_four_values() {
    let (document, _) = support::fixture();
    use Truth::*;
    let values = [Unknown, Supported, Refuted, Contradictory];
    // Independently specified truth tables: rows/columns U, S, R, C.
    let and = [
        [Unknown, Unknown, Refuted, Refuted],
        [Unknown, Supported, Refuted, Contradictory],
        [Refuted, Refuted, Refuted, Refuted],
        [Refuted, Contradictory, Refuted, Contradictory],
    ];
    let or = [
        [Unknown, Supported, Unknown, Supported],
        [Supported, Supported, Supported, Supported],
        [Unknown, Supported, Refuted, Contradictory],
        [Supported, Supported, Contradictory, Contradictory],
    ];
    let a = premise("requirement-a");
    let b = premise("requirement-b");
    for (i, left) in values.iter().enumerate() {
        for (j, right) in values.iter().enumerate() {
            let observations = [
                Observation {
                    premise: a.clone(),
                    truth: *left,
                },
                Observation {
                    premise: b.clone(),
                    truth: *right,
                },
            ];
            for (alternatives, expected) in [
                (vec![vec![a.clone(), b.clone()]], and[i][j]),
                (vec![vec![a.clone()], vec![b.clone()]], or[i][j]),
            ] {
                let compound = Compound {
                    id: "compound".into(),
                    alternatives,
                };
                let explanation = evaluate(&document, &compound, &observations, 512, None).unwrap();
                assert_eq!(
                    explanation.truth,
                    Some(expected),
                    "left={left:?} right={right:?}"
                );
                if expected == Contradictory {
                    assert_eq!(explanation.outcome, Outcome::Unknown);
                }
                assert_eq!(explanation.work, 2);
            }
        }
    }
}

#[test]
fn authority_and_responsibility_are_not_inferred_from_requirement_match() {
    let (document, _) = support::fixture();
    let required = premise("requirement-a");
    let compound = Compound {
        id: "compound".into(),
        alternatives: vec![vec![required.clone()]],
    };
    for field in ["authority", "responsibility"] {
        let mut wrong = required.clone();
        if field == "authority" {
            wrong.authority = "institutional".into();
        } else {
            wrong.responsibility = "observer".into();
        }
        let result = evaluate(
            &document,
            &compound,
            &[Observation {
                premise: wrong,
                truth: Truth::Supported,
            }],
            512,
            None,
        )
        .unwrap();
        assert_eq!(result.outcome, Outcome::Unknown);
        assert_eq!(result.missing, vec![required.clone()]);
        assert!(result.witness.is_empty());
    }
}

#[test]
fn witness_is_smallest_supplied_complete_alternative_and_permutation_stable() {
    let (document, _) = support::fixture();
    let a = premise("requirement-a");
    let b = premise("requirement-b");
    let facts = [
        Observation {
            premise: a.clone(),
            truth: Truth::Supported,
        },
        Observation {
            premise: b.clone(),
            truth: Truth::Supported,
        },
    ];
    let mut compound = Compound {
        id: "compound".into(),
        alternatives: vec![vec![b.clone(), a.clone()], vec![b.clone()], vec![a.clone()]],
    };
    let first = evaluate(&document, &compound, &facts, 512, None).unwrap();
    assert_eq!(first.witness, vec![a]);
    compound.alternatives.reverse();
    compound.alternatives[2].reverse();
    assert_eq!(
        first,
        evaluate(&document, &compound, &facts, 512, None).unwrap()
    );
}

#[test]
fn malformed_or_duplicate_premises_and_observations_fail_explicitly() {
    let (document, _) = support::fixture();
    let a = premise("requirement-a");
    for alternatives in [
        vec![],
        vec![vec![]],
        vec![vec![a.clone(), a.clone()]],
        vec![vec![a.clone()], vec![a.clone()]],
        vec![vec![premise("missing")]],
    ] {
        assert!(
            evaluate(
                &document,
                &Compound {
                    id: "compound".into(),
                    alternatives
                },
                &[],
                512,
                None
            )
            .is_err()
        );
    }
    let fact = Observation {
        premise: a.clone(),
        truth: Truth::Supported,
    };
    assert_eq!(
        evaluate(
            &document,
            &Compound {
                id: "compound".into(),
                alternatives: vec![vec![a]]
            },
            &[fact.clone(), fact],
            512,
            None
        )
        .unwrap_err()
        .code(),
        "duplicate_observation"
    );
}
