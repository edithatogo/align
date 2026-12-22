//! Checked documentary evidence, trusted review scope and immutable decision replay.
//!
//! Imported JSON never supplies gate flags or reviewer authority. The host provides
//! independently obtained source material, calibration observations and reviewer
//! scope. This module verifies integrity and documentary bookkeeping, not claim truth.

use crate::contracts::{
    AlignmentDocument, Applicability, Assertion, Availability, ContractError, MAX_RECORDS,
    MAX_SOURCE_BYTES, Relation, SourceRights, identifier, source_digest,
};
use evidence_gate::{Disposition, GateInput};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Borrowed source bytes from the host's independently authorized source store.
/// Deliberately neither serializable nor debug-printable.
pub struct SourceMaterial<'a> {
    pub text: &'a str,
    pub revision: &'a str,
    pub rights: SourceRights,
}

/// Trusted host observations, constructed separately from imported proposals.
/// Empty defaults do not establish validity, calibration or release rights.
#[derive(Default)]
pub struct EvidenceContext<'a> {
    pub sources: BTreeMap<String, SourceMaterial<'a>>,
    pub calibrated_assertion_digests: BTreeSet<String>,
    pub conflicting_assertion_ids: BTreeSet<String>,
    pub required_review_ids: BTreeSet<String>,
    pub allow_restricted: bool,
}

/// Documentary decision state; no variant authorizes an external action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionState {
    Proposed,
    NeedsReview,
    Abstain,
    Reviewed,
    Withdrawn,
    Superseded,
}

/// Stable serialization of the shared provider's disposition and ordered reasons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GateExplanation {
    pub disposition: String,
    pub reasons: Vec<String>,
}

/// Thin adapter for already checked broker inputs, useful for provider conformance.
/// It cannot construct a reviewed selection or authorize a documentary decision.
pub fn explain_checked_flags(input: GateInput) -> GateExplanation {
    let result = evidence_gate::explain_disposition(input);
    GateExplanation {
        disposition: result.disposition.as_str().to_owned(),
        reasons: result
            .reasons
            .iter()
            .map(|reason| reason.as_str().to_owned())
            .collect(),
    }
}

/// Per-assessment work limits. Callers may tighten, but not exceed, the defaults.
/// Bytes include source/span and metadata hashing; repeated evidence references
/// consume reference work but do not cause repeated hashing of the same range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvidenceLimits {
    pub max_hash_bytes: u64,
    pub max_hash_operations: usize,
    pub max_evidence_references: usize,
}

impl Default for EvidenceLimits {
    fn default() -> Self {
        Self {
            max_hash_bytes: 128 * 1024 * 1024,
            max_hash_operations: MAX_RECORDS + 2,
            max_evidence_references: 64 * 512,
        }
    }
}

/// Actual bounded work performed; these counters contain no source text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct EvidenceWork {
    pub hash_bytes: u64,
    pub hash_operations: usize,
    pub evidence_references: usize,
}

struct WorkBudget {
    limits: EvidenceLimits,
    work: EvidenceWork,
}

impl WorkBudget {
    fn new(limits: EvidenceLimits, references: usize) -> Result<Self, ContractError> {
        let maximum = EvidenceLimits::default();
        if limits.max_hash_bytes == 0
            || limits.max_hash_bytes > maximum.max_hash_bytes
            || limits.max_hash_operations == 0
            || limits.max_hash_operations > maximum.max_hash_operations
            || limits.max_evidence_references == 0
            || limits.max_evidence_references > maximum.max_evidence_references
        {
            return Err(ContractError::new("invalid_evidence_limits"));
        }
        if references > limits.max_evidence_references {
            return Err(ContractError::new("evidence_work_budget_exceeded"));
        }
        Ok(Self {
            limits,
            work: EvidenceWork {
                evidence_references: references,
                ..EvidenceWork::default()
            },
        })
    }

