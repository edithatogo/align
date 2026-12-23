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

const MAX_SAMPLE_CANDIDATES: usize = 10_000;
const MAX_REVIEWER_RECORDS: usize = 20_000;
const MAX_STRATUM_BYTES: usize = 256;

fn bounded_nonempty(
    value: &str,
    max_bytes: usize,
    code: &'static str,
) -> Result<(), ContractError> {
    if value.trim().is_empty() || value.len() > max_bytes || value.chars().any(char::is_control) {
        return Err(error(code));
    }
    Ok(())
}

/// Candidate assertion and stratum label for deterministic adjudication sampling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SamplingCandidate {
    pub assertion_id: String,
    pub stratum: String,
}

/// Per-stratum frame and sample counts emitted by [`stratified_sample`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StratumCount {
    pub stratum: String,
    pub frame_count: usize,
    pub sample_count: usize,
}

/// Reproducible, reviewer-neutral stratified sampling frame without replacement.
///
/// This is a sampling frame only; it allocates no human reviewers and captures no judgements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SamplingFrame {
    pub seed: String,
    pub per_stratum_quota: usize,
    pub frame_candidates: usize,
    pub selected_ids: Vec<String>,
    pub strata: Vec<StratumCount>,
    pub human_reviewers_allocated: bool,
    pub human_judgements_captured: usize,
}

/// Select a deterministic stratified sample without replacement ranked by SHA-256(`seed\0assertion_id`).
pub fn stratified_sample(
    candidates: &[SamplingCandidate],
    per_stratum_quota: usize,
    seed: &str,
) -> Result<SamplingFrame, ContractError> {
    if per_stratum_quota == 0
        || per_stratum_quota > MAX_SAMPLE_CANDIDATES
        || candidates.len() > MAX_SAMPLE_CANDIDATES
    {
        return Err(error("sampling_invalid_bounds"));
    }
    bounded_nonempty(seed, MAX_STRATUM_BYTES, "sampling_invalid_seed")?;
    let mut seen_ids = BTreeSet::new();
    let mut by_stratum: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for candidate in candidates {
        bounded_nonempty(
            &candidate.assertion_id,
            MAX_STRATUM_BYTES,
            "sampling_invalid_candidate",
        )?;
        bounded_nonempty(
            &candidate.stratum,
            MAX_STRATUM_BYTES,
            "sampling_invalid_stratum",
        )?;
        if !seen_ids.insert(candidate.assertion_id.as_str()) {
            return Err(error("sampling_duplicate_candidate"));
        }
        by_stratum
            .entry(candidate.stratum.as_str())
            .or_default()
            .push(candidate.assertion_id.as_str());
    }
    let mut selected_pairs: Vec<(&str, &str)> = Vec::new();
    let mut strata = Vec::with_capacity(by_stratum.len());
    for (stratum, ids) in by_stratum {
        let frame_count = ids.len();
        let mut ranked: Vec<(String, &str)> = ids
            .into_iter()
            .map(|id| {
                let mut key = String::with_capacity(seed.len() + 1 + id.len());
                key.push_str(seed);
                key.push('\0');
                key.push_str(id);
                (source_digest(key.as_bytes()), id)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        let sample_count = ranked.len().min(per_stratum_quota);
        for (_, id) in ranked.into_iter().take(sample_count) {
            selected_pairs.push((stratum, id));
        }
        strata.push(StratumCount {
            stratum: stratum.to_owned(),
            frame_count,
            sample_count,
        });
    }
    selected_pairs.sort();
    let selected_ids = selected_pairs
        .into_iter()
        .map(|(_, id)| id.to_owned())
        .collect();
    tracing::debug!(
        frame_candidates = candidates.len(),
        strata = strata.len(),
        per_stratum_quota,
        "align.evaluation.stratified_sample"
    );
    Ok(SamplingFrame {
        seed: seed.to_owned(),
        per_stratum_quota,
        frame_candidates: candidates.len(),
        selected_ids,
        strata,
        human_reviewers_allocated: false,
        human_judgements_captured: 0,
    })
}

/// Decision value recorded by a reviewer for agreement analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewerDecision {
    Accept,
    Reject,
    Uncertain,
}

/// Declared origin of a reviewer record; automated origins are always excluded from human pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewOrigin {
    ClaimedHuman,
    Automated,
}

/// Single declared reviewer decision bound to a source locator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewerRecord {
    pub assertion_id: String,
    pub reviewer_id: String,
    pub source_locator: String,
    pub decision: ReviewerDecision,
    pub origin: ReviewOrigin,
}

/// Conservative status of a reviewer-agreement summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgreementStatus {
    BlockedNoIndependentPairs,
    InsufficientPairsForReliability,
    KappaUndefinedDegenerateMarginals,
    ProvisionalAgreementEstimateNotAdjudication,
}

/// Conservative reviewer disagreement and nominal Cohen's kappa summary.
///
/// Never validates assertions, authenticates reviewer identities or resolves disagreements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewerAgreementReport {
    pub status: AgreementStatus,
    pub reviewer_identity_cryptographically_verified: bool,
    pub independent_authorisation_verified: bool,
    pub validated_count: usize,
    pub candidate_count: usize,
    pub paired_count: usize,
    pub reviewed_unique_count: usize,
    pub unreviewed_count: usize,
    pub incomplete_ids: Vec<String>,
    pub excluded_automated_ids: Vec<String>,
    pub disagreement_ids: Vec<String>,
    pub observed_agreement: Option<Ratio>,
    pub expected_chance_agreement: Option<Ratio>,
    pub cohens_kappa: Option<f64>,
}

