//! Bounded ingestion of already extracted structure and exact UTF-8 source bytes.
//!
//! This module does not parse PDF/DOCX or infer responsibility from prose. An
//! extractor supplies structure; Align verifies its source coordinates and keeps
//! its uncertainty visible. Neither extraction nor a matching digest is review.

use crate::contracts::{
    AlignmentDocument, ContractError, MAX_INPUT_BYTES, MAX_SOURCE_BYTES, SourceRights, digest_text,
    identifier, source_digest,
};
use crate::evidence::EvidenceContext;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

/// Hard ceiling independent of a caller's requested work budget.
pub const MAX_STRUCTURAL_UNITS: usize = 4_096;
const MAX_WORK: usize = 1_000_000;
const MAX_HASHED_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionFormat {
    PlainText,
    /// A qualified external extractor's UTF-8 text and structural sidecar.
    ExtractedJson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Completeness {
    Complete,
    Partial,
}

/// Coordinates always refer to the registered UTF-8 text, before normalization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextRange {
    pub start: u64,
    pub end: u64,
    pub sha256: String,
}

/// Original page number and normalized page coordinates, each in [0, 1].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageBox {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UnitKind {
    Heading {
        level: u8,
    },
    Paragraph,
    Table {
        rows: u32,
        columns: u32,
    },
    TableRow {
        row: u32,
    },
    TableCell {
        row: u32,
        column: u32,
        row_span: u32,
        column_span: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructuralUnit {
    pub id: String,
    pub parent_id: Option<String>,
    pub structure: UnitKind,
    pub span: TextRange,
    pub page_box: Option<PageBox>,
    pub ocr_confidence: Option<f64>,
}

/// Supplied semantic annotations remain proposals even when every span is valid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleAnnotation {
    pub unit_id: String,
    pub actor: Option<TextRange>,
    pub action: Option<TextRange>,
    pub object: Option<TextRange>,
    pub conditions: Vec<TextRange>,
    pub exceptions: Vec<TextRange>,
    pub negated: Option<bool>,
    pub uncertain: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticCode {
    PartialExtraction,
    OcrUncertain,
    ReadingOrderUncertain,
    RoleUncertain,
    DerivedText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionDiagnostic {
    pub code: DiagnosticCode,
    pub unit_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractedDocument {
    pub schema_version: u32,
    pub source_id: String,
    pub source_revision: String,
    pub source_sha256: String,
    pub source_rights: SourceRights,
    pub extractor_revision: String,
    pub configuration_sha256: String,
    pub format: ExtractionFormat,
    pub language: Option<String>,
    pub completeness: Completeness,
    pub units: Vec<StructuralUnit>,
    /// A permutation of all unit IDs; storage order has no reading-order meaning.
    pub reading_order: Vec<String>,
    pub roles: Vec<RoleAnnotation>,
    pub diagnostics: Vec<ExtractionDiagnostic>,
}

#[derive(Debug, Clone, Copy)]
pub struct IngestionLimits {
    pub max_source_bytes: usize,
    pub max_units: usize,
    pub max_depth: usize,
    pub max_work: usize,
    pub max_hashed_bytes: u64,
}

impl Default for IngestionLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: 2 * 1024 * 1024,
            max_units: MAX_STRUCTURAL_UNITS,
            max_depth: 32,
            max_work: 100_000,
            max_hashed_bytes: 16 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngestionSummary {
    pub units: usize,
    pub role_annotations: usize,
    pub partial: bool,
    pub work: usize,
    pub hashed_bytes: u64,
}

struct Budget<'a> {
    limits: IngestionLimits,
    cancelled: &'a AtomicBool,
    work: usize,
    hashed: u64,
}

fn failure(code: &'static str) -> ContractError {
    ContractError::new(code)
}

impl<'a> Budget<'a> {
    fn new(limits: IngestionLimits, cancelled: &'a AtomicBool) -> Result<Self, ContractError> {
        if limits.max_source_bytes == 0
            || limits.max_source_bytes as u64 > MAX_SOURCE_BYTES
            || limits.max_units == 0
            || limits.max_units > MAX_STRUCTURAL_UNITS
            || limits.max_depth == 0
            || limits.max_depth > 64
            || limits.max_work == 0
            || limits.max_work > MAX_WORK
            || limits.max_hashed_bytes == 0
            || limits.max_hashed_bytes > MAX_HASHED_BYTES
        {
            return Err(failure("invalid_ingestion_limits"));
        }
        Ok(Self {
            limits,
            cancelled,
            work: 0,
            hashed: 0,
        })
    }

    fn spend(&mut self, amount: usize) -> Result<(), ContractError> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(failure("ingestion_cancelled"));
        }
        self.work = self
            .work
            .checked_add(amount)
            .ok_or(failure("ingestion_work_limit"))?;
        if self.work > self.limits.max_work {
            return Err(failure("ingestion_work_limit"));
        }
        Ok(())
    }

    fn hash(&mut self, bytes: &[u8]) -> Result<String, ContractError> {
        self.spend(1)?;
        self.hashed = self
            .hashed
            .checked_add(bytes.len() as u64)
            .ok_or(failure("ingestion_hash_limit"))?;
        if self.hashed > self.limits.max_hashed_bytes {
            return Err(failure("ingestion_hash_limit"));
        }
        Ok(source_digest(bytes))
    }

    fn range(&mut self, range: &TextRange, text: &str) -> Result<(), ContractError> {
        digest_text(&range.sha256)?;
        let start = usize::try_from(range.start).map_err(|_| failure("invalid_extraction_span"))?;
        let end = usize::try_from(range.end).map_err(|_| failure("invalid_extraction_span"))?;
        if start >= end {
            return Err(failure("invalid_extraction_span"));
        }
        let bytes = text
            .get(start..end)
            .ok_or(failure("invalid_extraction_span"))?;
        if self.hash(bytes.as_bytes())? != range.sha256 {
            return Err(failure("extraction_span_digest_mismatch"));
        }
        Ok(())
    }
}

