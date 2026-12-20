//! Versioned domain-neutral JSON contracts and deterministic normalization.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt;

/// Supported wire version; unsupported versions fail visibly.
pub const SCHEMA_VERSION: u32 = 1;
/// Maximum JSON bytes accepted or emitted by the versioned document interface.
pub const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;
/// Maximum combined records.
pub const MAX_RECORDS: usize = 10_000;
/// Maximum source length admitted by this core implementation.
pub const MAX_SOURCE_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum combined declared source bytes in one document.
pub const MAX_TOTAL_SOURCE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_PREMISES: usize = 256;
const MAX_ALTERNATIVES: usize = 64;

/// Redacted static diagnostic; imported identifiers and source text are not echoed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractError {
    code: &'static str,
}

impl ContractError {
    /// Construct a static error code without untrusted text.
    pub const fn new(code: &'static str) -> Self {
        Self { code }
    }
    /// Stable machine-readable diagnostic.
    pub const fn code(self) -> &'static str {
        self.code
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.code)
    }
}
impl std::error::Error for ContractError {}

/// Applicability is independent of whether observations were supplied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Applicability {
    Applicable,
    NotApplicable,
    Unknown,
}

/// An observed negative is distinct from missing data or an unknown observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Present,
    Missing,
    Unknown,
    Negative,
}

/// Declared rights; checked against separately trusted source context before review.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceRights {
    Synthetic,
    PublicCleared,
    Restricted,
    Unknown,
}

/// Directional documentary relation; graph connectivity does not imply equivalence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Full,
    Partial,
    Related,
    Contradicts,
}

/// Stable framework identity and public-safe label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Framework {
    pub id: String,
    pub label: String,
}

/// Framework edition bound to one source; times are explicit Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edition {
    pub id: String,
    pub framework_id: String,
    pub revision: String,
    pub source_id: String,
    pub effective_at: Option<u64>,
    pub known_at: u64,
}

/// Source identity metadata. Original source text is deliberately absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceMetadata {
    pub id: String,
    pub revision: String,
    pub sha256: String,
    pub byte_len: u64,
    pub rights: SourceRights,
}

/// A requirement belongs to exactly one edition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub id: String,
    pub edition_id: String,
    pub label: String,
    pub applicability: Applicability,
    pub availability: Availability,
}

/// Half-open UTF-8 byte offsets bound to an actual premise and immutable source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSpan {
    pub id: String,
    pub requirement_id: String,
    pub edition_id: String,
    pub source_id: String,
    pub source_sha256: String,
    pub start: u64,
    pub end: u64,
    pub span_sha256: String,
}

/// Proposed N:M correspondence; each alternative evidence set covers all premises.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    pub id: String,
    pub source_ids: Vec<String>,
    pub target_ids: Vec<String>,
    pub relation: Relation,
    pub applicability: Applicability,
    pub confidence: Option<f64>,
    pub uncertain: bool,
    pub evidence_sets: Vec<Vec<String>>,
    pub method_revision: String,
    pub configuration_sha256: String,
    pub model_revision: Option<String>,
}

/// Imported inputs contain proposals, never trusted review decisions or gate flags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlignmentDocument {
    pub schema_version: u32,
    pub frameworks: Vec<Framework>,
    pub editions: Vec<Edition>,
    pub sources: Vec<SourceMetadata>,
    pub requirements: Vec<Requirement>,
    pub evidence: Vec<EvidenceSpan>,
    pub assertions: Vec<Assertion>,
}

pub(crate) fn identifier(value: &str) -> Result<(), ContractError> {
    if value.is_empty()
        || value.len() > 128
        || !value.as_bytes()[0].is_ascii_alphanumeric()
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
    {
        return Err(ContractError::new("invalid_identifier"));
    }
    Ok(())
}

fn text(value: &str, limit: usize) -> Result<(), ContractError> {
    if value.is_empty() || value.len() > limit || value.chars().any(char::is_control) {
        return Err(ContractError::new("invalid_text_bound"));
    }
    Ok(())
}

pub(crate) fn digest_text(value: &str) -> Result<(), ContractError> {
    if value.len() != 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ContractError::new("invalid_sha256"));
    }
    Ok(())
}

fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> Result<BTreeSet<&'a str>, ContractError> {
    let mut found = BTreeSet::new();
    for id in ids {
        identifier(id)?;
        if !found.insert(id) {
            return Err(ContractError::new("duplicate_identifier"));
        }
    }
    Ok(found)
}