/// Summarize claimed human reviewer pairs conservatively, excluding any assertion with automated provenance.
pub fn reviewer_agreement(
    records: &[ReviewerRecord],
    candidate_count: usize,
) -> Result<ReviewerAgreementReport, ContractError> {
    if records.len() > MAX_REVIEWER_RECORDS {
        return Err(error("agreement_invalid_bounds"));
    }
    let mut by_assertion: BTreeMap<&str, Vec<&ReviewerRecord>> = BTreeMap::new();
    for record in records {
        bounded_nonempty(
            &record.assertion_id,
            MAX_STRATUM_BYTES,
            "agreement_invalid_record",
        )?;
        bounded_nonempty(
            &record.reviewer_id,
            MAX_STRATUM_BYTES,
            "agreement_invalid_record",
        )?;
        bounded_nonempty(
            &record.source_locator,
            MAX_STRATUM_BYTES,
            "agreement_invalid_record",
        )?;
        by_assertion
            .entry(record.assertion_id.as_str())
            .or_default()
            .push(record);
    }
    let reviewed_unique_count = by_assertion.len();
    if reviewed_unique_count > candidate_count {
        return Err(error("agreement_denominator_exceeded"));
    }
    let mut pairs: Vec<(&str, ReviewerDecision, ReviewerDecision)> = Vec::new();
    let mut canonical_pair: Option<(&str, &str)> = None;
    let mut excluded_automated_ids = Vec::new();
    let mut incomplete_ids = Vec::new();
    for (assertion_id, mut rows) in by_assertion {
        let mut reviewers = BTreeSet::new();
        for row in &rows {
            if !reviewers.insert(row.reviewer_id.as_str()) {
                return Err(error("agreement_duplicate_reviewer"));
            }
        }
        if rows.len() > 2 {
            return Err(error("agreement_too_many_reviewers"));
        }
        if rows.iter().any(|row| row.origin == ReviewOrigin::Automated) {
            excluded_automated_ids.push(assertion_id.to_owned());
            continue;
        }
        if rows.len() != 2 {
            incomplete_ids.push(assertion_id.to_owned());
            continue;
        }
        rows.sort_by(|a, b| a.reviewer_id.cmp(&b.reviewer_id));
        let pair_ids = (rows[0].reviewer_id.as_str(), rows[1].reviewer_id.as_str());
        if let Some(expected) = canonical_pair {
            if pair_ids != expected {
                return Err(error("agreement_inconsistent_reviewer_pair"));
            }
        } else {
            canonical_pair = Some(pair_ids);
        }
        pairs.push((assertion_id, rows[0].decision, rows[1].decision));
    }
    let paired_count = pairs.len();
    let mut disagreement_ids = Vec::new();
    let mut agreed = 0usize;
    for &(assertion_id, a, b) in &pairs {
        if a == b {
            agreed += 1;
        } else {
            disagreement_ids.push(assertion_id.to_owned());
        }
    }
    let observed_agreement = fraction(agreed, paired_count);
    let (expected_chance_agreement, cohens_kappa) = if paired_count >= 2 {
        let mut first = [0usize; 3];
        let mut second = [0usize; 3];
        let slot = |decision: ReviewerDecision| match decision {
            ReviewerDecision::Accept => 0,
            ReviewerDecision::Reject => 1,
            ReviewerDecision::Uncertain => 2,
        };
        for &(_, a, b) in &pairs {
            first[slot(a)] += 1;
            second[slot(b)] += 1;
        }
        let exp_num = first[0]
            .checked_mul(second[0])
            .and_then(|v| v.checked_add(first[1].checked_mul(second[1])?))
            .and_then(|v| v.checked_add(first[2].checked_mul(second[2])?))
            .ok_or(error("agreement_counter_overflow"))?;
        let exp_den = paired_count
            .checked_mul(paired_count)
            .ok_or(error("agreement_counter_overflow"))?;
        let expected_ratio = Some(Ratio {
            numerator: exp_num,
            denominator: exp_den,
        });
        let kappa = if exp_num < exp_den {
            let obs = agreed as f64 / paired_count as f64;
            let exp = exp_num as f64 / exp_den as f64;
            Some((((obs - exp) / (1.0 - exp)) * 1_000_000.0).round() / 1_000_000.0)
        } else {
            None
        };
        (expected_ratio, kappa)
    } else {
        (None, None)
    };
    let status = if paired_count == 0 {
        AgreementStatus::BlockedNoIndependentPairs
    } else if paired_count == 1 {
        AgreementStatus::InsufficientPairsForReliability
    } else if cohens_kappa.is_none() {
        AgreementStatus::KappaUndefinedDegenerateMarginals
    } else {
        AgreementStatus::ProvisionalAgreementEstimateNotAdjudication
    };
    tracing::debug!(
        candidate_count,
        paired_count,
        excluded_automated = excluded_automated_ids.len(),
        incomplete = incomplete_ids.len(),
        "align.evaluation.reviewer_agreement"
    );
    Ok(ReviewerAgreementReport {
        status,
        reviewer_identity_cryptographically_verified: false,
        independent_authorisation_verified: false,
        validated_count: 0,
        candidate_count,
        paired_count,
        reviewed_unique_count,
        unreviewed_count: candidate_count - reviewed_unique_count,
        incomplete_ids,
        excluded_automated_ids,
        disagreement_ids,
        observed_agreement,
        expected_chance_agreement,
        cohens_kappa,
    })
}
