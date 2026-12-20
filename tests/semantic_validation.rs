use align::interchange::*;
use std::sync::atomic::AtomicBool;

#[cfg(feature = "semantic")]
mod support;

fn stop() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn empty_oversized_and_cancelled_requests_fail_in_every_feature_set() {
    assert_eq!(
        validate_documentary_rdf(" ", InterchangeLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "empty_interchange_input"
    );
    assert_eq!(
        validate_documentary_rdf(
            "too many bytes",
            InterchangeLimits {
                max_bytes: 2,
                ..InterchangeLimits::default()
            },
            &stop()
        )
        .unwrap_err()
        .code(),
        "interchange_byte_limit"
    );
    assert_eq!(
        validate_documentary_rdf(
            "source",
            InterchangeLimits::default(),
            &AtomicBool::new(true)
        )
        .unwrap_err()
        .code(),
        "interchange_cancelled"
    );
}

#[cfg(not(feature = "semantic"))]
#[test]
fn native_backend_absence_is_not_reported_as_conformance() {
    assert_eq!(
        validate_documentary_rdf(
            include_str!("fixtures/interchange/valid.ttl"),
            InterchangeLimits::default(),
            &stop()
        )
        .unwrap_err()
        .code(),
        "optional_backend_unavailable"
    );
}

#[cfg(feature = "semantic")]
#[test]
fn real_shacl_engine_accepts_the_positive_documentary_fixture() {
    let validation = validate_documentary_rdf(
        include_str!("fixtures/interchange/valid.ttl"),
        InterchangeLimits::default(),
        &stop(),
    )
    .unwrap();
    assert!(validation.conforms);
    assert_eq!(validation.violations, 0);
    assert_eq!(validation.profile, "shacl-rec-2017-07-20");
    assert_eq!(validation.backend_revision, "purrdf.5.1.2");
}

#[cfg(feature = "semantic")]
#[test]
fn missing_fields_wrong_datatypes_and_forced_exact_match_fail_native_shapes() {
    let positive = include_str!("fixtures/interchange/valid.ttl");
    for negative in [
        positive.replace("a:methodRevision \"manual.v1\" ;", ""),
        positive.replace("a:schemaVersion 1", "a:schemaVersion \"one\""),
        positive.replace(
            "a:relation a:full",
            "a:relation <http://www.w3.org/2004/02/skos/core#exactMatch>",
        ),
    ] {
        let validation =
            validate_documentary_rdf(&negative, InterchangeLimits::default(), &stop()).unwrap();
        assert!(!validation.conforms);
        assert!(validation.violations > 0);
    }
}

#[cfg(feature = "semantic")]
#[test]
fn parse_failure_resource_refusal_and_nonconformance_are_separate() {
    assert_eq!(
        validate_documentary_rdf("<malformed", InterchangeLimits::default(), &stop())
            .unwrap_err()
            .code(),
        "invalid_rdf"
    );
    assert_eq!(
        validate_documentary_rdf(
            include_str!("fixtures/interchange/valid.ttl"),
            InterchangeLimits {
                max_rdf_triples: 1,
                ..InterchangeLimits::default()
            },
            &stop()
        )
        .unwrap_err()
        .code(),
        "semantic_triple_limit"
    );
    let unrelated = "<urn:unrelated> <urn:property> <urn:value> .";
    assert!(
        !validate_documentary_rdf(unrelated, InterchangeLimits::default(), &stop())
            .unwrap()
            .conforms
    );
}

/// The Python reference consumes this observation from an actual native log.
/// Ordinary conformance assertions still run when stdout capture is enabled.
#[cfg(feature = "semantic")]
#[test]
fn fixed_profile_matches_retained_python_differential_cases() {
    use align::contracts::source_digest;
    use serde::Deserialize;
    use serde_json::json;
    use std::collections::BTreeSet;

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Edit {
        old: String,
        new: String,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Case {
        id: String,
        expected: String,
        #[serde(default)]
        edits: Vec<Edit>,
        input: Option<String>,
        // Detailed path/component expectations belong to the independent oracle.
        #[serde(rename = "required_result")]
        _required_result: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Fixtures {
        fixture_version: u32,
        cases: Vec<Case>,
    }

    const BASE: &str = include_str!("fixtures/interchange/valid.ttl");
    const CASES: &str = include_str!("fixtures/interchange/differential/cases.json");
    const SHAPES: &str = include_str!("fixtures/interchange/differential/documentary-shapes.ttl");
    const PROJECTION: &str = include_str!("fixtures/interchange/differential/projection.ttl");
    const SOURCE: &str = include_str!("../src/interchange.rs");
    const SHAPE_MARKER: &str = "const DOCUMENTARY_SHAPES: &str = r#\"";
    assert_eq!(SOURCE.matches(SHAPE_MARKER).count(), 1);
    let (_, literal) = SOURCE.split_once(SHAPE_MARKER).unwrap();
    let (native_shape, _) = literal.split_once("\"#;").unwrap();
    assert_eq!(native_shape.trim(), SHAPES.trim(), "fixed shape drift");

    let fixtures: Fixtures = serde_json::from_str(CASES).unwrap();
    assert_eq!(fixtures.fixture_version, 1);
    assert_eq!(
        fixtures.cases.len(),
        22,
        "empty or changed fixture inventory"
    );
    let mut ids = BTreeSet::new();
    let mut observations = Vec::new();
    for case in fixtures.cases {
        assert!(ids.insert(case.id.clone()), "duplicate fixture identity");
        assert!(case.input.is_none() || case.edits.is_empty());
        let mut input = case.input.unwrap_or_else(|| BASE.into());
        for edit in case.edits {
            assert!(!edit.old.is_empty());
            assert_eq!(input.matches(edit.old.as_str()).count(), 1, "{}", case.id);
            input = input.replacen(edit.old.as_str(), &edit.new, 1);
        }
        let outcome = match validate_documentary_rdf(&input, InterchangeLimits::default(), &stop())
        {
            Ok(validation) => {
                assert_eq!(validation.profile, SHACL_PROFILE);
                assert_eq!(validation.backend_revision, SEMANTIC_BACKEND_REVISION);
                assert_eq!(validation.input_sha256, source_digest(input.as_bytes()));
                assert_eq!(validation.conforms, validation.violations == 0);
                json!({
                    "status": if validation.conforms { "conforming" } else { "nonconforming" },
                    "violations": validation.violations,
                })
            }
            Err(error) => {
                assert_eq!(error.code(), "invalid_rdf", "{}", case.id);
                json!({"status": "parse_error", "error_code": error.code()})
            }
        };
        assert_eq!(outcome["status"], case.expected, "{}", case.id);
        observations.push(json!({
            "id": case.id,
            "input_sha256": source_digest(input.as_bytes()),
            "outcome": outcome,
        }));
    }

    // Reuse the existing synthetic document/review fixture. Expected RDF is
    // handwritten separately; Python checks graph equality and direction/PROV.
    let (document, texts) = support::fixture();
    let reviewed = support::reviewed(&document, &texts);
    let mut projections = Vec::new();
    for (state, selection) in [
        ("proposed", None),
        ("documentary_reviewed", Some(&reviewed)),
    ] {
        let bundle = export_bundle(
            &document,
            selection,
            true,
            InterchangeLimits::default(),
            &stop(),
        )
        .unwrap();
        let projection = bundle.projection.unwrap();
        projections.push(json!({
            "review_state": state,
            "canonical_json": bundle.canonical_json,
            "document_sha256": bundle.document_sha256,
            "rdf_turtle": projection.rdf_turtle,
            "rdf_sha256": projection.rdf_sha256,
        }));
    }
    println!(
        "ALIGN_SEMANTIC_DIFFERENTIAL_V1={}",
        json!({
            "profile": SHACL_PROFILE,
            "backend_revision": SEMANTIC_BACKEND_REVISION,
            "bindings": {
                "base_fixture_sha256": source_digest(BASE.as_bytes()),
                "fixture_manifest_sha256": source_digest(CASES.as_bytes()),
                "shape_fixture_sha256": source_digest(SHAPES.as_bytes()),
                "projection_fixture_sha256": source_digest(PROJECTION.as_bytes()),
                "interchange_source_sha256": source_digest(SOURCE.as_bytes()),
                "native_test_source_sha256": source_digest(include_bytes!("semantic_validation.rs")),
                "support_source_sha256": source_digest(include_bytes!("support/mod.rs")),
            },
            "cases": observations,
            "projections": projections,
        })
    );
}
