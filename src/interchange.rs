//! Canonical JSON recovery and optional loss-aware SSSOM/RDF interchange.
//!
//! PurRDF owns the format codecs and SHACL engine. Align owns its directional
//! documentary predicates and loss accounting. Imported review labels are claims,
//! never `ReviewedSelection` values. No function performs network I/O or publication.

#[cfg(feature = "semantic")]
use crate::contracts::Relation;
use crate::contracts::{AlignmentDocument, ContractError, MAX_INPUT_BYTES, source_digest};
use crate::evidence::ReviewedSelection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

pub const SEMANTIC_BACKEND_REVISION: &str = "purrdf.5.1.2";
pub const SHACL_PROFILE: &str = "shacl-rec-2017-07-20";
const MAX_MAPPINGS: usize = 2_000;
const MAX_TRIPLES: usize = 20_000;

#[derive(Debug, Clone, Copy)]
pub struct InterchangeLimits {
    pub max_bytes: usize,
    pub max_mappings: usize,
    pub max_rdf_triples: usize,
}

impl Default for InterchangeLimits {
    fn default() -> Self {
        Self {
            max_bytes: MAX_INPUT_BYTES,
            max_mappings: 1_000,
            max_rdf_triples: 10_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LossCode {
    CanonicalCompanionRequired,
    CompoundMappingOmitted,
    ContextAndAlternativesInCompanion,
    ReviewAuthorityNotTransferable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionLoss {
    pub code: LossCode,
    pub assertion_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SemanticProjection {
    pub backend_revision: String,
    pub sssom_tsv: String,
    pub sssom_sha256: String,
    pub rdf_turtle: String,
    pub rdf_sha256: String,
}

/// The JSON companion is authoritative; other carriers declare their limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterchangeBundle {
    pub schema_version: u32,
    pub document_sha256: String,
    pub canonical_json: String,
    pub reviewed_assertion_claims: Vec<String>,
    pub projection: Option<SemanticProjection>,
    pub losses: Vec<ProjectionLoss>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionVerification {
    NotIncluded,
    /// Integrity is checked but the optional codec is not present to rederive it.
    BackendUnavailable,
    /// The carrier records a different backend; canonical JSON is still recoverable.
    UnsupportedBackend,
    /// Re-derived from the JSON companion; this does not authenticate its author.
    VerifiedCorrespondence,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecoveredDocument {
    pub document: AlignmentDocument,
    /// Exported provenance only. The ordinary trusted review API must re-review it.
    pub reviewed_assertion_claims: Vec<String>,
    pub projection_verification: ProjectionVerification,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SssomInspection {
    pub mapping_count: usize,
    pub normalized_tsv: String,
    pub predicates: Vec<String>,
    /// All incoming predicates are preserved; none is coerced into core `Full`.
    pub contains_exact_match_claim: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SemanticValidation {
    pub conforms: bool,
    pub violations: usize,
    pub profile: String,
    pub backend_revision: String,
    pub input_sha256: String,
}

fn error(code: &'static str) -> ContractError {
    ContractError::new(code)
}

fn limits_valid(limits: InterchangeLimits) -> Result<(), ContractError> {
    if limits.max_bytes == 0
        || limits.max_bytes > MAX_INPUT_BYTES
        || limits.max_mappings == 0
        || limits.max_mappings > MAX_MAPPINGS
        || limits.max_rdf_triples == 0
        || limits.max_rdf_triples > MAX_TRIPLES
    {
        return Err(error("invalid_interchange_limits"));
    }
    Ok(())
}

fn check_input(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<(), ContractError> {
    limits_valid(limits)?;
    if cancelled.load(Ordering::Relaxed) {
        return Err(error("interchange_cancelled"));
    }
    if input.len() > limits.max_bytes {
        return Err(error("interchange_byte_limit"));
    }
    if input.trim().is_empty() {
        return Err(error("empty_interchange_input"));
    }
    Ok(())
}

fn losses(document: &AlignmentDocument, semantic: bool) -> Vec<ProjectionLoss> {
    let mut result = vec![ProjectionLoss {
        code: LossCode::ReviewAuthorityNotTransferable,
        assertion_id: None,
    }];
    if semantic {
        result.push(ProjectionLoss {
            code: LossCode::CanonicalCompanionRequired,
            assertion_id: None,
        });
        result.push(ProjectionLoss {
            code: LossCode::ContextAndAlternativesInCompanion,
            assertion_id: None,
        });
        let mut compound: Vec<_> = document
            .assertions
            .iter()
            .filter(|a| a.source_ids.len() != 1 || a.target_ids.len() != 1)
            .map(|a| a.id.clone())
            .collect();
        compound.sort();
        result.extend(compound.into_iter().map(|id| ProjectionLoss {
            code: LossCode::CompoundMappingOmitted,
            assertion_id: Some(id),
        }));
    }
    result
}

/// Build a recoverable export. A semantic request fails visibly without its feature.
pub fn export_bundle(
    document: &AlignmentDocument,
    reviewed: Option<&ReviewedSelection>,
    include_semantic: bool,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<InterchangeBundle, ContractError> {
    limits_valid(limits)?;
    if cancelled.load(Ordering::Relaxed) {
        return Err(error("interchange_cancelled"));
    }
    if document.assertions.len() > limits.max_mappings {
        return Err(error("interchange_mapping_limit"));
    }
    let canonical_json = document.normalized_json()?;
    check_input(&canonical_json, limits, cancelled)?;
    let canonical_document = AlignmentDocument::from_json(&canonical_json)?;
    let claims = reviewed
        .map(|r| r.checked_ids_for(document))
        .transpose()?
        .map_or_else(BTreeSet::new, Clone::clone);
    let document_sha256 = source_digest(canonical_json.as_bytes());
    let projection = if include_semantic {
        Some(project(
            &canonical_document,
            &claims,
            &document_sha256,
            limits,
            cancelled,
        )?)
    } else {
        None
    };
    let bundle = InterchangeBundle {
        schema_version: 1,
        document_sha256,
        canonical_json,
        reviewed_assertion_claims: claims.into_iter().collect(),
        projection,
        losses: losses(&canonical_document, include_semantic),
    };
    bundle.to_json(limits)?;
    Ok(bundle)
}

impl InterchangeBundle {
    pub fn to_json(&self, limits: InterchangeLimits) -> Result<String, ContractError> {
        limits_valid(limits)?;
        if self.reviewed_assertion_claims.len() > limits.max_mappings
            || self.losses.len() > limits.max_mappings + 3
        {
            return Err(error("interchange_mapping_limit"));
        }
        // Public typed values can be constructed without parsing. Bound their
        // raw field bytes before asking Serde to allocate escaped JSON.
        let mut size = 0_usize;
        let mut admit = |text: &str| -> Result<(), ContractError> {
            size = size
                .checked_add(text.len())
                .ok_or(error("interchange_byte_limit"))?;
            if size > limits.max_bytes {
                return Err(error("interchange_byte_limit"));
            }
            Ok(())
        };
        admit(&self.document_sha256)?;
        admit(&self.canonical_json)?;
        for claim in &self.reviewed_assertion_claims {
            admit(claim)?;
        }
        for loss in &self.losses {
            if let Some(id) = &loss.assertion_id {
                admit(id)?;
            }
        }
        if let Some(projection) = &self.projection {
            for value in [
                &projection.backend_revision,
                &projection.sssom_tsv,
                &projection.sssom_sha256,
                &projection.rdf_turtle,
                &projection.rdf_sha256,
            ] {
                admit(value)?;
            }
        }
        let result = serde_json::to_string(self).map_err(|_| error("serialization_failed"))?;
        if result.len() > limits.max_bytes {
            return Err(error("interchange_byte_limit"));
        }
        Ok(result)
    }
}

/// Recover canonical JSON even after an optional backend has been removed.
pub fn recover_bundle(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<RecoveredDocument, ContractError> {
    check_input(input, limits, cancelled)?;
    let bundle: InterchangeBundle =
        serde_json::from_str(input).map_err(|_| error("invalid_interchange_json"))?;
    if bundle.schema_version != 1 {
        return Err(error("unsupported_interchange_version"));
    }
    let document = AlignmentDocument::from_json(&bundle.canonical_json)?;
    if document.assertions.len() > limits.max_mappings {
        return Err(error("interchange_mapping_limit"));
    }
    if document.normalized_json()? != bundle.canonical_json
        || document.digest()? != bundle.document_sha256
        || bundle.losses != losses(&document, bundle.projection.is_some())
    {
        return Err(error("interchange_companion_mismatch"));
    }
    let claims: BTreeSet<_> = bundle.reviewed_assertion_claims.iter().cloned().collect();
    if claims.len() != bundle.reviewed_assertion_claims.len()
        || claims
            .iter()
            .any(|id| !document.assertions.iter().any(|a| &a.id == id))
    {
        return Err(error("invalid_exported_review_claim"));
    }
    let mut verification = ProjectionVerification::NotIncluded;
    if let Some(projection) = bundle.projection {
        if projection.backend_revision.is_empty()
            || projection.backend_revision.len() > 128
            || projection.backend_revision.chars().any(char::is_control)
            || source_digest(projection.sssom_tsv.as_bytes()) != projection.sssom_sha256
            || source_digest(projection.rdf_turtle.as_bytes()) != projection.rdf_sha256
        {
            return Err(error("interchange_projection_mismatch"));
        }
        if projection.backend_revision != SEMANTIC_BACKEND_REVISION {
            verification = ProjectionVerification::UnsupportedBackend;
        } else {
            #[cfg(feature = "semantic")]
            {
                let expected = project(
                    &document,
                    &claims,
                    &bundle.document_sha256,
                    limits,
                    cancelled,
                )?;
                if expected != projection {
                    return Err(error("interchange_projection_mismatch"));
                }
                verification = ProjectionVerification::VerifiedCorrespondence;
            }
            #[cfg(not(feature = "semantic"))]
            {
                verification = ProjectionVerification::BackendUnavailable;
            }
        }
    }
    Ok(RecoveredDocument {
        document,
        reviewed_assertion_claims: bundle.reviewed_assertion_claims,
        projection_verification: verification,
    })
}

/// Parse and validate SSSOM with its upstream codec, retaining predicates and extras.
pub fn inspect_sssom(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<SssomInspection, ContractError> {
    check_input(input, limits, cancelled)?;
    native_inspect_sssom(input, limits, cancelled)
}

/// Validate RDF against Align's fixed documentary shape using real native SHACL.
/// This checks structure and datatypes, not source truth or institutional authority.
pub fn validate_documentary_rdf(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<SemanticValidation, ContractError> {
    check_input(input, limits, cancelled)?;
    native_validate_rdf(input, limits, cancelled)
}

#[cfg(not(feature = "semantic"))]
fn native_inspect_sssom(
    _input: &str,
    _limits: InterchangeLimits,
    _cancelled: &AtomicBool,
) -> Result<SssomInspection, ContractError> {
    Err(error("optional_backend_unavailable"))
}

#[cfg(not(feature = "semantic"))]
fn native_validate_rdf(
    _input: &str,
    _limits: InterchangeLimits,
    _cancelled: &AtomicBool,
) -> Result<SemanticValidation, ContractError> {
    Err(error("optional_backend_unavailable"))
}

#[cfg(not(feature = "semantic"))]
fn project(
    _document: &AlignmentDocument,
    _claims: &BTreeSet<String>,
    _digest: &str,
    _limits: InterchangeLimits,
    _cancelled: &AtomicBool,
) -> Result<SemanticProjection, ContractError> {
    Err(error("optional_backend_unavailable"))
}

#[cfg(feature = "semantic")]
fn native_inspect_sssom(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<SssomInspection, ContractError> {
    use purrdf_core::{RdfSeverity, sssom};
    let mappings = sssom::parse_tsv(input).map_err(|_| error("invalid_sssom"))?;
    if mappings.mappings.len() > limits.max_mappings {
        return Err(error("interchange_mapping_limit"));
    }
    if mappings.mappings.iter().any(|m| {
        m.confidence
            .is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v))
    }) || sssom::validate(&mappings)
        .iter()
        .any(|d| d.severity == RdfSeverity::Error)
    {
        return Err(error("invalid_sssom"));
    }
    let normalized_tsv = sssom::serialize_tsv(&mappings);
    check_input(&normalized_tsv, limits, cancelled)?;
    let predicates: BTreeSet<_> = mappings
        .mappings
        .iter()
        .map(|m| m.predicate_id.clone())
        .collect();
    const EXACT_MATCH: &str = "http://www.w3.org/2004/02/skos/core#exactMatch";
    let contains_exact_match_claim = predicates.iter().any(|predicate| {
        predicate == EXACT_MATCH
            || predicate.split_once(':').is_some_and(|(prefix, local)| {
                !prefix.is_empty()
                    && !local.starts_with("//")
                    && mappings
                        .meta
                        .curie_map
                        .get(prefix)
                        .is_some_and(|namespace| {
                            EXACT_MATCH.strip_prefix(namespace.as_str()) == Some(local)
                        })
            })
    });
    Ok(SssomInspection {
        mapping_count: mappings.mappings.len(),
        normalized_tsv,
        predicates: predicates.into_iter().collect(),
        contains_exact_match_claim,
    })
}

#[cfg(feature = "semantic")]
fn native_validate_rdf(
    input: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<SemanticValidation, ContractError> {
    use purrdf_shapes::{engine, imports::ShapesImports, profile::ShaclProfile, text_ingest};
    use std::sync::Arc;

    let data =
        text_ingest::parse_turtle_to_dataset(input, None).map_err(|_| error("invalid_rdf"))?;
    if data.quad_count() > limits.max_rdf_triples {
        return Err(error("semantic_triple_limit"));
    }
    check_input(input, limits, cancelled)?;
    let options = engine::ValidationOptions::default().with_profile(ShaclProfile::REC_20170720);
    let shapes = engine::parse_shapes_with_options(
        DOCUMENTARY_SHAPES,
        None,
        None,
        None,
        &ShapesImports::new(),
        &options,
    )
    .map_err(|_| error("semantic_shape_configuration_failed"))?;
    let report = engine::validate_complete_dataset(data, Arc::new(shapes))
        .map_err(|_| error("semantic_validation_failed"))?;
    check_input(input, limits, cancelled)?;
    Ok(SemanticValidation {
        conforms: report.legacy().conforms,
        violations: report.results().len(),
        profile: SHACL_PROFILE.into(),
        backend_revision: SEMANTIC_BACKEND_REVISION.into(),
        input_sha256: source_digest(input.as_bytes()),
    })
}

#[cfg(feature = "semantic")]
fn relation_predicate(relation: Relation) -> &'static str {
    match relation {
        Relation::Full => "alignrel:full",
        Relation::Partial => "alignrel:partial",
        Relation::Related => "alignrel:related",
        Relation::Contradicts => "alignrel:contradicts",
    }
}

#[cfg(feature = "semantic")]
fn project(
    document: &AlignmentDocument,
    claims: &BTreeSet<String>,
    digest: &str,
    limits: InterchangeLimits,
    cancelled: &AtomicBool,
) -> Result<SemanticProjection, ContractError> {
    use purrdf_core::{SssomMapping, SssomMappingSet, SssomMeta, sssom};
    use std::collections::BTreeMap;

    let mut mappings = Vec::new();
    for assertion in &document.assertions {
        if cancelled.load(Ordering::Relaxed) {
            return Err(error("interchange_cancelled"));
        }
        if assertion.source_ids.len() != 1 || assertion.target_ids.len() != 1 {
            continue;
        }
        let mut extras = BTreeMap::from([
            ("ext_align_assertion_id".into(), assertion.id.clone()),
            (
                "ext_align_method_revision".into(),
                assertion.method_revision.clone(),
            ),
            (
                "ext_align_configuration_sha256".into(),
                assertion.configuration_sha256.clone(),
            ),
            (
                "ext_align_review_state".into(),
                if claims.contains(&assertion.id) {
                    "documentary_reviewed"
                } else {
                    "proposed"
                }
                .into(),
            ),
        ]);
        if let Some(model) = &assertion.model_revision {
            extras.insert("ext_align_model_revision".into(), model.clone());
        }
        let label = |id: &str| {
            document
                .requirements
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.label.clone())
        };
        mappings.push(SssomMapping {
            subject_id: format!("alignreq:{}", assertion.source_ids[0]),
            subject_label: label(&assertion.source_ids[0]),
            predicate_id: relation_predicate(assertion.relation).into(),
            object_id: format!("alignreq:{}", assertion.target_ids[0]),
            object_label: label(&assertion.target_ids[0]),
            mapping_justification: "semapv:UnspecifiedMatching".into(),
            confidence: assertion.confidence,
            comment: None,
            extras,
        });
    }
    let meta = SssomMeta {
        mapping_set_id: Some(format!("urn:align:document:{digest}")),
        mapping_set_version: Some("align-interchange-v1".into()),
        mapping_tool: Some("Align".into()),
        mapping_tool_version: Some(env!("CARGO_PKG_VERSION").into()),
        curie_map: BTreeMap::from([
            ("alignreq".into(), "urn:align:requirement:".into()),
            ("alignrel".into(), "urn:align:v1:".into()),
            ("semapv".into(), "https://w3id.org/semapv/vocab/".into()),
        ]),
        ..SssomMeta::default()
    };
    let sssom_tsv = sssom::serialize_tsv(&SssomMappingSet::new(meta, mappings));
    inspect_sssom(&sssom_tsv, limits, cancelled)?;
    let rdf_turtle = rdf_projection(document, claims, digest, limits)?;
    let validation = validate_documentary_rdf(&rdf_turtle, limits, cancelled)?;
    if !validation.conforms {
        return Err(error("generated_rdf_nonconforming"));
    }
    Ok(SemanticProjection {
        backend_revision: SEMANTIC_BACKEND_REVISION.into(),
        sssom_sha256: source_digest(sssom_tsv.as_bytes()),
        sssom_tsv,
        rdf_sha256: source_digest(rdf_turtle.as_bytes()),
        rdf_turtle,
    })
}

#[cfg(feature = "semantic")]
fn rdf_projection(
    document: &AlignmentDocument,
    claims: &BTreeSet<String>,
    digest: &str,
    limits: InterchangeLimits,
) -> Result<String, ContractError> {
    use purrdf_core::{RdfLiteral, RdfQuad, RdfTerm, emit_quad};
    const VOCAB: &str = "urn:align:v1:";
    const ROOT: &str = "urn:align:document";
    const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    const PROV: &str = "http://www.w3.org/ns/prov#wasDerivedFrom";
    let text = |value: &str| RdfTerm::literal(RdfLiteral::simple(value));
    let mut rows = Vec::new();
    let mut add = |subject: &str, predicate: &str, object: RdfTerm| -> Result<(), ContractError> {
        if rows.len() >= limits.max_rdf_triples {
            return Err(error("semantic_triple_limit"));
        }
        rows.push(emit_quad(&RdfQuad::new(
            RdfTerm::iri(subject),
            predicate,
            object,
        )));
        Ok(())
    };
    add(ROOT, &format!("{VOCAB}documentSha256"), text(digest))?;
    add(
        ROOT,
        &format!("{VOCAB}schemaVersion"),
        RdfTerm::literal(RdfLiteral::typed(
            "1",
            "http://www.w3.org/2001/XMLSchema#integer",
        )),
    )?;
    for assertion in &document.assertions {
        let subject = format!("urn:align:assertion:{}", assertion.id);
        add(ROOT, &format!("{VOCAB}assertion"), RdfTerm::iri(&subject))?;
        add(&subject, TYPE, RdfTerm::iri(format!("{VOCAB}Assertion")))?;
        for id in &assertion.source_ids {
            add(
                &subject,
                &format!("{VOCAB}source"),
                RdfTerm::iri(format!("urn:align:requirement:{id}")),
            )?;
        }
        for id in &assertion.target_ids {
            add(
                &subject,
                &format!("{VOCAB}target"),
                RdfTerm::iri(format!("urn:align:requirement:{id}")),
            )?;
        }
        let relation = relation_predicate(assertion.relation).trim_start_matches("alignrel:");
        add(
            &subject,
            &format!("{VOCAB}relation"),
            RdfTerm::iri(format!("{VOCAB}{relation}")),
        )?;
        add(
            &subject,
            &format!("{VOCAB}methodRevision"),
            text(&assertion.method_revision),
        )?;
        add(
            &subject,
            &format!("{VOCAB}configurationSha256"),
            text(&assertion.configuration_sha256),
        )?;
        add(
            &subject,
            &format!("{VOCAB}reviewState"),
            text(if claims.contains(&assertion.id) {
                "documentary_reviewed"
            } else {
                "proposed"
            }),
        )?;
        let spans: BTreeSet<_> = assertion.evidence_sets.iter().flatten().collect();
        for id in spans {
            add(
                &subject,
                PROV,
                RdfTerm::iri(format!("urn:align:evidence:{id}")),
            )?;
        }
    }
    rows.sort();
    rows.dedup();
    let total: usize = rows.iter().map(String::len).sum();
    if total > limits.max_bytes {
        return Err(error("interchange_byte_limit"));
    }
    Ok(rows.concat())
}

/// A deliberately small fixed shape: no arbitrary queries, rules or imports.
/// Its focus set is explicit, so an unrelated or empty RDF graph is not a pass.
#[cfg(feature = "semantic")]
const DOCUMENTARY_SHAPES: &str = r#"
@prefix sh: <http://www.w3.org/ns/shacl#> .
@prefix xsd: <http://www.w3.org/2001/XMLSchema#> .
@prefix a: <urn:align:v1:> .
a:DocumentShape a sh:NodeShape ; sh:targetNode <urn:align:document> ;
    sh:property [ sh:path a:documentSha256 ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:datatype xsd:string ; sh:pattern "^[0-9a-f]{64}$" ] ;
    sh:property [ sh:path a:schemaVersion ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:datatype xsd:integer ; sh:hasValue 1 ] ;
    sh:property [ sh:path a:assertion ; sh:node a:AssertionShape ] .
a:AssertionShape a sh:NodeShape ; sh:targetClass a:Assertion ;
    sh:property [ sh:path a:source ; sh:minCount 1 ; sh:nodeKind sh:IRI ] ;
    sh:property [ sh:path a:target ; sh:minCount 1 ; sh:nodeKind sh:IRI ] ;
    sh:property [ sh:path a:relation ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:in ( a:full a:partial a:related a:contradicts ) ] ;
    sh:property [ sh:path a:methodRevision ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:datatype xsd:string ; sh:minLength 1 ] ;
    sh:property [ sh:path a:configurationSha256 ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:datatype xsd:string ; sh:pattern "^[0-9a-f]{64}$" ] ;
    sh:property [ sh:path a:reviewState ; sh:minCount 1 ; sh:maxCount 1 ;
                  sh:in ( "proposed" "documentary_reviewed" ) ] .
"#;