    fn hash(&mut self, bytes: &[u8]) -> Result<String, ContractError> {
        let next_bytes = self
            .work
            .hash_bytes
            .checked_add(bytes.len() as u64)
            .ok_or(ContractError::new("evidence_work_budget_exceeded"))?;
        if next_bytes > self.limits.max_hash_bytes
            || self.work.hash_operations >= self.limits.max_hash_operations
        {
            return Err(ContractError::new("evidence_work_budget_exceeded"));
        }
        // Charge before hashing, including hashes of invalid observed source bytes.
        self.work.hash_bytes = next_bytes;
        self.work.hash_operations += 1;
        Ok(source_digest(bytes))
    }
}

/// Result of checking a proposal against separately observed material and policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Assessment {
    pub state: DecisionState,
    pub disposition: String,
    pub reasons: Vec<String>,
    pub valid_alternatives: usize,
    pub assertion_digest: String,
    pub binding_digest: String,
    pub work: EvidenceWork,
}

fn assertion<'a>(
    document: &'a AlignmentDocument,
    id: &str,
) -> Result<&'a Assertion, ContractError> {
    document
        .assertions
        .iter()
        .find(|item| item.id == id)
        .ok_or(ContractError::new("unknown_assertion"))
}

fn scoped_document(
    document: &AlignmentDocument,
    id: &str,
) -> Result<AlignmentDocument, ContractError> {
    document.validate()?;
    let item = assertion(document, id)?;
    let span_ids: BTreeSet<&str> = item
        .evidence_sets
        .iter()
        .flatten()
        .map(String::as_str)
        .collect();
    let mut requirements: BTreeSet<&str> = item
        .source_ids
        .iter()
        .chain(&item.target_ids)
        .map(String::as_str)
        .collect();
    // Include invalid extra premises too: changing one must change the assessment.
    for span in &document.evidence {
        if span_ids.contains(span.id.as_str()) {
            requirements.insert(span.requirement_id.as_str());
        }
    }
    let edition_ids: BTreeSet<&str> = document
        .requirements
        .iter()
        .filter(|item| requirements.contains(item.id.as_str()))
        .map(|item| item.edition_id.as_str())
        .collect();
    let framework_ids: BTreeSet<&str> = document
        .editions
        .iter()
        .filter(|item| edition_ids.contains(item.id.as_str()))
        .map(|item| item.framework_id.as_str())
        .collect();
    let source_ids: BTreeSet<&str> = document
        .editions
        .iter()
        .filter(|item| edition_ids.contains(item.id.as_str()))
        .map(|item| item.source_id.as_str())
        .collect();
    Ok(AlignmentDocument {
        schema_version: document.schema_version,
        frameworks: document
            .frameworks
            .iter()
            .filter(|item| framework_ids.contains(item.id.as_str()))
            .cloned()
            .collect(),
        editions: document
            .editions
            .iter()
            .filter(|item| edition_ids.contains(item.id.as_str()))
            .cloned()
            .collect(),
        sources: document
            .sources
            .iter()
            .filter(|item| source_ids.contains(item.id.as_str()))
            .cloned()
            .collect(),
        requirements: document
            .requirements
            .iter()
            .filter(|item| requirements.contains(item.id.as_str()))
            .cloned()
            .collect(),
        evidence: document
            .evidence
            .iter()
            .filter(|item| span_ids.contains(item.id.as_str()))
            .cloned()
            .collect(),
        assertions: vec![item.clone()],
    })
}

/// Identity of the assertion and its actual premises, sources and method metadata.
pub fn assertion_digest(document: &AlignmentDocument, id: &str) -> Result<String, ContractError> {
    scoped_document(document, id)?.digest()
}

/// Validate all actual premises before constructing the provider's trusted flags.
pub fn assess(
    document: &AlignmentDocument,
    id: &str,
    context: &EvidenceContext<'_>,
) -> Result<Assessment, ContractError> {
    assess_with_limits(document, id, context, EvidenceLimits::default())
}

