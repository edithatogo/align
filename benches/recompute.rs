//! Predeclared bounded correctness workload, not a cross-library speed claim.
#[path = "../tests/support/mod.rs"]
mod support;
use align::contracts::{AlignmentDocument, Assertion, Relation, Requirement};
use align::graph::{Direction, TraversalLimits, traverse};
use std::time::{Duration, Instant};

fn fixture(kind: &str, n: usize) -> AlignmentDocument {
    let (mut doc, _) = support::fixture();
    let r = doc.requirements[0].clone();
    let a = doc.assertions[0].clone();
    doc.requirements = (0..n)
        .map(|i| Requirement {
            id: format!("n{i:04}"),
            ..r.clone()
        })
        .collect();
    doc.evidence.clear();
    doc.assertions.clear();
    for i in 0..n {
        for j in 0..n {
            let included = match kind {
                "sparse" => j == i + 1,
                "cyclic" => j == (i + 1) % n,
                "dense" => i != j,
                _ => unreachable!(),
            };
            if included {
                doc.assertions.push(Assertion {
                    id: format!("e{i:04}-{j:04}"),
                    source_ids: vec![format!("n{i:04}")],
                    target_ids: vec![format!("n{j:04}")],
                    evidence_sets: vec![],
                    ..a.clone()
                });
            }
        }
    }
    doc
}
fn main() {
    let limits = TraversalLimits {
        max_work: 100_000,
        max_requirements: 512,
        max_depth: 512,
    };
    for (kind, n) in [("sparse", 256), ("cyclic", 256), ("dense", 32)] {
        let doc = fixture(kind, n);
        let oracle = traverse(
            &doc,
            &["n0000"],
            &[Relation::Full],
            Direction::Forward,
            limits,
        )
        .unwrap();
        assert_eq!(oracle.requirement_ids.len(), n);
        let mut micros = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            assert_eq!(
                traverse(
                    &doc,
                    &["n0000"],
                    &[Relation::Full],
                    Direction::Forward,
                    limits
                )
                .unwrap(),
                oracle
            );
            let elapsed = start.elapsed();
            assert!(
                elapsed < Duration::from_secs(2),
                "declared two-second workload budget exceeded"
            );
            micros.push(elapsed.as_micros());
        }
        micros.sort();
        println!(
            "{}",
            serde_json::json!({"workload":kind,"fixture_sha256":doc.digest().unwrap(),"nodes":n,"assertions":doc.assertions.len(),"repetitions":20,"warmup":1,"median_microseconds":micros[10],"max_microseconds":micros[19],"max_work":100000,"max_requirements":512,"max_depth":512,"wall_budget_seconds_per_iteration":2})
        );
    }
}
