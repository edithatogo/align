mod support;

use align::contracts::source_digest;
use align::ingestion::*;
use std::sync::atomic::AtomicBool;

fn stop() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn plain_text_preserves_original_bytes_and_round_trips_the_sidecar() {
    let (document, texts) = support::fixture();
    let extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &support::context(&texts),
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(extracted.units[0].span.start, 0);
    assert_eq!(extracted.units[0].span.end, 15);
    assert_eq!(
        extracted.units[0].span.sha256,
        source_digest(b"Assess context.")
    );
    let encoded = serde_json::to_string(&extracted).unwrap();
    assert_eq!(ExtractedDocument::from_json(&encoded).unwrap(), extracted);
    let summary = extracted
        .validate(
            &document,
            &support::context(&texts),
            IngestionLimits::default(),
            &stop(),
        )
        .unwrap();
    assert_eq!(summary.units, 1);
    assert!(!summary.partial);
}

#[test]
fn table_hierarchy_and_reading_order_survive_storage_reordering() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let mut extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &context,
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    let base = extracted.units[0].clone();
    extracted.format = ExtractionFormat::ExtractedJson;
    extracted.units = vec![
        StructuralUnit {
            id: "table".into(),
            structure: UnitKind::Table {
                rows: 1,
                columns: 1,
            },
            ..base.clone()
        },
        StructuralUnit {
            id: "row".into(),
            parent_id: Some("table".into()),
            structure: UnitKind::TableRow { row: 0 },
            ..base.clone()
        },
        StructuralUnit {
            id: "cell".into(),
            parent_id: Some("row".into()),
            structure: UnitKind::TableCell {
                row: 0,
                column: 0,
                row_span: 1,
                column_span: 1,
            },
            ..base
        },
    ];
    extracted.reading_order = vec!["table".into(), "row".into(), "cell".into()];
    let original = extracted
        .validate(&document, &context, IngestionLimits::default(), &stop())
        .unwrap();
    extracted.units.reverse();
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap(),
        original
    );
    extracted.units[0].structure = UnitKind::TableCell {
        row: 0,
        column: 1,
        row_span: 1,
        column_span: 1,
    };
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_table_cell"
    );
    extracted.units[0].structure = UnitKind::TableCell {
        row: 0,
        column: 0,
        row_span: 1,
        column_span: 1,
    };
    let mut duplicate = extracted.units[0].clone();
    duplicate.id = "overlapping-cell".into();
    extracted.units.push(duplicate);
    extracted.reading_order.push("overlapping-cell".into());
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "overlapping_table_cells"
    );
    extracted.units.pop();
    extracted.reading_order.pop();
    extracted.units[2].structure = UnitKind::Table {
        rows: 1,
        columns: 1_000_000,
    };
    extracted.units[0].structure = UnitKind::TableCell {
        row: 0,
        column: 0,
        row_span: 1,
        column_span: 1_000_000,
    };
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "ingestion_work_limit"
    );
}

#[test]
fn partial_ocr_and_role_uncertainty_require_explicit_diagnostics() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let mut extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &context,
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    extracted.completeness = Completeness::Partial;
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "partial_extraction_diagnostic_required"
    );
    extracted.diagnostics.push(ExtractionDiagnostic {
        code: DiagnosticCode::PartialExtraction,
        unit_id: None,
    });
    extracted.units[0].ocr_confidence = Some(0.7);
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "ocr_diagnostic_required"
    );
    extracted.diagnostics.push(ExtractionDiagnostic {
        code: DiagnosticCode::OcrUncertain,
        unit_id: Some("text".into()),
    });
    extracted.roles.push(RoleAnnotation {
        unit_id: "text".into(),
        actor: None,
        action: Some(TextRange {
            start: 0,
            end: 6,
            sha256: source_digest(b"Assess"),
        }),
        object: Some(TextRange {
            start: 7,
            end: 15,
            sha256: source_digest(b"context."),
        }),
        conditions: vec![],
        exceptions: vec![],
        negated: Some(false),
        uncertain: true,
    });
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "role_diagnostic_required"
    );
    extracted.diagnostics.push(ExtractionDiagnostic {
        code: DiagnosticCode::RoleUncertain,
        unit_id: Some("text".into()),
    });
    let summary = extracted
        .validate(&document, &context, IngestionLimits::default(), &stop())
        .unwrap();
    assert!(summary.partial);
    assert_eq!(summary.role_annotations, 1);
}