/// Check evidence with explicit, capped cumulative work limits. Every unique source
/// and byte range is checked once. Exhaustion is an error, never an empty success.
pub fn assess_with_limits(
    document: &AlignmentDocument,
    id: &str,
    context: &EvidenceContext<'_>,
    limits: EvidenceLimits,
) -> Result<Assessment, ContractError> {
    tracing::debug!(assertion_id = %id, "align.evidence.assess");
    let scope = scoped_document(document, id)?;
    let item = &scope.assertions[0];
    let references = item.evidence_sets.iter().try_fold(0usize, |count, set| {
        count
            .checked_add(set.len())
            .ok_or(ContractError::new("evidence_work_budget_exceeded"))
    })?;
    let mut budget = WorkBudget::new(limits, references)?;
    let assertion_digest = budget.hash(scope.normalized_json()?.as_bytes())?;
    let premises: BTreeSet<&str> = item
        .source_ids
        .iter()
        .chain(&item.target_ids)
        .map(String::as_str)
        .collect();
    let mut source_valid = BTreeMap::new();
    let mut privacy_veto = false;
    let mut observations = BTreeMap::new();
    let mut range_digests: BTreeMap<(&str, u64, u64), Option<String>> = BTreeMap::new();
    for source in &scope.sources {
        let observation = context.sources.get(&source.id);
        let valid = if let Some(observed) = observation {
            if observed.revision.len() > 256 {
                return Err(ContractError::new("invalid_source_context"));
            }
            let rights_allowed = observed.rights == source.rights
                && observed.rights != SourceRights::Unknown
                && (observed.rights != SourceRights::Restricted || context.allow_restricted);
            let identity_matches = rights_allowed
                && observed.revision == source.revision
                && observed.text.len() as u64 == source.byte_len
                && observed.text.len() as u64 <= MAX_SOURCE_BYTES;
            // Check actual size and trusted metadata before processing source bytes.
            let actual_digest = if identity_matches {
                let digest = budget.hash(observed.text.as_bytes())?;
                range_digests.insert(
                    (source.id.as_str(), 0, source.byte_len),
                    Some(digest.clone()),
                );
                Some(digest)
            } else {
                None
            };
            observations.insert(
                source.id.clone(),
                serde_json::json!({
                    "revision": observed.revision, "rights": observed.rights,
                    "byte_len": observed.text.len(), "sha256": actual_digest,
                }),
            );
            privacy_veto |= observed.rights == SourceRights::Unknown
                || (observed.rights == SourceRights::Restricted && !context.allow_restricted)
                || observed.rights != source.rights;
            identity_matches && actual_digest.as_deref() == Some(source.sha256.as_str())
        } else {
            observations.insert(source.id.clone(), serde_json::Value::Null);
            false
        };
        privacy_veto |= source.rights == SourceRights::Unknown
            || (source.rights == SourceRights::Restricted && !context.allow_restricted);
        source_valid.insert(source.id.as_str(), valid);
    }
    // Evidence IDs can share a source range. Cache its observed digest, then check
    // each span's independently declared identity without hashing that range again.
    let mut span_valid = BTreeMap::new();
    for span in &scope.evidence {
        let valid = if source_valid.get(span.source_id.as_str()) == Some(&true) {
            let range = (span.source_id.as_str(), span.start, span.end);
            if let std::collections::btree_map::Entry::Vacant(entry) = range_digests.entry(range) {
                let observed = context.sources.get(&span.source_id);
                let bytes = observed
                    .and_then(|source| source.text.get(span.start as usize..span.end as usize));
                let digest = bytes.map(|text| budget.hash(text.as_bytes())).transpose()?;
                entry.insert(digest);
            }
            range_digests.get(&range).and_then(Option::as_deref) == Some(span.span_sha256.as_str())
        } else {
            false
        };
        span_valid.insert(span.id.as_str(), (span.requirement_id.as_str(), valid));
    }
    let mut valid_alternatives = 0;
    for alternative in &item.evidence_sets {
        let mut supported = BTreeSet::new();
        let mut valid = true;
        for id in alternative {
            let (requirement, checked) = span_valid
                .get(id.as_str())
                .ok_or(ContractError::new("unknown_evidence_span"))?;
            supported.insert(*requirement);
            valid &= *checked;
        }
        if valid && supported == premises {
            valid_alternatives += 1;
        }
    }
    let applicable = item.applicability == Applicability::Applicable
        && scope
            .requirements
            .iter()
            .filter(|requirement| premises.contains(requirement.id.as_str()))
            .all(|requirement| {
                requirement.applicability == Applicability::Applicable
                    && requirement.availability == Availability::Present
            });
    let calibrated = (item.confidence.is_none() && item.model_revision.is_none())
        || context
            .calibrated_assertion_digests
            .contains(&assertion_digest);
    let same_ids = |left: &[String], right: &[String]| {
        left.iter().collect::<BTreeSet<_>>() == right.iter().collect::<BTreeSet<_>>()
    };
    let opposed = |left: Relation, right: Relation| {
        (left == Relation::Contradicts && matches!(right, Relation::Full | Relation::Partial))
            || (right == Relation::Contradicts
                && matches!(left, Relation::Full | Relation::Partial))
    };
    let explicit_conflict = document.assertions.iter().any(|other| {
        other.id != item.id
            && other.applicability == Applicability::Applicable
            && same_ids(&other.source_ids, &item.source_ids)
            && same_ids(&other.target_ids, &item.target_ids)
            && opposed(other.relation, item.relation)
    });
    let input = GateInput {
        hard_review: context.required_review_ids.contains(id),
        source_conflict: context.conflicting_assertion_ids.contains(id) || explicit_conflict,
        privacy_veto,
        authority_veto: false, // Assessment requests no action or reviewer authority.
        all_required_valid: applicable && valid_alternatives > 0,
        calibrated,
        uncertain: item.uncertain,
        eligible_continue: false, // This library cannot authorize an operational continuation.
    };
    let explained = evidence_gate::explain_disposition(input);
    let payload = serde_json::json!({
        "contract": "align.evidence.v1", "assertion": assertion_digest,
        "observations": observations, "restricted_context": context.allow_restricted,
        "calibrated": calibrated, "hard_review": input.hard_review,
        "source_conflict": input.source_conflict,
    });
    let binding =
        serde_json::to_vec(&payload).map_err(|_| ContractError::new("serialization_failed"))?;
    let binding_digest = budget.hash(&binding)?;
    Ok(Assessment {
        state: match explained.disposition {
            Disposition::Abstain => DecisionState::Abstain,
            Disposition::Escalate | Disposition::CandidateForReview => DecisionState::NeedsReview,
            Disposition::ContinueBoundedStep => DecisionState::Proposed,
        },
        disposition: explained.disposition.as_str().to_owned(),
        reasons: explained
            .reasons
            .iter()
            .map(|reason| reason.as_str().to_owned())
            .collect(),
        valid_alternatives,
        assertion_digest,
        binding_digest,
        work: budget.work,
    })
}

