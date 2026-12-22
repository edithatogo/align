//! Bounded incidence traversal and exact documentary coverage.
//!
//! Navigation is structural. Neither a path nor a count establishes equivalence.
use crate::contracts::{AlignmentDocument, Applicability, Availability, ContractError, Relation};
use crate::evidence::ReviewedSelection;
use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Direction of structural navigation; reverse does not reverse entailment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Reverse,
}

/// Explicit work, output and depth bounds. Exhaustion is an error, not empty success.
#[derive(Debug, Clone, Copy)]
pub struct TraversalLimits {
    pub max_work: usize,
    pub max_requirements: usize,
    pub max_depth: usize,
}
impl Default for TraversalLimits {
    fn default() -> Self {
        Self {
            max_work: 100_000,
            max_requirements: 10_000,
            max_depth: 128,
        }
    }
}

/// Sorted structural reachability, with the assertions actually activated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reachability {
    pub requirement_ids: Vec<String>,
    pub assertion_ids: Vec<String>,
    pub depths: BTreeMap<String, usize>,
    pub work: usize,
}

fn error(code: &'static str) -> ContractError {
    ContractError::new(code)
}
fn spend(work: &mut usize, amount: usize, limit: usize) -> Result<(), ContractError> {
    *work = work
        .checked_add(amount)
        .ok_or_else(|| error("graph_work_limit"))?;
    if *work > limit {
        return Err(error("graph_work_limit"));
    }
    Ok(())
}

/// Traverse directed N:M assertions only after **all** premises are reached.
///
/// Input seeds and results are sets. Relation selection is explicit. Cycles and
/// parallel assertions terminate, and IDs determine deterministic tie-breaking.
pub fn traverse(
    document: &AlignmentDocument,
    seeds: &[&str],
    relations: &[Relation],
    direction: Direction,
    limits: TraversalLimits,
) -> Result<Reachability, ContractError> {
    document.validate()?;
    if seeds.is_empty()
        || seeds.len() > limits.max_requirements
        || relations.is_empty()
        || relations.len() > 4
        || limits.max_work == 0
        || limits.max_work > 10_000_000
        || limits.max_requirements == 0
        || limits.max_requirements > 10_000
        || limits.max_depth > 10_000
    {
        return Err(error("graph_invalid_bounds"));
    }
    let known: BTreeSet<&str> = document
        .requirements
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    let mut depths: BTreeMap<String, usize> = BTreeMap::new();
    let mut queue = BTreeSet::new();
    for seed in seeds {
        if !known.contains(seed) {
            return Err(error("graph_unknown_requirement"));
        }
        depths.insert((*seed).to_string(), 0);
        queue.insert((0usize, (*seed).to_string()));
    }
    if depths.len() > limits.max_requirements {
        return Err(error("graph_output_limit"));
    }
    let mut edges: Vec<_> = document
        .assertions
        .iter()
        .filter(|a| relations.contains(&a.relation))
        .collect();
    edges.sort_by(|a, b| a.id.cmp(&b.id));
    let sides = |index: usize| {
        let edge = edges[index];
        match direction {
            Direction::Forward => (&edge.source_ids, &edge.target_ids),
            Direction::Reverse => (&edge.target_ids, &edge.source_ids),
        }
    };
    let mut remaining = Vec::with_capacity(edges.len());
    let mut dependents: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut work = 0;
    for index in 0..edges.len() {
        let (premises, targets) = sides(index);
        spend(&mut work, premises.len() + targets.len(), limits.max_work)?;
        remaining.push(premises.len());
        for premise in premises {
            dependents.entry(premise.as_str()).or_default().push(index);
        }
    }
    let mut activated = BTreeSet::new();
    while let Some((depth, node)) = queue.pop_first() {
        spend(&mut work, 1, limits.max_work)?;
        for &index in dependents.get(node.as_str()).into_iter().flatten() {
            spend(&mut work, 1, limits.max_work)?;
            remaining[index] -= 1;
            if remaining[index] != 0 {
                continue;
            }
            activated.insert(edges[index].id.clone());
            let (_, targets) = sides(index);
            for target in targets {
                spend(&mut work, 1, limits.max_work)?;
                if depths.contains_key(target) {
                    continue;
                }
                if depth >= limits.max_depth {
                    return Err(error("graph_depth_limit"));
                }
                if depths.len() >= limits.max_requirements {
                    return Err(error("graph_output_limit"));
                }
                depths.insert(target.clone(), depth + 1);
                queue.insert((depth + 1, target.clone()));
            }
        }
    }
    tracing::debug!(
        direction = ?direction,
        seed_count = seeds.len(),
        reached_count = depths.len(),
        activated_count = activated.len(),
        work,
        "align.graph.traverse"
    );
    Ok(Reachability {
        requirement_ids: depths.keys().cloned().collect(),
        assertion_ids: activated.into_iter().collect(),
        depths,
        work,
    })
}

