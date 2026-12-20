#![allow(dead_code)]

use align::contracts::*;
use align::evidence::*;
use std::collections::{BTreeMap, BTreeSet};

pub fn fixture() -> (AlignmentDocument, BTreeMap<String, String>) {
    let texts = BTreeMap::from([
        ("source-a".into(), "Assess context.".into()),
        ("source-b".into(), "Evaluate context.".into()),
    ]);
    let mut document = AlignmentDocument {
        schema_version: SCHEMA_VERSION,
        frameworks: vec![],
        editions: vec![],
        sources: vec![],
        requirements: vec![],
        evidence: vec![],
        assertions: vec![Assertion {
            id: "map-a-b".into(),
            source_ids: vec!["requirement-a".into()],
            target_ids: vec!["requirement-b".into()],
            relation: Relation::Full,
            applicability: Applicability::Applicable,
            confidence: None,
            uncertain: false,
            evidence_sets: vec![vec!["evidence-a".into(), "evidence-b".into()]],
            method_revision: "manual.v1".into(),
            configuration_sha256: source_digest(b"synthetic-config-v1"),
            model_revision: None,
        }],
    };
    for suffix in ["a", "b"] {
        let source_id = format!("source-{suffix}");
        let text: &String = &texts[&source_id];
        let digest = source_digest(text.as_bytes());
        document.frameworks.push(Framework {
            id: format!("framework-{suffix}"),
            label: format!("Synthetic framework {suffix}"),
        });
        document.editions.push(Edition {
            id: format!("edition-{suffix}"),
            framework_id: format!("framework-{suffix}"),
            revision: "edition.v1".into(),
            source_id: source_id.clone(),
            effective_at: Some(1_700_000_000),
            known_at: 1_700_000_001,
        });
        document.sources.push(SourceMetadata {
            id: source_id.clone(),
            revision: "source.v1".into(),
            sha256: digest.clone(),
            byte_len: text.len() as u64,
            rights: SourceRights::Synthetic,
        });
        document.requirements.push(Requirement {
            id: format!("requirement-{suffix}"),
            edition_id: format!("edition-{suffix}"),
            label: format!("Synthetic requirement {suffix}"),
            applicability: Applicability::Applicable,
            availability: Availability::Present,
        });
        document.evidence.push(EvidenceSpan {
            id: format!("evidence-{suffix}"),
            requirement_id: format!("requirement-{suffix}"),
            edition_id: format!("edition-{suffix}"),
            source_id,
            source_sha256: digest.clone(),
            start: 0,
            end: text.len() as u64,
            span_sha256: digest,
        });
    }
    (document, texts)
}

pub fn context(texts: &BTreeMap<String, String>) -> EvidenceContext<'_> {
    EvidenceContext {
        sources: texts
            .iter()
            .map(|(id, text)| {
                (
                    id.clone(),
                    SourceMaterial {
                        text,
                        revision: "source.v1",
                        rights: SourceRights::Synthetic,
                    },
                )
            })
            .collect(),
        ..EvidenceContext::default()
    }
}

pub fn reviewers(document: &AlignmentDocument) -> TrustedReviewers {
    let mut registry = TrustedReviewers::new();
    registry
        .register(
            "reviewer",
            document
                .editions
                .iter()
                .map(|edition| edition.id.clone())
                .collect::<BTreeSet<_>>(),
        )
        .unwrap();
    registry
}

pub fn history(
    document: &AlignmentDocument,
    texts: &BTreeMap<String, String>,
    id: &str,
) -> DecisionHistory {
    DecisionHistory::propose(document, id)
        .unwrap()
        .review(
            document,
            &context(texts),
            &reviewers(document),
            "reviewer",
            vec!["synthetic-review-receipt".into()],
        )
        .unwrap()
}

pub fn reviewed(
    document: &AlignmentDocument,
    texts: &BTreeMap<String, String>,
) -> ReviewedSelection {
    let histories = document
        .assertions
        .iter()
        .map(|item| history(document, texts, &item.id))
        .collect::<Vec<_>>();
    ReviewedSelection::from_histories(document, &context(texts), &reviewers(document), &histories)
        .unwrap()
}