/// Host-authenticated reviewer identities with exact permitted edition scopes.
/// This registry records the host's decision; it does not authenticate a person.
#[derive(Debug, Clone, Default)]
pub struct TrustedReviewers {
    reviewers: BTreeMap<String, BTreeSet<String>>,
}

impl TrustedReviewers {
    /// Empty registry grants no review scope.
    pub fn new() -> Self {
        Self::default()
    }

    /// Admit a reviewer after host authentication and scope authorization.
    pub fn register(
        &mut self,
        id: &str,
        edition_ids: BTreeSet<String>,
    ) -> Result<(), ContractError> {
        identifier(id)?;
        if edition_ids.is_empty() || edition_ids.len() > 10_000 {
            return Err(ContractError::new("invalid_reviewer_scope"));
        }
        for edition in &edition_ids {
            identifier(edition)?;
        }
        if self.reviewers.contains_key(id) {
            return Err(ContractError::new("duplicate_reviewer"));
        }
        self.reviewers.insert(id.to_owned(), edition_ids);
        Ok(())
    }

    /// Revoke a previously admitted reviewer; future selections recheck the registry.
    pub fn revoke(&mut self, id: &str) {
        self.reviewers.remove(id);
    }

    fn permits(
        &self,
        document: &AlignmentDocument,
        id: &str,
        reviewer: &str,
    ) -> Result<(), ContractError> {
        let scope = scoped_document(document, id)?;
        let permitted = self
            .reviewers
            .get(reviewer)
            .ok_or(ContractError::new("untrusted_reviewer"))?;
        if !scope
            .editions
            .iter()
            .all(|edition| permitted.contains(&edition.id))
        {
            return Err(ContractError::new("reviewer_scope_mismatch"));
        }
        Ok(())
    }
}