fn bounded_text(value: &str, bound: usize) -> Result<(), ContractError> {
    if value.is_empty() || value.len() > bound || value.chars().any(char::is_control) {
        return Err(failure("invalid_extraction_metadata"));
    }
    Ok(())
}

fn contains(parent: &TextRange, child: &TextRange) -> bool {
    parent.start <= child.start && child.end <= parent.end
}

impl ExtractedDocument {
    /// Parse the structural sidecar. Call `validate` against separately supplied bytes.
    pub fn from_json(input: &str) -> Result<Self, ContractError> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(failure("input_too_large"));
        }
        serde_json::from_str(input).map_err(|_| failure("invalid_ingestion_json"))
    }

    /// Preserve one plain-text source as one paragraph, without guessed structure.
    pub fn plain_text(
        document: &AlignmentDocument,
        source_id: &str,
        context: &EvidenceContext<'_>,
        limits: IngestionLimits,
        cancelled: &AtomicBool,
    ) -> Result<Self, ContractError> {
        let source = document
            .sources
            .iter()
            .find(|s| s.id == source_id)
            .ok_or(failure("unknown_extraction_source"))?;
        let value = Self {
            schema_version: 1,
            source_id: source.id.clone(),
            source_revision: source.revision.clone(),
            source_sha256: source.sha256.clone(),
            source_rights: source.rights,
            extractor_revision: "align.plain-text.v1".into(),
            configuration_sha256: source_digest(b"align.plain-text.exact-bytes.v1"),
            format: ExtractionFormat::PlainText,
            language: None,
            completeness: Completeness::Complete,
            units: vec![StructuralUnit {
                id: "text".into(),
                parent_id: None,
                structure: UnitKind::Paragraph,
                span: TextRange {
                    start: 0,
                    end: source.byte_len,
                    sha256: source.sha256.clone(),
                },
                page_box: None,
                ocr_confidence: None,
            }],
            reading_order: vec!["text".into()],
            roles: vec![],
            diagnostics: vec![],
        };
        value.validate(document, context, limits, cancelled)?;
        Ok(value)
    }

    /// Validate structure, original bytes, declared uncertainty and bounded work.
    pub fn validate(
        &self,
        document: &AlignmentDocument,
        context: &EvidenceContext<'_>,
        limits: IngestionLimits,
        cancelled: &AtomicBool,
    ) -> Result<IngestionSummary, ContractError> {
        let mut budget = Budget::new(limits, cancelled)?;
        budget.spend(1)?;
        document.validate()?;
        if self.schema_version != 1 {
            return Err(failure("unsupported_ingestion_version"));
        }
        identifier(&self.source_id)?;
        bounded_text(&self.extractor_revision, 256)?;
        bounded_text(&self.source_revision, 256)?;
        digest_text(&self.configuration_sha256)?;
        digest_text(&self.source_sha256)?;
        if let Some(language) = &self.language {
            bounded_text(language, 64)?;
        }
        if self.units.len() > limits.max_units
            || self.roles.len() > limits.max_units
            || self.diagnostics.len() > limits.max_units
            || self.reading_order.len() != self.units.len()
        {
            return Err(failure("extraction_record_limit"));
        }
        let source = document
            .sources
            .iter()
            .find(|s| s.id == self.source_id)
            .ok_or(failure("unknown_extraction_source"))?;
        let material = context
            .sources
            .get(&self.source_id)
            .ok_or(failure("extraction_source_unavailable"))?;
        if material.text.len() > limits.max_source_bytes {
            return Err(failure("extraction_source_limit"));
        }
        if source.sha256 != self.source_sha256
            || source.revision != self.source_revision
            || source.rights != self.source_rights
            || material.revision != source.revision
            || material.rights != source.rights
            || material.text.len() as u64 != source.byte_len
            || budget.hash(material.text.as_bytes())? != source.sha256
        {
            return Err(failure("extraction_source_mismatch"));
        }
        if source.rights == SourceRights::Unknown
            || (source.rights == SourceRights::Restricted && !context.allow_restricted)
        {
            return Err(failure("extraction_rights_unavailable"));
        }
        let mut units = BTreeMap::new();
        for unit in &self.units {
            budget.spend(1)?;
            identifier(&unit.id)?;
            if units.insert(unit.id.as_str(), unit).is_some() {
                return Err(failure("duplicate_extraction_unit"));
            }
            budget.range(&unit.span, material.text)?;
            if let Some(page) = &unit.page_box
                && (page.page == 0
                    || [page.x, page.y, page.width, page.height]
                        .iter()
                        .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
                    || page.width == 0.0
                    || page.height == 0.0
                    || page.x + page.width > 1.0
                    || page.y + page.height > 1.0)
            {
                return Err(failure("invalid_page_coordinates"));
            }
            if unit
                .ocr_confidence
                .is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v))
            {
                return Err(failure("invalid_ocr_confidence"));
            }
        }
        for id in &self.reading_order {
            budget.spend(1)?;
            identifier(id)?;
        }
        let order: BTreeSet<_> = self.reading_order.iter().map(String::as_str).collect();
        if order.len() != self.units.len() || order != units.keys().copied().collect() {
            return Err(failure("invalid_reading_order"));
        }
        let mut diagnostics = BTreeSet::new();
        for diagnostic in &self.diagnostics {
            budget.spend(1)?;
            if diagnostic
                .unit_id
                .as_deref()
                .is_some_and(|id| !units.contains_key(id))
            {
                return Err(failure("unknown_diagnostic_unit"));
            }
            if !diagnostics.insert((diagnostic.code, diagnostic.unit_id.as_deref())) {
                return Err(failure("duplicate_extraction_diagnostic"));
            }
        }
        if self.completeness == Completeness::Partial
            && !diagnostics.contains(&(DiagnosticCode::PartialExtraction, None))
        {
            return Err(failure("partial_extraction_diagnostic_required"));
        }
        let mut occupied = BTreeSet::new();
        for unit in &self.units {
            let mut chain = BTreeSet::from([unit.id.as_str()]);
            let mut current = unit;
            while let Some(parent_id) = &current.parent_id {
                budget.spend(1)?;
                if !chain.insert(parent_id) {
                    return Err(failure("extraction_hierarchy_cycle"));
                }
                if chain.len() > limits.max_depth {
                    return Err(failure("extraction_depth_limit"));
                }
                let parent = units
                    .get(parent_id.as_str())
                    .ok_or(failure("unknown_parent_unit"))?;
                if !contains(&parent.span, &current.span) {
                    return Err(failure("extraction_parent_span_mismatch"));
                }
                current = parent;
            }
            match unit.structure {
                UnitKind::Heading { level } if !(1..=6).contains(&level) => {
                    return Err(failure("invalid_heading_level"));
                }
                UnitKind::Table { rows, columns } if rows == 0 || columns == 0 => {
                    return Err(failure("invalid_table_dimensions"));
                }
                UnitKind::TableRow { row } => {
                    let parent = unit
                        .parent_id
                        .as_deref()
                        .and_then(|id| units.get(id))
                        .ok_or(failure("invalid_table_parent"))?;
                    if !matches!(parent.structure, UnitKind::Table { rows, .. } if row < rows) {
                        return Err(failure("invalid_table_row"));
                    }
                }
                UnitKind::TableCell {
                    row,
                    column,
                    row_span,
                    column_span,
                } => {
                    let parent = unit
                        .parent_id
                        .as_deref()
                        .and_then(|id| units.get(id))
                        .ok_or(failure("invalid_table_parent"))?;
                    if !matches!(parent.structure, UnitKind::TableRow { row: r } if r == row) {
                        return Err(failure("invalid_table_parent"));
                    }
                    let table = parent
                        .parent_id
                        .as_deref()
                        .and_then(|id| units.get(id))
                        .ok_or(failure("invalid_table_parent"))?;
                    let UnitKind::Table { rows, columns } = table.structure else {
                        return Err(failure("invalid_table_parent"));
                    };
                    let end_row = row
                        .checked_add(row_span)
                        .ok_or(failure("invalid_table_cell"))?;
                    let end_column = column
                        .checked_add(column_span)
                        .ok_or(failure("invalid_table_cell"))?;
                    if row_span == 0 || column_span == 0 || end_row > rows || end_column > columns {
                        return Err(failure("invalid_table_cell"));
                    }
                    let expanded = u64::from(row_span) * u64::from(column_span);
                    budget.spend(
                        usize::try_from(expanded).map_err(|_| failure("ingestion_work_limit"))?,
                    )?;
                    for r in row..end_row {
                        for c in column..end_column {
                            if !occupied.insert((table.id.as_str(), r, c)) {
                                return Err(failure("overlapping_table_cells"));
                            }
                        }
                    }
                }
                _ => {}
            }
            if unit.ocr_confidence.is_some_and(|v| v < 1.0)
                && !diagnostics.contains(&(DiagnosticCode::OcrUncertain, Some(unit.id.as_str())))
            {
                return Err(failure("ocr_diagnostic_required"));
            }
        }
        for roles in &self.roles {
            budget.spend(1)?;
            if roles.conditions.len() > 64 || roles.exceptions.len() > 64 {
                return Err(failure("role_span_limit"));
            }
            let unit = units
                .get(roles.unit_id.as_str())
                .ok_or(failure("unknown_role_unit"))?;
            for range in roles
                .actor
                .iter()
                .chain(roles.action.iter())
                .chain(roles.object.iter())
                .chain(roles.conditions.iter())
                .chain(roles.exceptions.iter())
            {
                if !contains(&unit.span, range) {
                    return Err(failure("role_span_scope_mismatch"));
                }
                budget.range(range, material.text)?;
            }
            if roles.uncertain
                && !diagnostics
                    .contains(&(DiagnosticCode::RoleUncertain, Some(roles.unit_id.as_str())))
            {
                return Err(failure("role_diagnostic_required"));
            }
        }
        Ok(IngestionSummary {
            units: self.units.len(),
            role_annotations: self.roles.len(),
            partial: self.completeness == Completeness::Partial,
            work: budget.work,
            hashed_bytes: budget.hashed,
        })
    }
}