#[test]
fn source_changes_and_bad_span_hashes_are_rejected() {
    let (document, texts) = support::fixture();
    let mut extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &support::context(&texts),
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    let mut changed = texts.clone();
    changed.insert("source-a".into(), "Assess contexts".into());
    assert_eq!(
        extracted
            .validate(
                &document,
                &support::context(&changed),
                IngestionLimits::default(),
                &stop()
            )
            .unwrap_err()
            .code(),
        "extraction_source_mismatch"
    );
    extracted.units[0].span.sha256 = source_digest(b"another span");
    assert_eq!(
        extracted
            .validate(
                &document,
                &support::context(&texts),
                IngestionLimits::default(),
                &stop()
            )
            .unwrap_err()
            .code(),
        "extraction_span_digest_mismatch"
    );
}

#[test]
fn utf8_offsets_must_be_original_character_boundaries() {
    let (mut document, mut texts) = support::fixture();
    let source = "é context.";
    texts.insert("source-a".into(), source.into());
    document.sources[0].sha256 = source_digest(source.as_bytes());
    document.sources[0].byte_len = source.len() as u64;
    document.evidence[0].source_sha256 = source_digest(source.as_bytes());
    document.evidence[0].span_sha256 = source_digest(source.as_bytes());
    document.evidence[0].end = source.len() as u64;
    let context = support::context(&texts);
    let mut extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &context,
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    extracted.units[0].span.start = 1;
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_extraction_span"
    );
}

#[test]
fn cycles_duplicate_order_and_invalid_coordinates_fail_visibly() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let base = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &context,
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    let mut extracted = base.clone();
    extracted.units[0].parent_id = Some("text".into());
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "extraction_hierarchy_cycle"
    );
    extracted = base.clone();
    extracted.reading_order[0] = "missing".into();
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_reading_order"
    );
    extracted = base;
    extracted.units[0].page_box = Some(PageBox {
        page: 1,
        x: 0.9,
        y: 0.0,
        width: 0.2,
        height: 0.1,
    });
    assert_eq!(
        extracted
            .validate(&document, &context, IngestionLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_page_coordinates"
    );
}

#[test]
fn cancellation_and_budgets_precede_expensive_work() {
    let (document, texts) = support::fixture();
    let context = support::context(&texts);
    let extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &context,
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    assert_eq!(
        extracted
            .validate(
                &document,
                &context,
                IngestionLimits::default(),
                &AtomicBool::new(true)
            )
            .unwrap_err()
            .code(),
        "ingestion_cancelled"
    );
    assert_eq!(
        extracted
            .validate(
                &document,
                &context,
                IngestionLimits {
                    max_hashed_bytes: 1,
                    ..IngestionLimits::default()
                },
                &stop()
            )
            .unwrap_err()
            .code(),
        "ingestion_hash_limit"
    );
    assert_eq!(
        extracted
            .validate(
                &document,
                &context,
                IngestionLimits {
                    max_work: 1,
                    ..IngestionLimits::default()
                },
                &stop()
            )
            .unwrap_err()
            .code(),
        "ingestion_work_limit"
    );
}

#[test]
fn unsupported_format_or_extra_authority_fields_are_not_accepted() {
    let (document, texts) = support::fixture();
    let extracted = ExtractedDocument::plain_text(
        &document,
        "source-a",
        &support::context(&texts),
        IngestionLimits::default(),
        &stop(),
    )
    .unwrap();
    let mut value = serde_json::to_value(extracted).unwrap();
    value["format"] = serde_json::json!("pdf");
    assert_eq!(
        ExtractedDocument::from_json(&value.to_string())
            .unwrap_err()
            .code(),
        "invalid_ingestion_json"
    );
    value["format"] = serde_json::json!("plain_text");
    value["accepted"] = serde_json::json!(true);
    assert!(ExtractedDocument::from_json(&value.to_string()).is_err());
}
