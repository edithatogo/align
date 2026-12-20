//! Source-verified proposal retrieval with an exact offline baseline and optional BM25.
//!
//! Similarity is never a review decision. The optional index is reconstructed from
//! the current source snapshot; cached proposals are returned only after the same
//! source/edition/rights checks as an uncached call.

use crate::contracts::{
    AlignmentDocument, Applicability, Availability, ContractError, MAX_INPUT_BYTES, SourceRights,
    identifier, source_digest,
};
use crate::evidence::EvidenceContext;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

pub const MAX_RETRIEVAL_RECORDS: usize = 2_000;
const MAX_QUERY_BYTES: usize = 4_096;
const MAX_WORK: usize = 2_000_000;
const METHOD_EXACT: &str = "align.exact-evidence-text.v1";
const METHOD_BM25: &str = "purrdf-text.5.1.2.empty-lexicon.single-partition.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetrievalMethod {
    Exact,
    Bm25,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrievalRequest {
    pub target_edition_id: String,
    pub query: String,
    pub top_k: usize,
    pub method: RetrievalMethod,
}

#[derive(Debug, Clone, Copy)]
pub struct RetrievalLimits {
    pub max_records: usize,
    pub max_text_bytes: usize,
    pub max_query_bytes: usize,
    pub max_work: usize,
}

impl Default for RetrievalLimits {
    fn default() -> Self {
        Self {
            max_records: 1_000,
            max_text_bytes: 1024 * 1024,
            max_query_bytes: MAX_QUERY_BYTES,
            max_work: 1_000_000,
        }
    }
}

/// A score is method-specific text, not a probability, confidence or authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetrievalCandidate {
    pub requirement_id: String,
    pub rank: usize,
    pub score: String,
    pub evidence_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RetrievalResult {
    pub schema_version: u32,
    pub snapshot_sha256: String,
    pub document_sha256: String,
    pub query_sha256: String,
    pub method_revision: String,
    pub target_edition_id: String,
    pub inventory: usize,
    pub eligible: usize,
    pub missing_evidence: usize,
    pub unavailable_or_inapplicable: usize,
    pub candidates: Vec<RetrievalCandidate>,
}

struct CorpusEntry {
    id: String,
    text: String,
    evidence_ids: Vec<String>,
}

struct Prepared {
    entries: Vec<CorpusEntry>,
    result: RetrievalResult,
}

fn error(code: &'static str) -> ContractError {
    ContractError::new(code)
}

fn check_cancelled(cancelled: &AtomicBool) -> Result<(), ContractError> {
    if cancelled.load(Ordering::Relaxed) {
        Err(error("retrieval_cancelled"))
    } else {
        Ok(())
    }
}

