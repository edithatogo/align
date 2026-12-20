//! Bounded evaluation of a frozen directional-support question.
//!
//! These counts describe supplied references and observations. Declared label
//! provenance is not authenticated here, and no result grants scientific authority.
use crate::contracts::{ContractError, MAX_INPUT_BYTES, digest_text, identifier, source_digest};
use crate::graph::Ratio;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_CASES: usize = 10_000;
pub const MAX_THRESHOLDS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Partition {
    Development,
    Calibration,
    Evaluation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceLabel {
    Supported,
    Unsupported,
    Unknown,
    Disagreement,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelOrigin {
    IndependentReview,
    Synthetic,
    ModelGenerated,
}

/// Public-safe reference identity; actual authentication remains with the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelProvenance {
    pub origin: LabelOrigin,
    pub record_id: String,
    pub producer_revision: String,
    pub reviewer_id: Option<String>,
}

/// One predeclared directional question, grouped before any method is compared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationCase {
    pub id: String,
    pub group_id: String,
    pub source_family: String,
    pub edition_id: String,
    pub content_sha256: String,
    pub partition: Partition,
    pub label: ReferenceLabel,
    pub provenance: LabelProvenance,
}

/// Local input manifest linked by the canonical research envelope, not a receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationDataset {
    pub schema_version: u32,
    pub protocol_id: String,
    pub method_revisions: Vec<String>,
    pub seed: u64,
    pub cases: Vec<EvaluationCase>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SplitInventory {
    pub partitions: BTreeMap<Partition, usize>,
    pub groups: usize,
    pub source_families: usize,
    pub editions: usize,
    pub content_identities: usize,
}

fn error(code: &'static str) -> ContractError {
    ContractError::new(code)
}

fn same_partition<'a>(
    seen: &mut BTreeMap<&'a str, Partition>,
    key: &'a str,
    partition: Partition,
) -> Result<(), ContractError> {
    if seen
        .insert(key, partition)
        .is_some_and(|old| old != partition)
    {
        return Err(error("evaluation_partition_leakage"));
    }
    Ok(())
}

