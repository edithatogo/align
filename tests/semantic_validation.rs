use align::interchange::*;
use std::sync::atomic::AtomicBool;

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