fn prepare(
    document: &AlignmentDocument,
    context: &EvidenceContext<'_>,
    request: &RetrievalRequest,
    limits: RetrievalLimits,
    cancelled: &AtomicBool,
) -> Result<Prepared, ContractError> {
    check_cancelled(cancelled)?;
    if limits.max_records == 0
        || limits.max_records > MAX_RETRIEVAL_RECORDS
        || limits.max_text_bytes == 0
        || limits.max_text_bytes > MAX_INPUT_BYTES
        || limits.max_query_bytes == 0
        || limits.max_query_bytes > MAX_QUERY_BYTES
        || limits.max_work == 0
        || limits.max_work > MAX_WORK
    {
        return Err(error("invalid_retrieval_limits"));
    }
    if request.top_k == 0 || request.top_k > limits.max_records {
        return Err(error("invalid_top_k"));
    }
    if request.query.trim().is_empty() || request.query.len() > limits.max_query_bytes {
        return Err(error("invalid_retrieval_query"));
    }
    identifier(&request.target_edition_id)?;
    document.validate()?;
    let edition = document
        .editions
        .iter()
        .find(|e| e.id == request.target_edition_id)
        .ok_or(error("unknown_retrieval_edition"))?;
    let source = document
        .sources
        .iter()
        .find(|s| s.id == edition.source_id)
        .ok_or(error("unknown_retrieval_source"))?;
    let material = context
        .sources
        .get(&source.id)
        .ok_or(error("retrieval_source_unavailable"))?;
    if material.text.len() > limits.max_text_bytes {
        return Err(error("retrieval_text_limit"));
    }
    if material.revision != source.revision
        || material.rights != source.rights
        || material.text.len() as u64 != source.byte_len
        || source_digest(material.text.as_bytes()) != source.sha256
    {
        return Err(error("retrieval_source_mismatch"));
    }
    if source.rights == SourceRights::Unknown
        || (source.rights == SourceRights::Restricted && !context.allow_restricted)
    {
        return Err(error("retrieval_rights_unavailable"));
    }
    let inventory = document
        .requirements
        .iter()
        .filter(|r| r.edition_id == edition.id)
        .count();
    if inventory > limits.max_records {
        return Err(error("retrieval_record_limit"));
    }
    let mut evidence = BTreeMap::<&str, Vec<_>>::new();
    for span in &document.evidence {
        if span.edition_id == edition.id {
            evidence
                .entry(span.requirement_id.as_str())
                .or_default()
                .push(span);
        }
    }
    let mut entries = Vec::new();
    let mut missing_evidence = 0;
    let mut unavailable_or_inapplicable = 0;
    let mut bytes = 0_usize;
    let mut references = 0_usize;
    for requirement in document
        .requirements
        .iter()
        .filter(|r| r.edition_id == edition.id)
    {
        check_cancelled(cancelled)?;
        if requirement.applicability != Applicability::Applicable
            || requirement.availability != Availability::Present
        {
            unavailable_or_inapplicable += 1;
            continue;
        }
        let Some(spans) = evidence.get_mut(requirement.id.as_str()) else {
            missing_evidence += 1;
            continue;
        };
        spans.sort_by(|left, right| {
            (left.start, left.end, &left.id).cmp(&(right.start, right.end, &right.id))
        });
        let mut text = String::new();
        let mut evidence_ids = Vec::new();
        for span in spans {
            references = references
                .checked_add(1)
                .ok_or(error("retrieval_work_limit"))?;
            if references > limits.max_work {
                return Err(error("retrieval_work_limit"));
            }
            let start = usize::try_from(span.start).map_err(|_| error("retrieval_span_invalid"))?;
            let end = usize::try_from(span.end).map_err(|_| error("retrieval_span_invalid"))?;
            let excerpt = material
                .text
                .get(start..end)
                .ok_or(error("retrieval_span_invalid"))?;
            let separator = usize::from(!text.is_empty());
            bytes = bytes
                .checked_add(excerpt.len())
                .and_then(|n| n.checked_add(separator))
                .ok_or(error("retrieval_text_limit"))?;
            if bytes > limits.max_text_bytes {
                return Err(error("retrieval_text_limit"));
            }
            if source_digest(excerpt.as_bytes()) != span.span_sha256 {
                return Err(error("retrieval_span_mismatch"));
            }
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(excerpt);
            evidence_ids.push(span.id.clone());
        }
        entries.push(CorpusEntry {
            id: requirement.id.clone(),
            text,
            evidence_ids,
        });
    }
    entries.sort_by(|left, right| left.id.cmp(&right.id));
    // Conservative admission before index construction: a query scalar can be a
    // separate token and every posting can match it. This is not elapsed time.
    let work = bytes
        .checked_add(request.query.len())
        .and_then(|n| {
            request
                .query
                .chars()
                .count()
                .checked_mul(entries.len())
                .and_then(|q| n.checked_add(q))
        })
        .and_then(|n| n.checked_add(references))
        .ok_or(error("retrieval_work_limit"))?;
    if work > limits.max_work {
        return Err(error("retrieval_work_limit"));
    }
    let method = match request.method {
        RetrievalMethod::Exact => METHOD_EXACT,
        RetrievalMethod::Bm25 => METHOD_BM25,
    };
    let document_sha256 = document.digest()?;
    let key = serde_json::to_vec(&(&document_sha256, request, method))
        .map_err(|_| error("serialization_failed"))?;
    Ok(Prepared {
        result: RetrievalResult {
            schema_version: 1,
            snapshot_sha256: source_digest(&key),
            document_sha256,
            query_sha256: source_digest(request.query.as_bytes()),
            method_revision: method.into(),
            target_edition_id: edition.id.clone(),
            inventory,
            eligible: entries.len(),
            missing_evidence,
            unavailable_or_inapplicable,
            candidates: Vec::new(),
        },
        entries,
    })
}

fn execute(
    prepared: &mut Prepared,
    request: &RetrievalRequest,
    cancelled: &AtomicBool,
) -> Result<(), ContractError> {
    check_cancelled(cancelled)?;
    prepared.result.candidates = match request.method {
        RetrievalMethod::Exact => prepared
            .entries
            .iter()
            .filter(|e| e.text == request.query)
            .take(request.top_k)
            .enumerate()
            .map(|(index, entry)| RetrievalCandidate {
                requirement_id: entry.id.clone(),
                rank: index + 1,
                score: "1".into(),
                evidence_ids: entry.evidence_ids.clone(),
            })
            .collect(),
        RetrievalMethod::Bm25 => bm25(&prepared.entries, request, cancelled)?,
    };
    check_cancelled(cancelled)
}