impl EvaluationDataset {
    /// Parse a bounded strict manifest and audit its declared partitions.
    pub fn from_json(input: &str) -> Result<Self, ContractError> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(error("evaluation_input_limit"));
        }
        let dataset: Self =
            serde_json::from_str(input).map_err(|_| error("invalid_evaluation_json"))?;
        dataset.validate()?;
        Ok(dataset)
    }

    /// Reject shared group, family, edition or exact-content identities across splits.
    /// Near-duplicate text and semantic leakage still require external review.
    pub fn validate(&self) -> Result<SplitInventory, ContractError> {
        if self.schema_version != 1 || self.cases.is_empty() || self.cases.len() > MAX_CASES {
            return Err(error("invalid_evaluation_dataset"));
        }
        identifier(&self.protocol_id)?;
        if self.method_revisions.is_empty() || self.method_revisions.len() > 8 {
            return Err(error("evaluation_method_limit"));
        }
        let mut methods = BTreeSet::new();
        for method in &self.method_revisions {
            identifier(method)?;
            if !methods.insert(method.as_str()) {
                return Err(error("duplicate_evaluation_method"));
            }
        }
        let mut ids = BTreeSet::new();
        let mut groups = BTreeMap::new();
        let mut families = BTreeMap::new();
        let mut editions = BTreeMap::new();
        let mut contents = BTreeMap::new();
        let mut partitions = BTreeMap::new();
        for case in &self.cases {
            for value in [
                &case.id,
                &case.group_id,
                &case.source_family,
                &case.edition_id,
                &case.provenance.record_id,
                &case.provenance.producer_revision,
            ] {
                identifier(value)?;
            }
            digest_text(&case.content_sha256)?;
            if !ids.insert(case.id.as_str()) {
                return Err(error("duplicate_evaluation_case"));
            }
            if let Some(reviewer) = &case.provenance.reviewer_id {
                identifier(reviewer)?;
            }
            if case.provenance.origin == LabelOrigin::IndependentReview
                && (case.provenance.reviewer_id.is_none()
                    || methods.contains(case.provenance.producer_revision.as_str()))
            {
                return Err(error("independent_label_provenance_required"));
            }
            same_partition(&mut groups, &case.group_id, case.partition)?;
            same_partition(&mut families, &case.source_family, case.partition)?;
            same_partition(&mut editions, &case.edition_id, case.partition)?;
            same_partition(&mut contents, &case.content_sha256, case.partition)?;
            *partitions.entry(case.partition).or_insert(0) += 1;
        }
        if partitions.len() != 3 {
            return Err(error("evaluation_empty_partition"));
        }
        Ok(SplitInventory {
            partitions,
            groups: groups.len(),
            source_families: families.len(),
            editions: editions.len(),
            content_identities: contents.len(),
        })
    }

    /// Order-independent input identity; changing a split, method or label changes it.
    pub fn digest(&self) -> Result<String, ContractError> {
        self.validate()?;
        let mut normalized = self.clone();
        normalized.cases.sort_by(|a, b| a.id.cmp(&b.id));
        normalized.method_revisions.sort();
        let bytes = serde_json::to_vec(&normalized).map_err(|_| error("serialization_failed"))?;
        Ok(source_digest(&bytes))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictionState {
    PredictedSupport,
    PredictedNoSupport,
    Abstained,
    Unavailable,
    Failed,
    TimedOut,
    Cancelled,
    UnsupportedInput,
}

impl PredictionState {
    fn answered(self) -> bool {
        matches!(self, Self::PredictedSupport | Self::PredictedNoSupport)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceObservation {
    pub elapsed_millis: Option<u64>,
    pub peak_memory_bytes: Option<u64>,
    pub reviewer_millis: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prediction {
    pub case_id: String,
    pub state: PredictionState,
    pub confidence: Option<f64>,
    pub resources: ResourceObservation,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ResourceSummary {
    pub observed_elapsed_millis: u64,
    pub missing_elapsed: usize,
    pub observed_peak_memory_bytes: Option<u64>,
    pub missing_peak_memory: usize,
    pub observed_reviewer_millis: u64,
    pub missing_reviewer_time: usize,
}

impl ResourceSummary {
    fn add(&mut self, value: &ResourceObservation) -> Result<(), ContractError> {
        if let Some(elapsed) = value.elapsed_millis {
            self.observed_elapsed_millis = self
                .observed_elapsed_millis
                .checked_add(elapsed)
                .ok_or(error("evaluation_resource_overflow"))?;
        } else {
            self.missing_elapsed += 1;
        }
        if let Some(peak) = value.peak_memory_bytes {
            self.observed_peak_memory_bytes =
                Some(self.observed_peak_memory_bytes.unwrap_or(0).max(peak));
        } else {
            self.missing_peak_memory += 1;
        }
        if let Some(review) = value.reviewer_millis {
            self.observed_reviewer_millis = self
                .observed_reviewer_millis
                .checked_add(review)
                .ok_or(error("evaluation_resource_overflow"))?;
        } else {
            self.missing_reviewer_time += 1;
        }
        Ok(())
    }
}

/// Binary counts for the protocol's directional-support question.
/// Recall uses every positive reference, including referred/unavailable positives.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvaluationSummary {
    pub dataset_sha256: String,
    pub method_revision: String,
    pub partition: Partition,
    pub threshold: f64,
    pub population: usize,
    pub labels: BTreeMap<ReferenceLabel, usize>,
    pub provenance: BTreeMap<LabelOrigin, usize>,
    pub execution: BTreeMap<PredictionState, usize>,
    pub labeled: usize,
    pub answered_labeled: usize,
    pub answered_unscorable: usize,
    pub abstained_total: usize,
    pub below_threshold: usize,
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
    pub abstained_positive: usize,
    pub abstained_negative: usize,
    pub coverage: Option<Ratio>,
    pub risk: Option<Ratio>,
    pub exactness: Option<Ratio>,
    pub precision: Option<Ratio>,
    pub recall: Option<Ratio>,
    pub resources: ResourceSummary,
}

fn fraction(numerator: usize, denominator: usize) -> Option<Ratio> {
    (denominator != 0).then_some(Ratio {
        numerator,
        denominator,
    })
}

fn probability(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

/// Evaluate a complete result inventory. Missing outputs must be explicit states.
pub fn evaluate(
    dataset: &EvaluationDataset,
    method_revision: &str,
    predictions: &[Prediction],
    partition: Partition,
    threshold: f64,
) -> Result<EvaluationSummary, ContractError> {
    let dataset_sha256 = dataset.digest()?;
    if !probability(threshold)
        || !dataset
            .method_revisions
            .iter()
            .any(|method| method == method_revision)
        || predictions.len() > MAX_CASES
    {
        return Err(error("invalid_evaluation_parameters"));
    }
    let cases: BTreeMap<_, _> = dataset
        .cases
        .iter()
        .filter(|case| case.partition == partition)
        .map(|case| (case.id.as_str(), case))
        .collect();
    let mut observed = BTreeMap::new();
    for prediction in predictions {
        if !cases.contains_key(prediction.case_id.as_str())
            || observed
                .insert(prediction.case_id.as_str(), prediction)
                .is_some()
        {
            return Err(error("prediction_inventory_mismatch"));
        }
        match (prediction.state.answered(), prediction.confidence) {
            (true, Some(score)) if probability(score) => {}
            (false, None) => {}
            _ => return Err(error("invalid_prediction_confidence")),
        }
    }
    if observed.len() != cases.len() {
        return Err(error("prediction_inventory_mismatch"));
    }
    let mut result = EvaluationSummary {
        dataset_sha256,
        method_revision: method_revision.to_owned(),
        partition,
        threshold,
        population: cases.len(),
        labels: BTreeMap::new(),
        provenance: BTreeMap::new(),
        execution: BTreeMap::new(),
        labeled: 0,
        answered_labeled: 0,
        answered_unscorable: 0,
        abstained_total: 0,
        below_threshold: 0,
        true_positive: 0,
        false_positive: 0,
        true_negative: 0,
        false_negative: 0,
        abstained_positive: 0,
        abstained_negative: 0,
        coverage: None,
        risk: None,
        exactness: None,
        precision: None,
        recall: None,
        resources: ResourceSummary::default(),
    };
    for (id, case) in cases {
        let prediction = observed[id];
        *result.labels.entry(case.label).or_insert(0) += 1;
        *result.provenance.entry(case.provenance.origin).or_insert(0) += 1;
        *result.execution.entry(prediction.state).or_insert(0) += 1;
        result.resources.add(&prediction.resources)?;
        let answered = prediction.state.answered()
            && prediction
                .confidence
                .is_some_and(|score| score >= threshold);
        if !answered {
            result.abstained_total += 1;
            if prediction.state.answered() {
                result.below_threshold += 1;
            }
        }
        match case.label {
            ReferenceLabel::Supported | ReferenceLabel::Unsupported => {
                result.labeled += 1;
                let positive = case.label == ReferenceLabel::Supported;
                if answered {
                    result.answered_labeled += 1;
                    match (
                        positive,
                        prediction.state == PredictionState::PredictedSupport,
                    ) {
                        (true, true) => result.true_positive += 1,
                        (false, true) => result.false_positive += 1,
                        (false, false) => result.true_negative += 1,
                        (true, false) => result.false_negative += 1,
                    }
                } else if positive {
                    result.abstained_positive += 1;
                } else {
                    result.abstained_negative += 1;
                }
            }
            _ if answered => result.answered_unscorable += 1,
            _ => {}
        }
    }
    result.coverage = fraction(result.answered_labeled, result.labeled);
    result.risk = fraction(
        result.false_positive + result.false_negative,
        result.answered_labeled,
    );
    result.exactness = fraction(
        result.true_positive + result.true_negative,
        result.answered_labeled,
    );
    result.precision = fraction(
        result.true_positive,
        result.true_positive + result.false_positive,
    );
    result.recall = fraction(
        result.true_positive,
        result.true_positive + result.false_negative + result.abstained_positive,
    );
    Ok(result)
}

/// Thresholds are caller-predeclared, strictly increasing and bounded.
/// Each point retains the complete denominator and failure inventory.
pub fn risk_coverage(
    dataset: &EvaluationDataset,
    method_revision: &str,
    predictions: &[Prediction],
    partition: Partition,
    thresholds: &[f64],
) -> Result<Vec<EvaluationSummary>, ContractError> {
    if thresholds.is_empty()
        || thresholds.len() > MAX_THRESHOLDS
        || thresholds.iter().any(|value| !probability(*value))
        || thresholds.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err(error("invalid_evaluation_thresholds"));
    }
    thresholds
        .iter()
        .map(|threshold| evaluate(dataset, method_revision, predictions, partition, *threshold))
        .collect()
}

/// Choose only on the calibration partition; evaluation results cannot be supplied.
/// This is empirical referral selection, not a conformal or safety guarantee.
pub fn calibrate(
    dataset: &EvaluationDataset,
    method_revision: &str,
    predictions: &[Prediction],
    thresholds: &[f64],
    max_risk: f64,
    min_coverage: f64,
) -> Result<Option<EvaluationSummary>, ContractError> {
    if !probability(max_risk) || !probability(min_coverage) {
        return Err(error("invalid_calibration_parameters"));
    }
    let curve = risk_coverage(
        dataset,
        method_revision,
        predictions,
        Partition::Calibration,
        thresholds,
    )?;
    Ok(curve.into_iter().find(|point| {
        let value = |ratio: &Ratio| ratio.numerator as f64 / ratio.denominator as f64;
        point
            .risk
            .as_ref()
            .is_some_and(|risk| value(risk) <= max_risk)
            && point
                .coverage
                .as_ref()
                .is_some_and(|coverage| value(coverage) >= min_coverage)
    }))
}

/// In-process attempt identity bookkeeping for the existing canonical envelope.
/// The caller must run the pinned research_evidence.py verifier first. This type
/// neither verifies its schema/definition hash nor replaces durable run envelopes.
#[derive(Debug, Clone)]
pub struct ExperimentAttempts {
    run_id: String,
    attempt_ids: BTreeSet<String>,
}

impl ExperimentAttempts {
    pub fn for_canonical_run(run_id: &str) -> Result<Self, ContractError> {
        let digest = run_id
            .strip_prefix("sha256:")
            .ok_or(error("invalid_research_run_identity"))?;
        digest_text(digest)?;
        if digest.bytes().all(|byte| byte == b'0') {
            return Err(error("invalid_research_run_identity"));
        }
        Ok(Self {
            run_id: run_id.to_owned(),
            attempt_ids: BTreeSet::new(),
        })
    }

    pub fn record(&mut self, run_id: &str, attempt_id: &str) -> Result<(), ContractError> {
        identifier(attempt_id)?;
        if attempt_id.contains(':') || self.attempt_ids.len() >= MAX_CASES {
            return Err(error("invalid_research_attempt_identity"));
        }
        if run_id != self.run_id {
            return Err(error("research_definition_changed"));
        }
        if !self.attempt_ids.insert(attempt_id.to_owned()) {
            return Err(error("duplicate_research_attempt"));
        }
        Ok(())
    }

    pub fn attempt_ids(&self) -> &BTreeSet<String> {
        &self.attempt_ids
    }
}
