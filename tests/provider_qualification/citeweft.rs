//! Bounded receiving experiment, compiled only by the external qualification harness.
//! This is a fixture projection, not a general document parser or an admitted provider.

use align::contracts::{
    AlignmentDocument, SCHEMA_VERSION, SourceMetadata, SourceRights, source_digest,
};
use align::evidence::{EvidenceContext, SourceMaterial};
use align::ingestion::{
    Completeness, DiagnosticCode, ExtractedDocument, ExtractionDiagnostic, ExtractionFormat,
    IngestionLimits, StructuralUnit, TextRange, UnitKind,
};
use citeweft::layout::{FixtureTextLayoutExtractor, LayoutError, LayoutExtractor, LayoutLimits};
use citeweft::reference_model::{
    DeterministicReferenceModel, ExtractionStatus, ReferenceModelError, ReferenceModelReport,
    SourceSpan,
};
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::AtomicBool;

const FIXTURE: &str = include_str!("../fixtures/ingestion/citeweft/basic.txt");
const PROVIDER_REVISION: &str = "dfd4ab466ae21f8d6a5091487823737fe1f1aac5";
const FIXTURE_REVISION: &str = "99fcb7d11e3191fbc921dfa125126ccf8731ce07";
const SOURCE: &str = "synthetic-reference-fixture";

fn document(text: &str) -> AlignmentDocument {
    AlignmentDocument {
        schema_version: SCHEMA_VERSION,
        frameworks: vec![],
        editions: vec![],
        sources: vec![SourceMetadata {
            id: SOURCE.into(),
            revision: FIXTURE_REVISION.into(),
            sha256: source_digest(text.as_bytes()),
            byte_len: text.len() as u64,
            rights: SourceRights::Synthetic,
        }],
        requirements: vec![],
        evidence: vec![],
        assertions: vec![],
    }
}

fn context(text: &str) -> EvidenceContext<'_> {
    EvidenceContext {
        sources: BTreeMap::from([(
            SOURCE.into(),
            SourceMaterial {
                text,
                revision: FIXTURE_REVISION,
                rights: SourceRights::Synthetic,
            },
        )]),
        ..EvidenceContext::default()
    }
}

fn check_span(text: &str, span: &SourceSpan) {
    assert!(span.start < span.end);
    assert_eq!(text.get(span.start..span.end), Some(span.text.as_str()));
}

fn check_report_spans(text: &str, report: &ReferenceModelReport) {
    for reference in &report.references {
        check_span(text, &reference.span);
        assert_eq!(reference.raw_text, reference.span.text);
        for field in [
            reference.fields.authors.as_ref(),
            reference.fields.title.as_ref(),
            reference.fields.year.as_ref(),
            reference.fields.doi.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            check_span(text, &field.span);
        }
    }
    for callout in &report.callouts {
        check_span(text, &callout.span);
        assert_eq!(callout.surface, callout.span.text);
    }
}

fn fixture_sidecar(text: &str, report: &ReferenceModelReport) -> ExtractedDocument {
    assert!(!report.references.is_empty());
    assert!(report.references.len() <= 16);
    check_report_spans(text, report);
    let mut sidecar = ExtractedDocument::plain_text(
        &document(text),
        SOURCE,
        &context(text),
        IngestionLimits::default(),
        &AtomicBool::new(false),
    )
    .expect("fixture source registration must validate");
    sidecar.format = ExtractionFormat::ExtractedJson;
    sidecar.extractor_revision = format!("citeweft@{PROVIDER_REVISION}");
    sidecar.configuration_sha256 = source_digest(
        &serde_json::to_vec(&serde_json::json!({
            "provenance": report.provenance,
            "projection": "reference-entry-paragraphs-only-v1"
        }))
        .expect("finite native provenance"),
    );
    sidecar.completeness = Completeness::Partial;
    sidecar.diagnostics = vec![ExtractionDiagnostic {
        code: DiagnosticCode::PartialExtraction,
        unit_id: None,
    }];
    sidecar.units = report
        .references
        .iter()
        .map(|reference| StructuralUnit {
            id: reference.id.clone(),
            parent_id: None,
            structure: UnitKind::Paragraph,
            span: TextRange {
                start: reference.span.start as u64,
                end: reference.span.end as u64,
                sha256: source_digest(reference.span.text.as_bytes()),
            },
            page_box: None,
            ocr_confidence: None,
        })
        .collect();
    sidecar.reading_order = sidecar.units.iter().map(|unit| unit.id.clone()).collect();
    sidecar
}