/// Exact fraction; an empty assessable population is represented by `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ratio {
    pub numerator: usize,
    pub denominator: usize,
}

/// Counts partition the target inventory; lists retain every missing/gap ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverageSummary {
    pub schema_version: u32,
    pub document_sha256: String,
    pub source_edition_id: String,
    pub target_edition_id: String,
    pub source_inventory: usize,
    pub target_inventory: usize,
    pub eligible: usize,
    pub full: Vec<String>,
    pub partial: Vec<String>,
    pub unresolved: Vec<String>,
    pub unmatched: Vec<String>,
    pub inapplicable: Vec<String>,
    pub missing: Vec<String>,
    pub unknown: Vec<String>,
    pub negative: Vec<String>,
    pub full_fraction: Option<Ratio>,
}
impl CoverageSummary {
    /// Every assessable target without full reviewed coverage, in stable order.
    pub fn gap_ids(&self) -> Vec<String> {
        let mut ids: Vec<_> = self
            .partial
            .iter()
            .chain(&self.unresolved)
            .chain(&self.unmatched)
            .cloned()
            .collect();
        ids.sort();
        ids
    }
}

/// Compute coverage from current validated documentary reviews, never graph paths.
///
/// Only applicable, present targets enter the denominator. Inapplicable, missing,
/// unknown and explicitly negative inventory remain separate. Full and partial
/// mappings require every source premise to belong to the selected source edition
/// and be applicable/present. Partial credit is not converted to a fabricated weight.
pub fn coverage(
    document: &AlignmentDocument,
    reviewed: &ReviewedSelection,
    source_edition_id: &str,
    target_edition_id: &str,
) -> Result<CoverageSummary, ContractError> {
    document.validate()?;
    let reviewed_ids = reviewed.checked_ids_for(document)?;
    if !document.editions.iter().any(|e| e.id == source_edition_id)
        || !document.editions.iter().any(|e| e.id == target_edition_id)
    {
        return Err(error("coverage_unknown_edition"));
    }
    let requirements: BTreeMap<_, _> = document
        .requirements
        .iter()
        .map(|r| (r.id.as_str(), r))
        .collect();
    let mut states: BTreeMap<&str, (bool, bool, bool)> = BTreeMap::new();
    for assertion in &document.assertions {
        if assertion.applicability == Applicability::NotApplicable {
            continue;
        }
        if !assertion.source_ids.iter().all(|id| {
            let requirement = requirements[id.as_str()];
            requirement.edition_id == source_edition_id
        }) {
            continue;
        }
        let source_ready = assertion.source_ids.iter().all(|id| {
            let requirement = requirements[id.as_str()];
            requirement.applicability == Applicability::Applicable
                && requirement.availability == Availability::Present
        });
        for target in &assertion.target_ids {
            if requirements[target.as_str()].edition_id != target_edition_id {
                continue;
            }
            let entry = states.entry(target).or_default();
            let accepted = source_ready
                && reviewed_ids.contains(&assertion.id)
                && assertion.applicability == Applicability::Applicable;
            match (assertion.relation, accepted) {
                (Relation::Full, true) => entry.0 = true,
                (Relation::Partial, true) => entry.1 = true,
                (Relation::Full | Relation::Partial | Relation::Contradicts, _) => entry.2 = true,
                (Relation::Related, _) => {}
            }
        }
    }
    let mut result = CoverageSummary {
        schema_version: 1,
        document_sha256: document.digest()?,
        source_edition_id: source_edition_id.to_string(),
        target_edition_id: target_edition_id.to_string(),
        source_inventory: requirements
            .values()
            .filter(|r| r.edition_id == source_edition_id)
            .count(),
        target_inventory: 0,
        eligible: 0,
        full: vec![],
        partial: vec![],
        unresolved: vec![],
        unmatched: vec![],
        inapplicable: vec![],
        missing: vec![],
        unknown: vec![],
        negative: vec![],
        full_fraction: None,
    };
    for requirement in requirements
        .values()
        .filter(|r| r.edition_id == target_edition_id)
    {
        result.target_inventory += 1;
        let bucket = match (requirement.applicability, requirement.availability) {
            (Applicability::NotApplicable, _) => &mut result.inapplicable,
            (Applicability::Unknown, _) | (_, Availability::Unknown) => &mut result.unknown,
            (_, Availability::Missing) => &mut result.missing,
            (_, Availability::Negative) => &mut result.negative,
            (Applicability::Applicable, Availability::Present) => {
                result.eligible += 1;
                match states
                    .get(requirement.id.as_str())
                    .copied()
                    .unwrap_or_default()
                {
                    (true, _, _) => &mut result.full,
                    (_, true, _) => &mut result.partial,
                    (_, _, true) => &mut result.unresolved,
                    _ => &mut result.unmatched,
                }
            }
        };
        bucket.push(requirement.id.clone());
    }
    if result.eligible != 0 {
        result.full_fraction = Some(Ratio {
            numerator: result.full.len(),
            denominator: result.eligible,
        });
    }
    Ok(result)
}