/// Retrieve unreviewed requirement candidates. No assertion or decision is mutated.
pub fn retrieve(
    document: &AlignmentDocument,
    context: &EvidenceContext<'_>,
    request: &RetrievalRequest,
    limits: RetrievalLimits,
    cancelled: &AtomicBool,
) -> Result<RetrievalResult, ContractError> {
    let mut prepared = prepare(document, context, request, limits, cancelled)?;
    execute(&mut prepared, request, cancelled)?;
    Ok(prepared.result)
}

/// One bounded, disposable cache entry. Source validation always precedes a hit.
#[derive(Debug, Default)]
pub struct RetrievalCache {
    result: Option<RetrievalResult>,
}

impl RetrievalCache {
    pub fn clear(&mut self) {
        self.result = None;
    }

    pub fn retrieve(
        &mut self,
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
        request: &RetrievalRequest,
        limits: RetrievalLimits,
        cancelled: &AtomicBool,
    ) -> Result<RetrievalResult, ContractError> {
        let mut prepared = prepare(document, context, request, limits, cancelled)?;
        if let Some(result) = &self.result {
            if result.snapshot_sha256 == prepared.result.snapshot_sha256 {
                check_cancelled(cancelled)?;
                return Ok(result.clone());
            }
        }
        execute(&mut prepared, request, cancelled)?;
        self.result = Some(prepared.result.clone());
        Ok(prepared.result)
    }
}

#[cfg(not(feature = "semantic"))]
fn bm25(
    _entries: &[CorpusEntry],
    _request: &RetrievalRequest,
    _cancelled: &AtomicBool,
) -> Result<Vec<RetrievalCandidate>, ContractError> {
    Err(error("optional_backend_unavailable"))
}

#[cfg(feature = "semantic")]
fn bm25(
    entries: &[CorpusEntry],
    request: &RetrievalRequest,
    cancelled: &AtomicBool,
) -> Result<Vec<RetrievalCandidate>, ContractError> {
    use purrdf_core::{RdfDatasetBuilder, RdfLiteral, TermValue};
    use purrdf_text::{
        Analyzer, GraphSelector, PartitionKey, TextIndex, TextIndexConfig, rank_partition,
    };

    if entries.is_empty() {
        return Ok(Vec::new());
    }
    const PREDICATE: &str = "urn:align:retrieval:text:v1";
    const SUBJECT: &str = "urn:align:requirement:";
    let mut builder = RdfDatasetBuilder::new();
    let predicate = builder
        .intern_iri(PREDICATE)
        .map_err(|_| error("retrieval_backend_error"))?;
    let mut by_id = BTreeMap::new();
    for entry in entries {
        check_cancelled(cancelled)?;
        let subject = builder
            .intern_iri(&format!("{SUBJECT}{}", entry.id))
            .map_err(|_| error("retrieval_backend_error"))?;
        let literal = builder
            .intern_literal(RdfLiteral::simple(&entry.text))
            .map_err(|_| error("retrieval_backend_error"))?;
        builder
            .push_quad(subject, predicate, literal, None)
            .map_err(|_| error("retrieval_backend_error"))?;
        by_id.insert(entry.id.as_str(), entry);
    }
    let dataset = builder
        .freeze()
        .map_err(|_| error("retrieval_backend_error"))?;
    let config = TextIndexConfig::new(
        vec![TermValue::iri(PREDICATE)],
        GraphSelector::Any,
        Analyzer::empty_lexicon(),
    )
    .map_err(|_| error("retrieval_backend_error"))?;
    let index = TextIndex::from_dataset(dataset.as_ref(), &config)
        .map_err(|_| error("retrieval_backend_error"))?;
    check_cancelled(cancelled)?;
    let terms = index
        .query_terms(&request.query)
        .map_err(|_| error("retrieval_backend_error"))?;
    if terms.is_empty() {
        return Err(error("query_has_no_index_terms"));
    }
    let rows = rank_partition(
        &index,
        &PartitionKey::new(None, None),
        &terms,
        Some(request.top_k as u64),
    )
    .map_err(|_| error("retrieval_backend_error"))?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        check_cancelled(cancelled)?;
        let indexed = index
            .document(row.document)
            .ok_or(error("retrieval_backend_error"))?;
        let TermValue::Iri(iri) = indexed.subject() else {
            return Err(error("retrieval_backend_error"));
        };
        let id = iri
            .strip_prefix(SUBJECT)
            .ok_or(error("retrieval_backend_error"))?;
        let entry = by_id.get(id).ok_or(error("retrieval_backend_error"))?;
        result.push(RetrievalCandidate {
            requirement_id: entry.id.clone(),
            rank: result.len() + 1,
            score: row.score.to_decimal_lexical(),
            evidence_ids: entry.evidence_ids.clone(),
        });
    }
    Ok(result)
}
