//! A complete public synthetic example with no external runtime or live service.
use align::contracts::{AlignmentDocument, SourceRights, source_digest};
use align::evidence::{
    DecisionHistory, EvidenceContext, ReviewedSelection, SourceMaterial, TrustedReviewers, assess,
};
use std::collections::{BTreeMap, BTreeSet};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = "Assess context.";
    let b = "Evaluate context.";
    let a_digest = source_digest(a.as_bytes());
    let b_digest = source_digest(b.as_bytes());
    let input = serde_json::json!({
        "schema_version": 1,
        "frameworks": [
            {"id": "framework-a", "label": "Synthetic framework A"},
            {"id": "framework-b", "label": "Synthetic framework B"}
        ],
        "editions": [
            {"id": "edition-a", "framework_id": "framework-a", "revision": "edition.v1", "source_id": "source-a", "effective_at": null, "known_at": 0},
            {"id": "edition-b", "framework_id": "framework-b", "revision": "edition.v1", "source_id": "source-b", "effective_at": null, "known_at": 0}
        ],
        "sources": [
            {"id": "source-a", "revision": "source.v1", "sha256": a_digest, "byte_len": a.len(), "rights": "synthetic"},
            {"id": "source-b", "revision": "source.v1", "sha256": b_digest, "byte_len": b.len(), "rights": "synthetic"}
        ],
        "requirements": [
            {"id": "requirement-a", "edition_id": "edition-a", "label": "Context assessment", "applicability": "applicable", "availability": "present"},
            {"id": "requirement-b", "edition_id": "edition-b", "label": "Context evaluation", "applicability": "applicable", "availability": "present"}
        ],
        "evidence": [
            {"id": "span-a", "requirement_id": "requirement-a", "edition_id": "edition-a", "source_id": "source-a", "source_sha256": a_digest, "start": 0, "end": a.len(), "span_sha256": a_digest},
            {"id": "span-b", "requirement_id": "requirement-b", "edition_id": "edition-b", "source_id": "source-b", "source_sha256": b_digest, "start": 0, "end": b.len(), "span_sha256": b_digest}
        ],
        "assertions": [{
            "id": "documentary-map", "source_ids": ["requirement-a"], "target_ids": ["requirement-b"],
            "relation": "partial", "applicability": "applicable", "confidence": null, "uncertain": false,
            "evidence_sets": [["span-a", "span-b"]], "method_revision": "manual.v1",
            "configuration_sha256": source_digest(b"synthetic-example-config"), "model_revision": null
        }]
    });
    let document = AlignmentDocument::from_json(&input.to_string())?;
    let context = EvidenceContext {
        sources: BTreeMap::from([
            (
                "source-a".into(),
                SourceMaterial {
                    text: a,
                    revision: "source.v1",
                    rights: SourceRights::Synthetic,
                },
            ),
            (
                "source-b".into(),
                SourceMaterial {
                    text: b,
                    revision: "source.v1",
                    rights: SourceRights::Synthetic,
                },
            ),
        ]),
        ..EvidenceContext::default()
    };
    let proposal = DecisionHistory::propose(&document, "documentary-map")?;
    println!("Proposed state: {:?}", proposal.latest().state());
    println!(
        "Evidence assessment: {}",
        serde_json::to_string(&assess(&document, "documentary-map", &context)?)?
    );

    // The host must authenticate real reviewers outside the imported document.
    // This example has an explicitly synthetic reviewer and receipt.
    let mut reviewers = TrustedReviewers::new();
    reviewers.register(
        "synthetic-reviewer",
        BTreeSet::from(["edition-a".into(), "edition-b".into()]),
    )?;
    let history = proposal.review(
        &document,
        &context,
        &reviewers,
        "synthetic-reviewer",
        vec!["synthetic-review-receipt".into()],
    )?;
    let selected = ReviewedSelection::from_histories(
        &document,
        &context,
        &reviewers,
        std::slice::from_ref(&history),
    )?;
    println!(
        "Reviewed assertions: {:?}",
        selected.checked_ids_for(&document)?
    );
    println!(
        "Immutable decision history: {}",
        serde_json::to_string(&history)?
    );
    Ok(())
}
