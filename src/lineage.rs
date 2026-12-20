//! Immutable bitemporal snapshots, edition links and conservative replay memoisation.
//!
//! The optional cache is disposable. Current source observations and reviewer scopes
//! are rechecked before any reviewed selection is returned, including on a cache hit.

use crate::contracts::{AlignmentDocument, ContractError, digest_text, identifier, source_digest};
use crate::evidence::{
    DecisionHistory, EvidenceContext, ReviewedSelection, TrustedReviewers, assertion_digest,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const MAX_SNAPSHOTS: usize = 64;
const MAX_LINEAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_REPLAY: usize = 512;

#[derive(Debug, Clone)]
pub struct Snapshot {
    id: String,
    effective_at: Option<u64>,
    known_at: u64,
    document: AlignmentDocument,
    digest: String,
    bytes: usize,
}

impl Snapshot {
    pub fn new(
        id: &str,
        effective_at: Option<u64>,
        known_at: u64,
        document: AlignmentDocument,
    ) -> Result<Self, ContractError> {
        identifier(id)?;
        let bytes = document.normalized_json()?;
        Ok(Self {
            id: id.into(),
            effective_at,
            known_at,
            digest: source_digest(bytes.as_bytes()),
            bytes: bytes.len(),
            document,
        })
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn document(&self) -> &AlignmentDocument {
        &self.document
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn effective_at(&self) -> Option<u64> {
        self.effective_at
    }
    pub fn known_at(&self) -> u64 {
        self.known_at
    }
}

#[derive(Debug, Clone, Default)]
pub struct Timeline {
    snapshots: Vec<Snapshot>,
}

impl Timeline {
    /// Append by value. Unknown effective time remains unknown and is not selected
    /// by an effective-time query. Late evidence affects only later known-at views.
    pub fn append(&self, snapshot: Snapshot) -> Result<Self, ContractError> {
        if self.snapshots.len() >= MAX_SNAPSHOTS
            || self.snapshots.iter().map(|s| s.bytes).sum::<usize>() + snapshot.bytes
                > MAX_LINEAGE_BYTES
        {
            return Err(ContractError::new("timeline_limit"));
        }
        if self.snapshots.iter().any(|s| s.id == snapshot.id) {
            return Err(ContractError::new("duplicate_snapshot"));
        }
        if self
            .snapshots
            .last()
            .is_some_and(|s| s.known_at >= snapshot.known_at)
        {
            return Err(ContractError::new("non_increasing_known_time"));
        }
        let mut next = self.clone();
        next.snapshots.push(snapshot);
        Ok(next)
    }
    pub fn snapshots(&self) -> &[Snapshot] {
        &self.snapshots
    }
    pub fn at(&self, effective_at: u64, known_at: u64) -> Option<&Snapshot> {
        self.snapshots
            .iter()
            .filter(|s| s.known_at <= known_at && s.effective_at.is_some_and(|t| t <= effective_at))
            .max_by_key(|s| (s.effective_at, s.known_at))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    Supersession,
    Split,
    Merge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditionLink {
    pub id: String,
    pub kind: LinkKind,
    pub predecessors: Vec<String>,
    pub successors: Vec<String>,
    /// An asserted lineage relationship may remain uncertain; never infer a mapping.
    pub uncertain: bool,
}

/// Validate an explicit acyclic edition incidence graph, including split/merge arity.
pub fn validate_links(timeline: &Timeline, links: &[EditionLink]) -> Result<(), ContractError> {
    if links.len() > MAX_REPLAY {
        return Err(ContractError::new("lineage_link_limit"));
    }
    let editions: BTreeSet<_> = timeline
        .snapshots
        .iter()
        .flat_map(|s| &s.document.editions)
        .map(|e| e.id.as_str())
        .collect();
    let mut ids = BTreeSet::new();
    let mut edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut edge_count = 0_usize;
    for link in links {
        identifier(&link.id)?;
        if !ids.insert(&link.id) {
            return Err(ContractError::new("duplicate_lineage_link"));
        }
        let valid_arity = match link.kind {
            LinkKind::Supersession => link.predecessors.len() == 1 && link.successors.len() == 1,
            LinkKind::Split => link.predecessors.len() == 1 && link.successors.len() >= 2,
            LinkKind::Merge => link.predecessors.len() >= 2 && link.successors.len() == 1,
        };
        if !valid_arity || link.predecessors.len() + link.successors.len() > MAX_REPLAY {
            return Err(ContractError::new("lineage_link_arity"));
        }
        let mut endpoints = BTreeSet::new();
        for endpoint in link.predecessors.iter().chain(&link.successors) {
            if !editions.contains(endpoint.as_str()) || !endpoints.insert(endpoint) {
                return Err(ContractError::new("lineage_endpoint"));
            }
            indegree.entry(endpoint).or_default();
        }
        for from in &link.predecessors {
            for to in &link.successors {
                edge_count += 1;
                if edge_count > MAX_REPLAY * 4 {
                    return Err(ContractError::new("lineage_link_limit"));
                }
                if !edges.entry(from).or_default().insert(to) {
                    return Err(ContractError::new("duplicate_lineage_edge"));
                }
                *indegree.entry(to).or_default() += 1;
            }
        }
    }
    let mut ready: BTreeSet<_> = indegree
        .iter()
        .filter_map(|(id, n)| (*n == 0).then_some(*id))
        .collect();
    let mut seen = 0;
    while let Some(id) = ready.pop_first() {
        seen += 1;
        for to in edges.get(id).into_iter().flatten() {
            let degree = indegree
                .get_mut(to)
                .ok_or(ContractError::new("lineage_endpoint"))?;
            *degree -= 1;
            if *degree == 0 {
                ready.insert(*to);
            }
        }
    }
    if seen != indegree.len() {
        return Err(ContractError::new("lineage_cycle"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChangeReport {
    pub schema_version: u32,
    pub previous_digest: String,
    pub current_digest: String,
    pub added_requirements: Vec<String>,
    pub removed_requirements: Vec<String>,
    pub changed_requirements: Vec<String>,
    pub affected_assertions: Vec<String>,
    /// Notifications always request review; they never transfer old acceptance.
    pub review_required: bool,
}

pub fn difference(
    previous: &AlignmentDocument,
    current: &AlignmentDocument,
) -> Result<ChangeReport, ContractError> {
    let previous_digest = previous.digest()?;
    let current_digest = current.digest()?;
    if previous.assertions.len() > MAX_REPLAY || current.assertions.len() > MAX_REPLAY {
        return Err(ContractError::new("lineage_replay_limit"));
    }
    let old: BTreeMap<_, _> = previous.requirements.iter().map(|r| (&r.id, r)).collect();
    let new: BTreeMap<_, _> = current.requirements.iter().map(|r| (&r.id, r)).collect();
    let mut affected_assertions = vec![];
    let old_ids: BTreeSet<_> = previous.assertions.iter().map(|a| a.id.as_str()).collect();
    let new_ids: BTreeSet<_> = current.assertions.iter().map(|a| a.id.as_str()).collect();
    for id in old_ids.union(&new_ids) {
        if !old_ids.contains(id)
            || !new_ids.contains(id)
            || assertion_digest(previous, id)? != assertion_digest(current, id)?
        {
            affected_assertions.push((*id).to_owned());
        }
    }
    let review_required = previous_digest != current_digest;
    Ok(ChangeReport {
        schema_version: 1,
        previous_digest,
        current_digest,
        added_requirements: new
            .keys()
            .filter(|id| !old.contains_key(*id))
            .map(|id| (*id).clone())
            .collect(),
        removed_requirements: old
            .keys()
            .filter(|id| !new.contains_key(*id))
            .map(|id| (*id).clone())
            .collect(),
        changed_requirements: old
            .iter()
            .filter(|(id, r)| new.get(*id).is_some_and(|value| value != *r))
            .map(|(id, _)| (*id).clone())
            .collect(),
        review_required,
        affected_assertions,
    })
}

#[derive(Debug, Clone, Default)]
pub struct ReplayCache {
    entries: BTreeMap<String, (String, DecisionHistory)>,
}

#[derive(Debug, Clone)]
pub struct ReplayResult {
    pub histories: Vec<DecisionHistory>,
    pub reviewed: ReviewedSelection,
    pub replayed: usize,
    pub reused: usize,
    /// Commit this new value only after the whole operation succeeds.
    pub cache: ReplayCache,
}

fn context_identity(context: &EvidenceContext<'_>) -> Result<String, ContractError> {
    if context.sources.len() > 10_000
        || context.calibrated_assertion_digests.len() > 10_000
        || context.conflicting_assertion_ids.len() > 10_000
        || context.required_review_ids.len() > 10_000
    {
        return Err(ContractError::new("lineage_context_limit"));
    }
    for digest in &context.calibrated_assertion_digests {
        digest_text(digest)?;
    }
    for id in context
        .conflicting_assertion_ids
        .iter()
        .chain(&context.required_review_ids)
    {
        identifier(id)?;
    }
    let mut bytes = 0_usize;
    let mut sources = vec![];
    for (id, source) in &context.sources {
        identifier(id)?;
        if source.text.len() > 16 * 1024 * 1024 || source.revision.len() > 4096 {
            return Err(ContractError::new("lineage_context_limit"));
        }
        bytes = bytes
            .checked_add(source.text.len())
            .ok_or(ContractError::new("lineage_context_limit"))?;
        if bytes > MAX_LINEAGE_BYTES {
            return Err(ContractError::new("lineage_context_limit"));
        }
        sources.push((
            id,
            source_digest(source.text.as_bytes()),
            source.revision,
            source.rights,
        ));
    }
    let serialized = serde_json::to_vec(&(
        sources,
        &context.calibrated_assertion_digests,
        &context.conflicting_assertion_ids,
        &context.required_review_ids,
        context.allow_restricted,
    ))
    .map_err(|_| ContractError::new("serialization_failed"))?;
    Ok(source_digest(&serialized))
}

/// Full replay is obtained by passing None. A cache hit avoids transition replay,
/// not current authority/evidence checks. The cache is process-local and not imported.
pub fn recompute(
    document: &AlignmentDocument,
    context: &EvidenceContext<'_>,
    reviewers: &TrustedReviewers,
    histories: &[DecisionHistory],
    cache: Option<&ReplayCache>,
) -> Result<ReplayResult, ContractError> {
    document.validate()?;
    if histories.len() > MAX_REPLAY || document.assertions.len() > MAX_REPLAY {
        return Err(ContractError::new("lineage_replay_limit"));
    }
    let context_digest = context_identity(context)?;
    let mut next = ReplayCache::default();
    let mut output = vec![];
    let (mut reused, mut replayed) = (0, 0);
    let mut ids = BTreeSet::new();
    for history in histories {
        let id = history.latest().assertion_id();
        if !ids.insert(id) {
            return Err(ContractError::new("duplicate_history"));
        }
        // Missing assertions are deliberately keyed as missing, then replay withdraws
        // their historical review. No acceptance is retained for a removed record.
        let scoped = if document.assertions.iter().any(|a| a.id == id) {
            assertion_digest(document, id)?
        } else {
            "removed_assertion".into()
        };
        let key = source_digest(
            &serde_json::to_vec(&(scoped, &context_digest, history.latest().digest()?))
                .map_err(|_| ContractError::new("serialization_failed"))?,
        );
        let replay = match cache
            .and_then(|c| c.entries.get(id))
            .filter(|(previous, _)| previous == &key)
        {
            Some((_, value)) => {
                reused += 1;
                value.clone()
            }
            None => {
                replayed += 1;
                history.replay(document, context)?
            }
        };
        next.entries.insert(id.into(), (key, replay.clone()));
        output.push(replay);
    }
    output.sort_by(|a, b| a.latest().assertion_id().cmp(b.latest().assertion_id()));
    let reviewed = ReviewedSelection::from_histories(document, context, reviewers, &output)?;
    Ok(ReplayResult {
        histories: output,
        reviewed,
        replayed,
        reused,
        cache: next,
    })
}