/// Deterministic structural cycle & strongly connected component summary backed by `petgraph`.
///
/// Treats each assertion as pairwise directed requirement edges `(premise -> target)` for
/// structural cycle detection only; does not alter N:M all-premises traversal semantics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StructuralDiagnostics {
    pub node_count: usize,
    pub directed_edge_count: usize,
    pub scc_count: usize,
    pub cycle_groups: Vec<Vec<String>>,
}

/// Compute deterministic strongly connected components and cycle groups via `petgraph::algo::tarjan_scc`.
pub fn structural_diagnostics(
    document: &AlignmentDocument,
    relations: &[Relation],
) -> Result<StructuralDiagnostics, ContractError> {
    document.validate()?;
    if relations.is_empty() || relations.len() > 4 {
        return Err(error("graph_invalid_bounds"));
    }
    let mut ids: Vec<&str> = document
        .requirements
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let mut dg = DiGraph::<&str, ()>::with_capacity(ids.len(), 0);
    let mut indices = BTreeMap::new();
    for id in &ids {
        indices.insert(*id, dg.add_node(*id));
    }
    let limits = TraversalLimits::default();
    let mut work = 0usize;
    let mut directed_edge_count = 0usize;
    let mut edge_set = BTreeSet::new();
    for assertion in document
        .assertions
        .iter()
        .filter(|a| relations.contains(&a.relation))
    {
        for src in &assertion.source_ids {
            for dst in &assertion.target_ids {
                spend(&mut work, 1, limits.max_work)?;
                if edge_set.insert((src.as_str(), dst.as_str()))
                    && let (Some(&u), Some(&v)) =
                        (indices.get(src.as_str()), indices.get(dst.as_str()))
                {
                    dg.add_edge(u, v, ());
                    directed_edge_count += 1;
                }
            }
        }
    }
    let sccs = tarjan_scc(&dg);
    let scc_count = sccs.len();
    let mut cycle_groups: Vec<Vec<String>> = sccs
        .into_iter()
        .filter_map(|component| {
            let is_cycle = component.len() > 1
                || (component.len() == 1 && dg.contains_edge(component[0], component[0]));
            if !is_cycle {
                return None;
            }
            let mut group: Vec<String> = component
                .into_iter()
                .map(|idx| dg[idx].to_owned())
                .collect();
            group.sort();
            Some(group)
        })
        .collect();
    cycle_groups.sort();
    tracing::debug!(
        node_count = ids.len(),
        directed_edge_count,
        scc_count,
        cycle_group_count = cycle_groups.len(),
        "align.graph.structural_diagnostics"
    );
    Ok(StructuralDiagnostics {
        node_count: ids.len(),
        directed_edge_count,
        scc_count,
        cycle_groups,
    })
}
