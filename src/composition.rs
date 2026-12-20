//! Bounded documentary AND/OR evaluation with explicit responsibility and authority.
//!
//! Observations are host-supplied assumptions, not proofs of their underlying claims.
//! Results explain those assumptions and cannot construct a reviewed selection.

use crate::contracts::{AlignmentDocument, ContractError, identifier};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// Independent positive and negative support; a contradiction is retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Truth {
    Unknown,
    Supported,
    Refuted,
    Contradictory,
}

impl Truth {
    fn bits(self) -> (bool, bool) {
        match self {
            Self::Unknown => (false, false),
            Self::Supported => (true, false),
            Self::Refuted => (false, true),
            Self::Contradictory => (true, true),
        }
    }

    fn from_bits(positive: bool, negative: bool) -> Self {
        match (positive, negative) {
            (false, false) => Self::Unknown,
            (true, false) => Self::Supported,
            (false, true) => Self::Refuted,
            (true, true) => Self::Contradictory,
        }
    }
}

/// Responsibility and authority are exact caller-defined identifiers, not inferred roles.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Premise {
    pub requirement_id: String,
    pub responsibility: String,
    pub authority: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub premise: Premise,
    pub truth: Truth,
}

/// Disjunction of nonempty conjunctions. Nesting and a generic solver are unnecessary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Compound {
    pub id: String,
    pub alternatives: Vec<Vec<Premise>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Satisfied,
    Unsatisfied,
    Unknown,
    Timeout,
    ResourceExhausted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Explanation {
    pub schema_version: u32,
    pub document_digest: String,
    pub compound_id: String,
    pub outcome: Outcome,
    /// Absent when execution did not finish. A partial computation is not a truth value.
    pub truth: Option<Truth>,
    pub missing: Vec<Premise>,
    pub contradictions: Vec<Premise>,
    /// Smallest wholly supported provided alternative; no new premises are inferred.
    pub witness: Vec<Premise>,
    pub work: usize,
}

const MAX_ALTERNATIVES: usize = 64;
const MAX_PREMISES: usize = 512;

/// Evaluate a fixed documentary compound. A deadline bounds an actual run; None is
/// the deterministic offline path. The work allowance can only tighten the ceiling.
pub fn evaluate(
    document: &AlignmentDocument,
    compound: &Compound,
    observations: &[Observation],
    max_work: usize,
    deadline: Option<Instant>,
) -> Result<Explanation, ContractError> {
    let document_digest = document.digest()?;
    identifier(&compound.id)?;
    if compound.alternatives.is_empty()
        || compound.alternatives.len() > MAX_ALTERNATIVES
        || observations.len() > MAX_PREMISES
        || max_work == 0
        || max_work > MAX_PREMISES
    {
        return Err(ContractError::new("composition_limit"));
    }
    let ids: BTreeSet<_> = document
        .requirements
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    let validate = |premise: &Premise| -> Result<(), ContractError> {
        identifier(&premise.requirement_id)?;
        identifier(&premise.responsibility)?;
        identifier(&premise.authority)?;
        if !ids.contains(premise.requirement_id.as_str()) {
            return Err(ContractError::new("unknown_composition_requirement"));
        }
        Ok(())
    };
    let mut facts = BTreeMap::new();
    for observation in observations {
        validate(&observation.premise)?;
        if facts
            .insert(&observation.premise, observation.truth)
            .is_some()
        {
            return Err(ContractError::new("duplicate_observation"));
        }
    }
    // Normalize only unordered alternatives/premises; reject duplicates rather than
    // making repeated premises seem to contribute additional support.
    let mut alternatives = BTreeSet::new();
    let mut total = 0_usize;
    for alternative in &compound.alternatives {
        total = total
            .checked_add(alternative.len())
            .ok_or(ContractError::new("composition_limit"))?;
        if alternative.is_empty() || total > MAX_PREMISES {
            return Err(ContractError::new("composition_limit"));
        }
        let mut canonical = alternative.clone();
        for premise in &canonical {
            validate(premise)?;
        }
        canonical.sort();
        if canonical.windows(2).any(|pair| pair[0] == pair[1]) || !alternatives.insert(canonical) {
            return Err(ContractError::new("duplicate_composition_premise"));
        }
    }
    let mut result = Explanation {
        schema_version: 1,
        document_digest,
        compound_id: compound.id.clone(),
        outcome: Outcome::Unknown,
        truth: None,
        missing: vec![],
        contradictions: vec![],
        witness: vec![],
        work: 0,
    };
    let mut missing = BTreeSet::new();
    let mut contradictions = BTreeSet::new();
    let mut witnesses = vec![];
    let (mut any_support, mut all_refuted) = (false, true);
    for alternative in &alternatives {
        let (mut all_supported, mut any_refuted) = (true, false);
        for premise in alternative {
            if deadline.is_some_and(|limit| Instant::now() >= limit) {
                result.outcome = Outcome::Timeout;
                return Ok(result);
            }
            if result.work == max_work {
                result.outcome = Outcome::ResourceExhausted;
                return Ok(result);
            }
            result.work += 1;
            let truth = facts.get(premise).copied().unwrap_or(Truth::Unknown);
            if truth == Truth::Unknown {
                missing.insert(premise.clone());
            }
            if truth == Truth::Contradictory {
                contradictions.insert(premise.clone());
            }
            let (positive, negative) = truth.bits();
            all_supported &= positive;
            any_refuted |= negative;
        }
        any_support |= all_supported;
        all_refuted &= any_refuted;
        if all_supported && !any_refuted {
            witnesses.push(alternative.clone());
        }
    }
    let truth = Truth::from_bits(any_support, all_refuted);
    result.outcome = match truth {
        Truth::Supported => Outcome::Satisfied,
        Truth::Refuted => Outcome::Unsatisfied,
        Truth::Unknown | Truth::Contradictory => Outcome::Unknown,
    };
    result.truth = Some(truth);
    result.missing = missing.into_iter().collect();
    result.contradictions = contradictions.into_iter().collect();
    witnesses.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    result.witness = witnesses.into_iter().next().unwrap_or_default();
    Ok(result)
}