/// Immutable audit record. Trusted records are exported, never deserialized as authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecisionRecord {
    assertion_id: String,
    sequence: u64,
    state: DecisionState,
    binding_digest: String,
    reviewer_id: Option<String>,
    receipt_ids: Vec<String>,
    reasons: Vec<String>,
    previous_digest: Option<String>,
    successor_id: Option<String>,
}

impl DecisionRecord {
    pub fn assertion_id(&self) -> &str {
        &self.assertion_id
    }
    pub const fn sequence(&self) -> u64 {
        self.sequence
    }
    pub const fn state(&self) -> DecisionState {
        self.state
    }
    pub fn binding_digest(&self) -> &str {
        &self.binding_digest
    }
    pub fn reviewer_id(&self) -> Option<&str> {
        self.reviewer_id.as_deref()
    }
    pub fn receipt_ids(&self) -> &[String] {
        &self.receipt_ids
    }
    pub fn reasons(&self) -> &[String] {
        &self.reasons
    }
    pub fn successor_id(&self) -> Option<&str> {
        self.successor_id.as_deref()
    }
    pub fn digest(&self) -> Result<String, ContractError> {
        Ok(source_digest(
            &serde_json::to_vec(self).map_err(|_| ContractError::new("serialization_failed"))?,
        ))
    }
}

/// Append-only history through value-returning transitions; earlier values stay intact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecisionHistory {
    records: Vec<DecisionRecord>,
}

impl DecisionHistory {
    /// Register a proposal, not a review decision.
    pub fn propose(document: &AlignmentDocument, id: &str) -> Result<Self, ContractError> {
        Ok(Self {
            records: vec![DecisionRecord {
                assertion_id: id.to_owned(),
                sequence: 0,
                state: DecisionState::Proposed,
                binding_digest: assertion_digest(document, id)?,
                reviewer_id: None,
                receipt_ids: vec![],
                reasons: vec!["proposal_registered".into()],
                previous_digest: None,
                successor_id: None,
            }],
        })
    }

    pub fn records(&self) -> &[DecisionRecord] {
        &self.records
    }
    pub fn latest(&self) -> &DecisionRecord {
        &self.records[self.records.len() - 1]
    }

    fn append(&self, mut record: DecisionRecord) -> Result<Self, ContractError> {
        if self.records.len() >= 10_000 {
            return Err(ContractError::new("history_limit"));
        }
        record.sequence = self.latest().sequence + 1;
        record.previous_digest = Some(self.latest().digest()?);
        let mut next = self.clone();
        next.records.push(record);
        Ok(next)
    }