/// Standard SHA-256 integrity identity; this does not establish semantic truth.
pub fn source_digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl AlignmentDocument {
    /// Bounded JSON parsing with strict fields, schema and reference validation.
    pub fn from_json(input: &str) -> Result<Self, ContractError> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(ContractError::new("input_too_large"));
        }
        let document: Self =
            serde_json::from_str(input).map_err(|_| ContractError::new("invalid_json_contract"))?;
        document.validate()?;
        Ok(document)
    }

    /// Validate structure without claiming that declared source bytes were observed.
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ContractError::new("unsupported_schema_version"));
        }
        let counts = [
            self.frameworks.len(),
            self.editions.len(),
            self.sources.len(),
            self.requirements.len(),
            self.evidence.len(),
            self.assertions.len(),
        ];
        if counts.iter().any(|count| *count > MAX_RECORDS)
            || counts.iter().sum::<usize>() > MAX_RECORDS
        {
            return Err(ContractError::new("record_limit"));
        }
        let frameworks = unique(self.frameworks.iter().map(|record| record.id.as_str()))?;
        let editions = unique(self.editions.iter().map(|record| record.id.as_str()))?;
        let sources = unique(self.sources.iter().map(|record| record.id.as_str()))?;
        let requirements = unique(self.requirements.iter().map(|record| record.id.as_str()))?;
        let evidence = unique(self.evidence.iter().map(|record| record.id.as_str()))?;
        unique(self.assertions.iter().map(|record| record.id.as_str()))?;
        for framework in &self.frameworks {
            text(&framework.label, 4096)?;
        }
        for source in &self.sources {
            text(&source.revision, 256)?;
            digest_text(&source.sha256)?;
            if source.byte_len == 0 || source.byte_len > MAX_SOURCE_BYTES {
                return Err(ContractError::new("source_size_bound"));
            }
        }
        if self
            .sources
            .iter()
            .map(|source| source.byte_len)
            .sum::<u64>()
            > MAX_TOTAL_SOURCE_BYTES
        {
            return Err(ContractError::new("total_source_size_bound"));
        }
        for edition in &self.editions {
            text(&edition.revision, 256)?;
            if !frameworks.contains(edition.framework_id.as_str())
                || !sources.contains(edition.source_id.as_str())
            {
                return Err(ContractError::new("unknown_edition_reference"));
            }
        }
        for requirement in &self.requirements {
            text(&requirement.label, 4096)?;
            if !editions.contains(requirement.edition_id.as_str()) {
                return Err(ContractError::new("unknown_requirement_edition"));
            }
        }
        for span in &self.evidence {
            let requirement = self
                .requirements
                .iter()
                .find(|item| item.id == span.requirement_id)
                .ok_or(ContractError::new("unknown_evidence_requirement"))?;
            let edition = self
                .editions
                .iter()
                .find(|item| item.id == requirement.edition_id)
                .ok_or(ContractError::new("unknown_evidence_edition"))?;
            let source = self
                .sources
                .iter()
                .find(|item| item.id == edition.source_id)
                .ok_or(ContractError::new("unknown_evidence_source"))?;
            if span.edition_id != edition.id || span.source_id != source.id {
                return Err(ContractError::new("evidence_scope_mismatch"));
            }
            digest_text(&span.source_sha256)?;
            digest_text(&span.span_sha256)?;
            if span.source_sha256 != source.sha256 {
                return Err(ContractError::new("evidence_source_mismatch"));
            }
            if span.start >= span.end || span.end > source.byte_len {
                return Err(ContractError::new("invalid_span_bound"));
            }
        }
        for assertion in &self.assertions {
            text(&assertion.method_revision, 256)?;
            digest_text(&assertion.configuration_sha256)?;
            if let Some(revision) = &assertion.model_revision {
                text(revision, 256)?;
            }
            if assertion
                .confidence
                .is_some_and(|score| !score.is_finite() || !(0.0..=1.0).contains(&score))
            {
                return Err(ContractError::new("invalid_confidence"));
            }
            if assertion.source_ids.is_empty()
                || assertion.target_ids.is_empty()
                || assertion.source_ids.len() > MAX_PREMISES
                || assertion.target_ids.len() > MAX_PREMISES
            {
                return Err(ContractError::new("premise_limit"));
            }
            let left = unique(assertion.source_ids.iter().map(String::as_str))?;
            let right = unique(assertion.target_ids.iter().map(String::as_str))?;
            if !left.is_disjoint(&right) {
                return Err(ContractError::new("overlapping_premises"));
            }
            if !left.is_subset(&requirements) || !right.is_subset(&requirements) {
                return Err(ContractError::new("unknown_assertion_premise"));
            }
            if assertion.evidence_sets.len() > MAX_ALTERNATIVES {
                return Err(ContractError::new("evidence_alternative_limit"));
            }
            let mut alternatives = BTreeSet::new();
            for alternative in &assertion.evidence_sets {
                if alternative.is_empty() || alternative.len() > MAX_PREMISES * 2 {
                    return Err(ContractError::new("evidence_set_limit"));
                }
                let span_ids = unique(alternative.iter().map(String::as_str))?;
                if !span_ids.is_subset(&evidence) {
                    return Err(ContractError::new("unknown_evidence_span"));
                }
                if !alternatives.insert(span_ids) {
                    return Err(ContractError::new("duplicate_evidence_alternative"));
                }
            }
        }
        Ok(())
    }

    /// Stable version-1 serialization, preserving direction, text and missingness.
    pub fn normalized_json(&self) -> Result<String, ContractError> {
        self.validate()?;
        let mut normalized = self.clone();
        normalized.frameworks.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.editions.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.sources.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.requirements.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.evidence.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.assertions.sort_by(|a, b| a.id.cmp(&b.id));
        for assertion in &mut normalized.assertions {
            assertion.source_ids.sort();
            assertion.target_ids.sort();
            for alternative in &mut assertion.evidence_sets {
                alternative.sort();
            }
            assertion.evidence_sets.sort();
            if assertion.confidence == Some(0.0) {
                assertion.confidence = Some(0.0);
            }
        }
        let json = serde_json::to_string(&normalized)
            .map_err(|_| ContractError::new("serialization_failed"))?;
        if json.len() > MAX_INPUT_BYTES {
            return Err(ContractError::new("output_too_large"));
        }
        Ok(json)
    }

    /// Exact normalized document identity for downstream snapshot checks.
    pub fn digest(&self) -> Result<String, ContractError> {
        Ok(source_digest(self.normalized_json()?.as_bytes()))
    }
}