fn retain(name: &str, value: &impl serde::Serialize) {
    if let Some(output) = std::env::var_os("ALIGN_PROVIDER_OUTPUT") {
        let path = std::path::Path::new(&output).join(name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap();
        file.write_all(&serde_json::to_vec_pretty(value).unwrap())
            .unwrap();
        file.write_all(b"\n").unwrap();
    }
}

#[test]
fn native_reference_spans_validate_as_partial_align_sidecar() {
    let report = DeterministicReferenceModel::default()
        .extract(FIXTURE.as_bytes())
        .unwrap();
    assert_eq!(report.references.len(), 1);
    assert_eq!(report.callouts.len(), 1);
    assert_eq!(
        (
            report.references[0].span.start,
            report.references[0].span.end
        ),
        (26, 110)
    );
    assert_eq!(
        (report.callouts[0].span.start, report.callouts[0].span.end),
        (8, 11)
    );
    check_report_spans(FIXTURE, &report);
    let source = document(FIXTURE);
    let sidecar = fixture_sidecar(FIXTURE, &report);
    let summary = sidecar
        .validate(
            &source,
            &context(FIXTURE),
            IngestionLimits::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(summary.units, 1);
    assert!(summary.partial);
    assert!(source.assertions.is_empty());
    assert!(sidecar.roles.is_empty());
    assert!(
        sidecar
            .units
            .iter()
            .all(|unit| unit.page_box.is_none() && unit.ocr_confidence.is_none())
    );
    let encoded = serde_json::to_string(&sidecar).unwrap();
    assert_eq!(ExtractedDocument::from_json(&encoded).unwrap(), sidecar);
    retain("provider-report.json", &report);
    retain("align-sidecar.json", &sidecar);
    retain("source-registration.json", &source);
}

#[test]
fn utf8_and_crlf_offsets_remain_bound_to_original_bytes() {
    let prefix = "Pr\u{00e9}face \u{03a9}.\r\n";
    let text = format!("{prefix}{FIXTURE}");
    let report = DeterministicReferenceModel::default()
        .extract(text.as_bytes())
        .unwrap();
    check_report_spans(&text, &report);
    assert_eq!(report.references[0].span.start, 26 + prefix.len());
    assert_eq!(report.callouts[0].span.start, 8 + prefix.len());
    let sidecar = fixture_sidecar(&text, &report);
    sidecar
        .validate(
            &document(&text),
            &context(&text),
            IngestionLimits::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
    let normalized = text.replace("\r\n", "\n");
    assert_eq!(
        sidecar
            .validate(
                &document(&text),
                &context(&normalized),
                IngestionLimits::default(),
                &AtomicBool::new(false)
            )
            .unwrap_err()
            .code(),
        "extraction_source_mismatch"
    );
}

#[test]
fn partial_loss_and_source_rights_are_not_hidden() {
    let report = DeterministicReferenceModel::default()
        .extract(FIXTURE.as_bytes())
        .unwrap();
    let mut sidecar = fixture_sidecar(FIXTURE, &report);
    sidecar
        .validate(
            &document(FIXTURE),
            &context(FIXTURE),
            IngestionLimits::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
    sidecar.diagnostics.clear();
    assert_eq!(
        sidecar
            .validate(
                &document(FIXTURE),
                &context(FIXTURE),
                IngestionLimits::default(),
                &AtomicBool::new(false)
            )
            .unwrap_err()
            .code(),
        "partial_extraction_diagnostic_required"
    );
    sidecar = fixture_sidecar(FIXTURE, &report);
    sidecar.units[0].span.end -= 1;
    assert!(
        sidecar
            .validate(
                &document(FIXTURE),
                &context(FIXTURE),
                IngestionLimits::default(),
                &AtomicBool::new(false)
            )
            .is_err()
    );
    sidecar = fixture_sidecar(FIXTURE, &report);
    let mut source = document(FIXTURE);
    source.sources[0].rights = SourceRights::Unknown;
    sidecar.source_rights = SourceRights::Unknown;
    let mut materials = context(FIXTURE);
    materials.sources.get_mut(SOURCE).unwrap().rights = SourceRights::Unknown;
    assert_eq!(
        sidecar
            .validate(
                &source,
                &materials,
                IngestionLimits::default(),
                &AtomicBool::new(false)
            )
            .unwrap_err()
            .code(),
        "extraction_rights_unavailable"
    );
}

#[test]
fn unsupported_format_and_bounded_input_fail_visibly() {
    let reference = DeterministicReferenceModel::default();
    assert!(matches!(
        reference.extract(b"\xff"),
        Err(ReferenceModelError::InvalidUtf8)
    ));
    let layout = FixtureTextLayoutExtractor::default();
    assert!(matches!(
        layout.extract(b"%PDF-1.7", LayoutLimits::default()),
        Err(LayoutError::UnsupportedInput)
    ));
    assert!(matches!(
        layout.extract(
            FIXTURE.as_bytes(),
            LayoutLimits {
                max_input_bytes: 4,
                max_pages: 1,
                max_tokens: 16
            }
        ),
        Err(LayoutError::InputTooLarge { limit: 4 })
    ));
    let absent = reference.extract(b"Assess context.").unwrap();
    assert!(absent.references.is_empty());
    assert!(
        absent
            .diagnostics
            .iter()
            .any(|item| item.code == "reference_section_not_found")
    );
}

#[test]
fn native_abstention_and_diagnostics_remain_supplier_claims() {
    let unknown = FIXTURE.replacen("[1]", "[9]", 1);
    let report = DeterministicReferenceModel::default()
        .extract(unknown.as_bytes())
        .unwrap();
    check_report_spans(&unknown, &report);
    assert_eq!(report.callouts[0].reference_id, None);
    assert_eq!(report.callouts[0].status, ExtractionStatus::Review);
    assert_eq!(report.callouts[0].confidence, 0.0);
    let bytes = serde_json::to_vec(&report).unwrap();
    assert_eq!(
        serde_json::from_slice::<ReferenceModelReport>(&bytes).unwrap(),
        report
    );
    retain("unknown-callout-report.json", &report);
    let malformed = FIXTURE.replacen("[1]", "[0]", 1);
    let report = DeterministicReferenceModel::default()
        .extract(malformed.as_bytes())
        .unwrap();
    assert!(report.callouts.is_empty());
    assert!(
        report
            .diagnostics
            .iter()
            .any(|item| item.code == "invalid_numeric_callout")
    );
    retain("malformed-callout-report.json", &report);
}