    /// Record a documentary review only after current integrity and scoped identity checks.
    pub fn review(
        &self,
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
        reviewers: &TrustedReviewers,
        reviewer: &str,
        mut receipt_ids: Vec<String>,
    ) -> Result<Self, ContractError> {
        let previous = self.latest();
        if previous.state == DecisionState::Superseded {
            return Err(ContractError::new("superseded_history"));
        }
        reviewers.permits(document, &previous.assertion_id, reviewer)?;
        if receipt_ids.is_empty() || receipt_ids.len() > 32 {
            return Err(ContractError::new("review_receipt_required"));
        }
        for receipt in &receipt_ids {
            identifier(receipt)?;
        }
        receipt_ids.sort();
        if receipt_ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(ContractError::new("duplicate_receipt"));
        }
        let assessment = assess(document, &previous.assertion_id, context)?;
        if assessment.disposition != "candidate_for_review" {
            return Err(ContractError::new("review_not_eligible"));
        }
        if previous.state == DecisionState::Reviewed {
            if previous.binding_digest != assessment.binding_digest {
                return Err(ContractError::new("stale_review_requires_replay"));
            }
            if previous.reviewer_id.as_deref() == Some(reviewer)
                && previous.receipt_ids == receipt_ids
            {
                return Ok(self.clone());
            }
        }
        self.append(DecisionRecord {
            assertion_id: previous.assertion_id.clone(),
            sequence: 0,
            state: DecisionState::Reviewed,
            binding_digest: assessment.binding_digest,
            reviewer_id: Some(reviewer.to_owned()),
            receipt_ids,
            reasons: vec!["scoped_documentary_review".into()],
            previous_digest: None,
            successor_id: None,
        })
    }

    /// Reassess affected premises/methods/context; stale accepted decisions are withdrawn.
    /// Replaying identical inputs is idempotent and never overwrites historical records.
    pub fn replay(
        &self,
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
    ) -> Result<Self, ContractError> {
        let previous = self.latest();
        if previous.state == DecisionState::Superseded {
            return Ok(self.clone());
        }
        let assessment = assess(document, &previous.assertion_id, context);
        let (binding, proposed_state, reasons) = match assessment {
            Ok(result) => (result.binding_digest, result.state, result.reasons),
            Err(error) => (
                source_digest(error.code().as_bytes()),
                DecisionState::Abstain,
                vec![error.code().to_owned()],
            ),
        };
        if previous.binding_digest == binding {
            return Ok(self.clone());
        }
        let state = if previous.state == DecisionState::Reviewed {
            DecisionState::Withdrawn
        } else {
            proposed_state
        };
        self.append(DecisionRecord {
            assertion_id: previous.assertion_id.clone(),
            sequence: 0,
            state,
            binding_digest: binding,
            reviewer_id: None,
            receipt_ids: vec![],
            reasons,
            previous_digest: None,
            successor_id: None,
        })
    }

    /// Explicit authorized withdrawal; receipt identifies the host's review evidence.
    pub fn withdraw(
        &self,
        document: &AlignmentDocument,
        reviewers: &TrustedReviewers,
        reviewer: &str,
        receipt: &str,
    ) -> Result<Self, ContractError> {
        let previous = self.latest();
        if previous.state == DecisionState::Superseded {
            return Err(ContractError::new("superseded_history"));
        }
        reviewers.permits(document, &previous.assertion_id, reviewer)?;
        identifier(receipt)?;
        if previous.state == DecisionState::Withdrawn {
            return Ok(self.clone());
        }
        self.append(DecisionRecord {
            assertion_id: previous.assertion_id.clone(),
            sequence: 0,
            state: DecisionState::Withdrawn,
            binding_digest: previous.binding_digest.clone(),
            reviewer_id: Some(reviewer.to_owned()),
            receipt_ids: vec![receipt.to_owned()],
            reasons: vec!["review_withdrawn".into()],
            previous_digest: None,
            successor_id: None,
        })
    }

    /// Supersede with another currently reviewed assertion covering the same premises.
    pub fn supersede(
        &self,
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
        reviewers: &TrustedReviewers,
        reviewer: &str,
        successor: &DecisionHistory,
        receipt: &str,
    ) -> Result<Self, ContractError> {
        let previous = self.latest();
        if previous.state != DecisionState::Reviewed {
            return Err(ContractError::new("supersede_requires_reviewed"));
        }
        reviewers.permits(document, &previous.assertion_id, reviewer)?;
        identifier(receipt)?;
        let replacement = successor.latest();
        if replacement.state != DecisionState::Reviewed {
            return Err(ContractError::new("successor_not_reviewed"));
        }
        if replacement.assertion_id == previous.assertion_id {
            return Err(ContractError::new("invalid_successor"));
        }
        ReviewedSelection::from_histories(
            document,
            context,
            reviewers,
            &[self.clone(), successor.clone()],
        )?;
        let old = assertion(document, &previous.assertion_id)?;
        let new = assertion(document, &replacement.assertion_id)?;
        let side = |ids: &[String]| ids.iter().cloned().collect::<BTreeSet<_>>();
        if side(&old.source_ids) != side(&new.source_ids)
            || side(&old.target_ids) != side(&new.target_ids)
        {
            return Err(ContractError::new("successor_scope_mismatch"));
        }
        self.append(DecisionRecord {
            assertion_id: previous.assertion_id.clone(),
            sequence: 0,
            state: DecisionState::Superseded,
            binding_digest: previous.binding_digest.clone(),
            reviewer_id: Some(reviewer.to_owned()),
            receipt_ids: vec![receipt.to_owned()],
            reasons: vec!["review_superseded".into()],
            previous_digest: None,
            successor_id: Some(replacement.assertion_id.clone()),
        })
    }
}

