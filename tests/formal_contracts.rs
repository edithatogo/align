mod support;
use align::composition::*;
use std::time::{Duration, Instant};

fn input() -> (Compound, Vec<Observation>) {
    let premises: Vec<_> = ["requirement-a", "requirement-b"]
        .iter()
        .map(|id| Premise {
            requirement_id: (*id).into(),
            responsibility: "assessor".into(),
            authority: "documentary".into(),
        })
        .collect();
    let observations = premises
        .iter()
        .map(|p| Observation {
            premise: p.clone(),
            truth: Truth::Supported,
        })
        .collect();
    (
        Compound {
            id: "compound".into(),
            alternatives: vec![premises],
        },
        observations,
    )
}

#[test]
fn deadline_and_budget_never_return_partial_success() {
    let (document, _) = support::fixture();
    let (compound, facts) = input();
    let timeout = evaluate(
        &document,
        &compound,
        &facts,
        512,
        Some(Instant::now() - Duration::from_secs(1)),
    )
    .unwrap();
    assert_eq!(timeout.outcome, Outcome::Timeout);
    assert_eq!(timeout.truth, None);
    assert_eq!(timeout.work, 0);
    assert!(timeout.witness.is_empty());
    let exhausted = evaluate(&document, &compound, &facts, 1, None).unwrap();
    assert_eq!(exhausted.outcome, Outcome::ResourceExhausted);
    assert_eq!(exhausted.truth, None);
    assert_eq!(exhausted.work, 1);
    assert_eq!(
        evaluate(&document, &compound, &facts, 512, None)
            .unwrap()
            .outcome,
        Outcome::Satisfied
    );
}

#[test]
fn missing_refuted_and_contradictory_premises_are_distinct() {
    let (document, _) = support::fixture();
    let (compound, mut facts) = input();
    assert_eq!(
        evaluate(&document, &compound, &facts[..1], 512, None)
            .unwrap()
            .outcome,
        Outcome::Unknown
    );
    facts[1].truth = Truth::Refuted;
    assert_eq!(
        evaluate(&document, &compound, &facts, 512, None)
            .unwrap()
            .outcome,
        Outcome::Unsatisfied
    );
    facts[1].truth = Truth::Contradictory;
    let result = evaluate(&document, &compound, &facts, 512, None).unwrap();
    assert_eq!(result.outcome, Outcome::Unknown);
    assert_eq!(result.contradictions, vec![facts[1].premise.clone()]);
    assert!(result.witness.is_empty());
}

#[test]
fn callers_cannot_expand_the_fixed_problem_ceiling() {
    let (document, _) = support::fixture();
    let (mut compound, facts) = input();
    assert!(evaluate(&document, &compound, &facts, 513, None).is_err());
    compound.alternatives = vec![compound.alternatives[0].clone(); 65];
    assert_eq!(
        evaluate(&document, &compound, &facts, 512, None)
            .unwrap_err()
            .code(),
        "composition_limit"
    );
}
