mod support;

use align::contracts::{Applicability, Availability, SourceRights};
use align::retrieval::*;
use std::sync::atomic::AtomicBool;

fn request() -> RetrievalRequest {
    RetrievalRequest {
        target_edition_id: "edition-b".into(),
        query: "Evaluate context.".into(),
        top_k: 5,
        method: RetrievalMethod::Exact,
    }
}

fn stop() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn exact_retrieval_returns_evidence_bound_proposals_without_changing_assertions() {
    let (document, texts) = support::fixture();
    let before = document.clone();
    let result = retrieve(
        &document,
        &support::context(&texts),
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(result.inventory, 1);
    assert_eq!(result.eligible, 1);
    assert_eq!(result.candidates.len(), 1);
    assert_eq!(result.candidates[0].requirement_id, "requirement-b");
    assert_eq!(result.candidates[0].evidence_ids, ["evidence-b"]);
    assert_eq!(result.candidates[0].score, "1");
    assert_eq!(document, before);
}

#[test]
fn source_bytes_and_revision_are_verified_before_retrieval() {
    let (document, texts) = support::fixture();
    let result = retrieve(
        &document,
        &support::context(&texts),
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(result.candidates.len(), 1);

    let mut altered_texts = texts.clone();
    altered_texts
        .get_mut("source-b")
        .unwrap()
        .replace_range(..1, "e");
    assert_eq!(altered_texts["source-b"].len(), texts["source-b"].len());
    assert_ne!(altered_texts["source-b"], texts["source-b"]);
    assert_eq!(
        retrieve(
            &document,
            &support::context(&altered_texts),
            &request(),
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "retrieval_source_mismatch"
    );

    let mut altered_revision = support::context(&texts);
    altered_revision
        .sources
        .get_mut("source-b")
        .unwrap()
        .revision = "source.v2";
    assert_eq!(
        retrieve(
            &document,
            &altered_revision,
            &request(),
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "retrieval_source_mismatch"
    );
}

#[test]
fn exact_evidence_span_digest_is_verified_before_retrieval() {
    let (mut document, texts) = support::fixture();
    let context = support::context(&texts);
    let result = retrieve(
        &document,
        &context,
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(result.candidates.len(), 1);

    let span = document
        .evidence
        .iter_mut()
        .find(|span| span.id == "evidence-b")
        .unwrap();
    let altered_digest = align::contracts::source_digest(b"Different evidence.");
    assert_ne!(span.span_sha256, altered_digest);
    span.span_sha256 = altered_digest;
    document.validate().unwrap();
    assert_eq!(
        retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "retrieval_span_mismatch"
    );
}

#[test]
fn ties_and_input_permutations_have_stable_order_and_identity() {
    let (mut document, texts) = support::fixture();
    let mut requirement = document.requirements[1].clone();
    requirement.id = "requirement-b-z".into();
    let mut span = document.evidence[1].clone();
    span.id = "evidence-b-z".into();
    span.requirement_id = requirement.id.clone();
    document.requirements.push(requirement);
    document.evidence.push(span);
    let first = retrieve(
        &document,
        &support::context(&texts),
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        first
            .candidates
            .iter()
            .map(|c| c.requirement_id.as_str())
            .collect::<Vec<_>>(),
        ["requirement-b", "requirement-b-z"]
    );
    document.requirements.reverse();
    document.evidence.reverse();
    document.sources.reverse();
    assert_eq!(
        retrieve(
            &document,
            &support::context(&texts),
            &request(),
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap(),
        first
    );
    let one = retrieve(
        &document,
        &support::context(&texts),
        &RetrievalRequest {
            top_k: 1,
            ..request()
        },
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(one.candidates.len(), 1);
    assert_eq!(one.candidates[0].requirement_id, "requirement-b");
}

#[test]
fn missing_and_negative_are_reported_in_the_denominator() {
    let (mut document, texts) = support::fixture();
    document.assertions.clear();
    document
        .evidence
        .retain(|e| e.requirement_id != "requirement-b");
    let missing = retrieve(
        &document,
        &support::context(&texts),
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        (
            missing.inventory,
            missing.eligible,
            missing.missing_evidence
        ),
        (1, 0, 1)
    );
    document.requirements[1].availability = Availability::Negative;
    let negative = retrieve(
        &document,
        &support::context(&texts),
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        (
            negative.inventory,
            negative.unavailable_or_inapplicable,
            negative.missing_evidence
        ),
        (1, 1, 0)
    );
    assert!(negative.candidates.is_empty());
}

#[test]
fn cached_candidates_cannot_survive_source_withdrawal_or_rights_revocation() {
    let (mut document, texts) = support::fixture();
    let mut cache = RetrievalCache::default();
    let context = support::context(&texts);
    let first = cache
        .retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &stop(),
        )
        .unwrap();
    assert_eq!(
        cache
            .retrieve(
                &document,
                &context,
                &request(),
                RetrievalLimits::default(),
                &stop()
            )
            .unwrap(),
        first
    );
    let mut withdrawn = support::context(&texts);
    withdrawn.sources.remove("source-b");
    assert_eq!(
        cache
            .retrieve(
                &document,
                &withdrawn,
                &request(),
                RetrievalLimits::default(),
                &stop()
            )
            .unwrap_err()
            .code(),
        "retrieval_source_unavailable"
    );
    document.sources[1].rights = SourceRights::Restricted;
    let mut restricted = support::context(&texts);
    restricted.sources.get_mut("source-b").unwrap().rights = SourceRights::Restricted;
    assert_eq!(
        cache
            .retrieve(
                &document,
                &restricted,
                &request(),
                RetrievalLimits::default(),
                &stop()
            )
            .unwrap_err()
            .code(),
        "retrieval_rights_unavailable"
    );
    cache.clear();
}

#[test]
fn cache_rebuild_matches_full_retrieval_after_applicability_change() {
    let (mut document, texts) = support::fixture();
    let context = support::context(&texts);
    let mut cache = RetrievalCache::default();
    cache
        .retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &stop(),
        )
        .unwrap();
    document.requirements[1].applicability = Applicability::Unknown;
    let cached = cache
        .retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &stop(),
        )
        .unwrap();
    let full = retrieve(
        &document,
        &context,
        &request(),
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(cached, full);
    assert!(cached.candidates.is_empty());
}

#[test]
fn malformed_budget_query_and_cancelled_work_do_not_return_partial_candidates() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    assert_eq!(
        retrieve(
            &document,
            &context,
            &RetrievalRequest {
                top_k: 0,
                ..request()
            },
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "invalid_top_k"
    );
    assert_eq!(
        retrieve(
            &document,
            &context,
            &RetrievalRequest {
                query: " ".into(),
                ..request()
            },
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "invalid_retrieval_query"
    );
    assert_eq!(
        retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits {
                max_work: 1,
                ..RetrievalLimits::default()
            },
            &stop()
        )
        .unwrap_err()
        .code(),
        "retrieval_work_limit"
    );
    assert_eq!(
        retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err()
        .code(),
        "retrieval_cancelled"
    );
}

#[cfg(not(feature = "semantic"))]
#[test]
fn selected_bm25_without_backend_is_explicit_while_exact_still_works() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    assert_eq!(
        retrieve(
            &document,
            &context,
            &RetrievalRequest {
                method: RetrievalMethod::Bm25,
                ..request()
            },
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "optional_backend_unavailable"
    );
    assert_eq!(
        retrieve(
            &document,
            &context,
            &request(),
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap()
        .candidates
        .len(),
        1
    );
}

#[cfg(feature = "semantic")]
#[test]
fn actual_bm25_finds_casefolded_evidence_and_keeps_no_overlap_empty() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let query = RetrievalRequest {
        method: RetrievalMethod::Bm25,
        query: "EVALUATE".into(),
        ..request()
    };
    let first = retrieve(
        &document,
        &context,
        &query,
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(first.candidates.len(), 1);
    assert_eq!(first.candidates[0].requirement_id, "requirement-b");
    assert_eq!(
        retrieve(
            &document,
            &context,
            &query,
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap(),
        first
    );
    let unrelated = RetrievalRequest {
        query: "zebra".into(),
        ..query
    };
    assert!(
        retrieve(
            &document,
            &context,
            &unrelated,
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap()
        .candidates
        .is_empty()
    );
}

#[cfg(feature = "semantic")]
#[test]
fn actual_bm25_ranks_multiple_verified_records_with_stable_top_k() {
    use align::contracts::source_digest;

    let (mut document, mut texts) = support::fixture();
    document.assertions.clear();
    let excerpts = [
        ("requirement-b", "assess kidney function"),
        ("requirement-b-family", "assess family context"),
        ("requirement-b-equipment", "inspect equipment"),
    ];
    let text = excerpts
        .iter()
        .map(|(_, t)| *t)
        .collect::<Vec<_>>()
        .join("\n");
    let digest = source_digest(text.as_bytes());
    let source = document
        .sources
        .iter_mut()
        .find(|s| s.id == "source-b")
        .unwrap();
    source.byte_len = text.len() as u64;
    source.sha256 = digest.clone();
    let requirement = document.requirements[1].clone();
    let evidence = document.evidence[1].clone();
    document
        .requirements
        .retain(|r| r.edition_id != "edition-b");
    document.evidence.retain(|e| e.edition_id != "edition-b");
    let mut offset = 0;
    for (id, excerpt) in excerpts {
        let mut item = requirement.clone();
        item.id = id.into();
        document.requirements.push(item);
        let mut span = evidence.clone();
        span.id = format!("evidence-{id}");
        span.requirement_id = id.into();
        span.start = offset;
        span.end = offset + excerpt.len() as u64;
        span.source_sha256 = digest.clone();
        span.span_sha256 = source_digest(excerpt.as_bytes());
        offset = span.end + 1;
        document.evidence.push(span);
    }
    texts.insert("source-b".into(), text);
    let context = support::context(&texts);
    let query = RetrievalRequest {
        method: RetrievalMethod::Bm25,
        query: "assess kidney".into(),
        ..request()
    };
    let first = retrieve(
        &document,
        &context,
        &query,
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(first.inventory, 3);
    assert_eq!(
        first
            .candidates
            .iter()
            .map(|c| c.requirement_id.as_str())
            .collect::<Vec<_>>(),
        ["requirement-b", "requirement-b-family"]
    );
    assert_eq!(first.candidates[0].evidence_ids, ["evidence-requirement-b"]);
    assert!(
        first.candidates[0].score.parse::<f64>().unwrap()
            > first.candidates[1].score.parse::<f64>().unwrap()
    );
    document.requirements.reverse();
    document.evidence.reverse();
    assert_eq!(
        retrieve(
            &document,
            &context,
            &query,
            RetrievalLimits::default(),
            &stop()
        )
        .unwrap(),
        first
    );
    let one = retrieve(
        &document,
        &context,
        &RetrievalRequest { top_k: 1, ..query },
        RetrievalLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(one.candidates, first.candidates[..1]);
}