/// Verified in-process selection, bound to exact document and source-observation snapshot.
/// No Deserialize implementation: imported status strings cannot construct this type.
#[derive(Debug, Clone)]
pub struct ReviewedSelection {
    document_digest: String,
    assertion_ids: BTreeSet<String>,
}

impl ReviewedSelection {
    /// Recheck current evidence, reviewer scopes and immutable review bindings.
    /// Non-reviewed histories are excluded; a stale reviewed history is an error.
    pub fn from_histories(
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
        reviewers: &TrustedReviewers,
        histories: &[DecisionHistory],
    ) -> Result<Self, ContractError> {
        if histories.len() > 10_000 {
            return Err(ContractError::new("history_limit"));
        }
        let document_digest = document.digest()?;
        let mut seen = BTreeSet::new();
        let mut assertion_ids = BTreeSet::new();
        for history in histories {
            let current = history.latest();
            if !seen.insert(current.assertion_id.as_str()) {
                return Err(ContractError::new("duplicate_history"));
            }
            if current.state != DecisionState::Reviewed {
                continue;
            }
            let reviewer = current
                .reviewer_id
                .as_deref()
                .ok_or(ContractError::new("reviewer_missing"))?;
            reviewers.permits(document, &current.assertion_id, reviewer)?;
            let assessment = assess(document, &current.assertion_id, context)?;
            if assessment.disposition != "candidate_for_review"
                || assessment.binding_digest != current.binding_digest
            {
                return Err(ContractError::new("stale_review"));
            }
            assertion_ids.insert(current.assertion_id.clone());
        }
        Ok(Self {
            document_digest,
            assertion_ids,
        })
    }

    /// Check document identity before using reviewed assertions in graph/coverage APIs.
    pub fn checked_ids_for<'a>(
        &'a self,
        document: &AlignmentDocument,
    ) -> Result<&'a BTreeSet<String>, ContractError> {
        if document.digest()? != self.document_digest {
            return Err(ContractError::new("stale_reviewed_selection"));
        }
        Ok(&self.assertion_ids)
    }
}
