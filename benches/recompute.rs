//! Predeclared bounded correctness workload, not a cross-library speed claim.
#[path = "../tests/support/mod.rs"]
mod support;
use align::contracts::{AlignmentDocument, Assertion, Relation, Requirement};
use align::graph::{Direction, TraversalLimits, traverse};
use align::lineage::recompute;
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
    for n in [1, 16, 64] {
        let (mut doc, texts) = support::fixture();
        let template = doc.assertions[0].clone();
        doc.assertions = (0..n)
            .map(|i| Assertion {
                id: format!("map-{i:04}"),
                ..template.clone()
            })
            .collect();
        let context = support::context(&texts);
        let reviewers = support::reviewers(&doc);
        let histories = doc
            .assertions
            .iter()
            .map(|a| support::history(&doc, &texts, &a.id))
            .collect::<Vec<_>>();
        let oracle = recompute(&doc, &context, &reviewers, &histories, None).unwrap();
        let expected_ids = oracle.reviewed.checked_ids_for(&doc).unwrap();
        for cached in [false, true] {
            let cache = cached.then_some(&oracle.cache);
            let warmup = recompute(&doc, &context, &reviewers, &histories, cache).unwrap();
            assert_eq!(warmup.histories, oracle.histories);
            let mut micros = Vec::new();
            for _ in 0..20 {
                let start = Instant::now();
                let result = recompute(&doc, &context, &reviewers, &histories, cache).unwrap();
                let elapsed = start.elapsed();
                assert_eq!(result.histories, oracle.histories);
                assert_eq!(result.reviewed.checked_ids_for(&doc).unwrap(), expected_ids);
                assert_eq!(
                    (result.reused, result.replayed),
                    if cached { (n, 0) } else { (0, n) }
                );
                assert!(
                    elapsed < Duration::from_secs(2),
                    "declared replay workload budget exceeded"
                );
                micros.push(elapsed.as_micros());
            }
            micros.sort();
            println!(
                "{}",
                serde_json::json!({
                    "workload": "lineage-replay", "assertions": n,
                    "fixture_sha256": doc.digest().unwrap(),
                    "mode": if cached { "warm-content-cache" } else { "full-replay" },
                    "repetitions": 20, "warmup": 1, "median_microseconds": micros[10],
                    "max_microseconds": micros[19], "wall_budget_seconds_per_iteration": 2,
                    "authority_checks": "current context on every iteration",
                    "runtime_instrumentation": "none"
                })
            );
        }
    }
}
