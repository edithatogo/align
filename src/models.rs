//! Optional model output validation against independently supplied expectations.
//!
//! This module runs no inference and downloads no assets. Existing runtime adapters
//! supply observed outcomes; successful validation creates only a proposal.
use crate::contracts::{
    AlignmentDocument, ContractError, MAX_INPUT_BYTES, Relation, digest_text, identifier,
};
use crate::evidence::{DecisionHistory, DecisionState, EvidenceContext, assess};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelIdentity {
    pub model_id: String,
    pub model_revision: String,
    pub asset_sha256: String,
    pub tokenizer_sha256: String,
    pub runtime_revision: String,
    pub device: String,
    pub licence: String,
    pub method_revision: String,
    pub configuration_sha256: String,
}

fn error(code: &'static str) -> ContractError {
    ContractError::new(code)
}

fn bounded_label(value: &str) -> Result<(), ContractError> {
    if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
        return Err(error("invalid_model_identity"));
    }
    Ok(())
}

impl ModelIdentity {
    /// Exact tuple equality is checked separately against host-selected configuration.
    /// Syntax and digests alone establish neither asset presence nor licence rights.
    pub fn validate(&self) -> Result<(), ContractError> {
        for value in [
            &self.model_id,
            &self.model_revision,
            &self.runtime_revision,
            &self.device,
            &self.licence,
            &self.method_revision,
        ] {
            bounded_label(value)?;
        }
        for revision in [
            &self.model_revision,
            &self.runtime_revision,
            &self.method_revision,
        ] {
            if ["main", "master", "head", "latest", "current"]
                .contains(&revision.to_lowercase().as_str())
            {
                return Err(error("mutable_model_revision"));
            }
        }
        for digest in [
            &self.asset_sha256,
            &self.tokenizer_sha256,
            &self.configuration_sha256,
        ] {
            digest_text(digest)?;
            if digest.bytes().all(|byte| byte == b'0') {
                return Err(error("invalid_model_identity"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Affirmed,
    Negated,
    Uncertain,
}

/// Explicit controlled identifiers, not an interpretation of arbitrary model prose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticTuple {
    pub actor: Option<String>,
    pub action: String,
    pub object: String,
    pub polarity: Polarity,
    pub conditions: Vec<String>,
    pub exceptions: Vec<String>,
}

fn id_set(values: &[String], limit: usize) -> Result<BTreeSet<&str>, ContractError> {
    if values.len() > limit {
        return Err(error("model_item_limit"));
    }
    let mut ids = BTreeSet::new();
    for value in values {
        identifier(value)?;
        if !ids.insert(value.as_str()) {
            return Err(error("duplicate_model_item"));
        }
    }
    Ok(ids)
}

impl SemanticTuple {
    fn validate(&self) -> Result<(), ContractError> {
        if let Some(actor) = &self.actor {
            identifier(actor)?;
        }
        identifier(&self.action)?;
        identifier(&self.object)?;
        id_set(&self.conditions, 32)?;
        id_set(&self.exceptions, 32)?;
        Ok(())
    }

    fn same_meaning(&self, other: &Self) -> bool {
        self.actor == other.actor
            && self.action == other.action
            && self.object == other.object
            && self.polarity == other.polarity
            && self.conditions.iter().collect::<BTreeSet<_>>()
                == other.conditions.iter().collect::<BTreeSet<_>>()
            && self.exceptions.iter().collect::<BTreeSet<_>>()
                == other.exceptions.iter().collect::<BTreeSet<_>>()
    }
}

/// Trusted host expectation, deliberately not deserializable as model authority.
/// The host independently establishes its source binding and semantic expectations.
#[derive(Debug, Clone)]
pub struct ProposalExpectation {
    pub reference_id: String,
    pub document_sha256: String,
    pub assertion_id: String,
    pub source: SemanticTuple,
    pub target: SemanticTuple,
    pub relation: Relation,
    pub evidence_span_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructuredModelOutput {
    pub schema_version: u32,
    pub identity: ModelIdentity,
    pub document_sha256: String,
    pub assertion_id: String,
    pub source: SemanticTuple,
    pub target: SemanticTuple,
    pub relation: Relation,
    pub evidence_span_ids: Vec<String>,
    pub confidence: f64,
}

impl StructuredModelOutput {
    pub fn from_json(input: &str) -> Result<Self, ContractError> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(error("model_output_limit"));
        }
        serde_json::from_str(input).map_err(|_| error("invalid_model_output"))
    }
}

/// Actual executor observations remain distinct; no missing result becomes a match.
#[derive(Debug, Clone)]
pub enum ObservedModelRun {
    Completed(Box<StructuredModelOutput>),
    Unavailable,
    TimedOut,
    Cancelled,
    Failed,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckedProposal {
    history: DecisionHistory,
    pub reference_id: String,
    pub model_revision: String,
    pub evidence_binding_sha256: String,
    pub confidence: f64,
}

impl CheckedProposal {
    pub fn history(&self) -> &DecisionHistory {
        &self.history
    }

    pub fn state(&self) -> DecisionState {
        self.history.latest().state()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", content = "proposal", rename_all = "snake_case")]
pub enum ModelCheck {
    Proposed(CheckedProposal),
    Unavailable,
    TimedOut,
    Cancelled,
    Failed,
    Unsupported,
}

/// Validate an existing adapter's output. Even a fully checked result is only Proposed.
/// Model strings cannot construct reviewer authority or a ReviewedSelection.
pub fn check_model_run(
    expected_identity: &ModelIdentity,
    expected: &ProposalExpectation,
    document: &AlignmentDocument,
    context: &EvidenceContext<'_>,
    run: ObservedModelRun,
) -> Result<ModelCheck, ContractError> {
    expected_identity.validate()?;
    let output = match run {
        ObservedModelRun::Completed(output) => output,
        ObservedModelRun::Unavailable => return Ok(ModelCheck::Unavailable),
        ObservedModelRun::TimedOut => return Ok(ModelCheck::TimedOut),
        ObservedModelRun::Cancelled => return Ok(ModelCheck::Cancelled),
        ObservedModelRun::Failed => return Ok(ModelCheck::Failed),
        ObservedModelRun::Unsupported => return Ok(ModelCheck::Unsupported),
    };
    output.identity.validate()?;
    if output.schema_version != 1 || output.identity != *expected_identity {
        return Err(error("model_tuple_mismatch"));
    }
    if !output.confidence.is_finite() || !(0.0..=1.0).contains(&output.confidence) {
        return Err(error("invalid_model_confidence"));
    }
    identifier(&expected.reference_id)?;
    identifier(&expected.assertion_id)?;
    digest_text(&expected.document_sha256)?;
    expected.source.validate()?;
    expected.target.validate()?;
    output.source.validate()?;
    output.target.validate()?;
    let document_digest = document.digest()?;
    if expected.document_sha256 != document_digest
        || output.document_sha256 != document_digest
        || output.assertion_id != expected.assertion_id
    {
        return Err(error("model_scope_mismatch"));
    }
    if !output.source.same_meaning(&expected.source)
        || !output.target.same_meaning(&expected.target)
        || output.relation != expected.relation
    {
        return Err(error("model_semantic_mismatch"));
    }
    if output.relation == Relation::Full
        && (output.source.actor.is_none()
            || output.target.actor.is_none()
            || output.source.polarity == Polarity::Uncertain
            || !output.source.same_meaning(&output.target))
    {
        return Err(error("unsupported_model_full_match"));
    }
    let assertion = document
        .assertions
        .iter()
        .find(|assertion| assertion.id == expected.assertion_id)
        .ok_or(error("unknown_assertion"))?;
    if assertion.model_revision.as_deref() != Some(expected_identity.model_revision.as_str())
        || assertion.method_revision != expected_identity.method_revision
        || assertion.configuration_sha256 != expected_identity.configuration_sha256
        || assertion.confidence != Some(output.confidence)
        || assertion.relation != output.relation
    {
        return Err(error("model_assertion_mismatch"));
    }
    let expected_ids = id_set(&expected.evidence_span_ids, 512)?;
    let output_ids = id_set(&output.evidence_span_ids, 512)?;
    let actual_ids: BTreeSet<_> = assertion
        .evidence_sets
        .iter()
        .flatten()
        .map(String::as_str)
        .collect();
    if expected_ids.is_empty() || output_ids != expected_ids || output_ids != actual_ids {
        return Err(error("model_evidence_mismatch"));
    }
    let assessment = assess(document, &expected.assertion_id, context)?;
    if assessment.valid_alternatives == 0 || assessment.disposition != "candidate_for_review" {
        return Err(error("model_evidence_requires_review"));
    }
    Ok(ModelCheck::Proposed(CheckedProposal {
        history: DecisionHistory::propose(document, &expected.assertion_id)?,
        reference_id: expected.reference_id.clone(),
        model_revision: expected_identity.model_revision.clone(),
        evidence_binding_sha256: assessment.binding_digest,
        confidence: output.confidence,
    }))
}
