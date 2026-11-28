#![forbid(unsafe_code)]

use codegauge_application::{
    AnalysisError, Analyzer, FsArtifactReader, ProviderRegistry, canonical_error_json,
    canonical_result_json, format_canonical_number, profile_id, sha256_hex,
};
use codegauge_core::{CrapInput, calculate_crap};
use codegauge_model::{
    AnalysisInput, AnalysisStatus, ErrorCode, ErrorDocument, InputRole, ProfileId, ResultDocument,
    ResultDocumentV2, SymbolResult,
};
use codegauge_provider_jacoco::{DiagnosticCode, JacocoProvider, ProviderObservations, collect};
use codegauge_provider_typescript::TypescriptProvider;
use schemars::schema_for;
use serde_json::Value;
use std::path::Path;

const VALID_PATH: &str = "../../fixtures/jacoco/valid-methods.xml";
const GOLDEN: &str = include_str!("../../../tests/golden/valid-methods.json");
const TYPESCRIPT_COVERAGE_PATH: &str = "../../fixtures/typescript/valid-coverage.json";
const TYPESCRIPT_SOURCE_PATH: &str = "../../fixtures/typescript/valid.ts";
const TYPESCRIPT_GOLDEN: &str = include_str!("../../../tests/golden/typescript-valid.json");

fn fixture(name: &str) -> &'static [u8] {
    match name {
        "valid" => include_bytes!("../../../fixtures/jacoco/valid-methods.xml"),
        "duplicate" => include_bytes!("../../../fixtures/jacoco/duplicate-identity.xml"),
        "descriptor" => include_bytes!("../../../fixtures/jacoco/invalid-descriptor.xml"),
        "malformed" => include_bytes!("../../../fixtures/jacoco/malformed.xml"),
        "kover" => include_bytes!("../../../fixtures/jacoco/native-kover.xml"),
        "doctype" => include_bytes!("../../../fixtures/jacoco/doctype.xml"),
        "entity" => include_bytes!("../../../fixtures/jacoco/entity.xml"),
        "encoding" => include_bytes!("../../../fixtures/jacoco/unsupported-encoding.xml"),
        _ => panic!("unknown fixture {name}"),
    }
}

fn observed<'a>(report: &'a ProviderObservations, id: &str) -> &'a SymbolResult {
    report
        .symbols
        .iter()
        .find(|symbol| symbol.symbol.id() == id)
        .unwrap_or_else(|| panic!("missing symbol {id}"))
}

fn result_symbol<'a>(result: &'a ResultDocument, id: &str) -> &'a SymbolResult {
    result
        .symbols
        .iter()
        .find(|symbol| symbol.symbol.id() == id)
        .unwrap_or_else(|| panic!("missing result symbol {id}"))
}

fn has_diagnostic(report: &ProviderObservations, code: DiagnosticCode) -> bool {
    report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

fn analyzer() -> Analyzer<FsArtifactReader> {
    let mut registry = ProviderRegistry::new();
    registry.register(JacocoProvider::new());
    Analyzer::new(FsArtifactReader, registry)
}

fn typescript_analyzer() -> Analyzer<FsArtifactReader> {
    let mut registry = ProviderRegistry::new();
    registry.register(TypescriptProvider::new());
    Analyzer::new(FsArtifactReader, registry)
}

fn valid_result() -> (ResultDocument, Vec<codegauge_application::Diagnostic>) {
    analyzer()
        .analyze_with_diagnostics(ProfileId::JvmJacocoV1, Path::new(VALID_PATH))
        .unwrap()
}

fn score(complexity: f64, coverage: f64) -> f64 {
    calculate_crap(CrapInput {
        cyclomatic_complexity: complexity,
        coverage,
    })
    .unwrap()
    .value()
}

fn mask_timestamp(value: &mut Value) {
    let provenance = value
        .get_mut("provenance")
        .and_then(Value::as_object_mut)
        .expect("result provenance");
    let timestamp = provenance
        .get("analysis_timestamp")
        .and_then(Value::as_str)
        .expect("analysis timestamp");
    assert!(timestamp.contains('T') && timestamp.ends_with('Z'));
    provenance.insert(
        "analysis_timestamp".into(),
        Value::String("<masked>".into()),
    );
}
#[test]
fn valid_vector_covers_edges_overloads_generated_methods_and_core_join() {
    let report = collect(fixture("valid")).unwrap();
    assert_eq!(report.symbols.len(), 10);
    assert_eq!(report.diagnostics.len(), 4);
    assert!(
        report
            .symbols
            .iter()
            .all(|symbol| symbol.metrics.crap.is_none())
    );

    for (id, complexity, coverage, expected) in [
        ("java:com/acme/Order#full()V", 7.0, 1.0, 7.0),
        ("java:com/acme/Order#zero()V", 3.0, 0.0, 12.0),
        ("java:com/acme/Order#partial(I)V", 7.0, 0.7, 8.323),
    ] {
        let symbol = observed(&report, id);
        assert_eq!(symbol.complexity.as_ref().unwrap().value, complexity);
        assert_eq!(symbol.coverage.as_ref().unwrap().ratio, coverage);
        assert_eq!(score(complexity, coverage), expected);
    }
    for name in ["missing", "invalid", "zero-denominator", "optional-only"] {
        assert!(
            !report
                .symbols
                .iter()
                .any(|symbol| symbol.symbol.name() == name)
        );
    }
    for id in [
        "java:com/acme/Order#overload()V",
        "java:com/acme/Order#overload(I)V",
    ] {
        assert!(report.symbols.iter().any(|symbol| symbol.symbol.id() == id));
    }
    for name in ["<init>", "<clinit>", "synthetic", "bridge", "lambda$run$0"] {
        assert!(
            report
                .symbols
                .iter()
                .any(|symbol| symbol.symbol.name() == name)
        );
    }
    for code in [
        DiagnosticCode::MissingRequiredCounter,
        DiagnosticCode::InvalidRequiredCounter,
        DiagnosticCode::ZeroDenominator,
    ] {
        assert!(has_diagnostic(&report, code));
    }

    let (result, _) = valid_result();
    assert_eq!(result.analysis.status, AnalysisStatus::Partial);
    assert_eq!(
        result_symbol(&result, "java:com/acme/Order#full()V")
            .metrics
            .crap,
        Some(score(7.0, 1.0))
    );
    assert!(!canonical_result_json(&result).contains("policy"));
}
#[test]
fn invalid_hostile_and_limit_vectors_are_rejected_or_indeterminate() {
    for name in [
        "duplicate",
        "descriptor",
        "malformed",
        "doctype",
        "entity",
        "encoding",
    ] {
        assert!(collect(fixture(name)).is_err(), "accepted {name}");
    }
    let too_large_count = br#"<report><class name="C"><method name="m" desc="()V"><counter type="COMPLEXITY" missed="1000000001" covered="0"/><counter type="INSTRUCTION" missed="0" covered="1"/></method></class></report>"#;
    let report = collect(too_large_count).unwrap();
    assert!(report.symbols.is_empty());
    assert!(has_diagnostic(
        &report,
        DiagnosticCode::InvalidRequiredCounter
    ));

    let nested = format!(
        "<report>{}{}</report>",
        "<group>".repeat(129),
        "</group>".repeat(129)
    );
    assert!(collect(nested.as_bytes()).is_err());
    let classes = (0..100_001)
        .map(|index| format!("<class name=\"C{index}\"/>"))
        .collect::<String>();
    assert!(collect(format!("<report>{classes}</report>").as_bytes()).is_err());
    let methods = (0..100_001)
        .map(|index| format!("<method name=\"m{index}\" desc=\"()V\"/>"))
        .collect::<String>();
    assert!(
        collect(format!("<report><class name=\"C\">{methods}</class></report>").as_bytes())
            .is_err()
    );
    let counters = (0..17)
        .map(|index| format!("<counter type=\"X{index}\" missed=\"0\" covered=\"1\"/>"))
        .collect::<String>();
    assert!(collect(
        format!(
            "<report><class name=\"C\"><method name=\"m\" desc=\"()V\">{counters}</method></class></report>"
        )
        .as_bytes()
    )
    .is_err());
    assert!(collect(&vec![b' '; 64 * 1024 * 1024 + 1]).is_err());
}

#[test]
fn native_kover_without_complexity_is_incompatible() {
    let error = analyzer()
        .analyze(
            ProfileId::JvmJacocoV1,
            Path::new("../../fixtures/jacoco/native-kover.xml"),
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::IncompatibleMeasurements);
    assert_eq!(
        error.details().path.as_deref(),
        Some("../../fixtures/jacoco/native-kover.xml")
    );
}

#[test]
fn schemas_equal_authoritative_dtos_and_contract_documents_parse() {
    let checked_result_v1: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-result-v1.schema.json"
    ))
    .unwrap();
    let checked_result_v2: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-result-v2.schema.json"
    ))
    .unwrap();
    let checked_error: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-error-v1.schema.json"
    ))
    .unwrap();
    let mut generated_result_v2 = serde_json::to_value(schema_for!(ResultDocumentV2)).unwrap();
    let mut generated_error = serde_json::to_value(schema_for!(ErrorDocument)).unwrap();
    generated_result_v2["$id"] = checked_result_v2["$id"].clone();
    generated_error["$id"] = checked_error["$id"].clone();
    assert_eq!(checked_result_v1["$id"], "codegauge-result/v1");
    assert_eq!(checked_result_v2["$id"], "codegauge-result/v2");
    assert_eq!(checked_error["$id"], "codegauge-error/v1");
    assert_eq!(
        checked_result_v1["$defs"]["ProfileId"]["enum"],
        serde_json::json!(["jvm-jacoco-v1"])
    );
    assert_eq!(checked_result_v2, generated_result_v2);
    assert_eq!(checked_error, generated_error);

    let (result, _) = valid_result();
    assert_eq!(result.profile, ProfileId::JvmJacocoV1);
    let parsed: ResultDocument = serde_json::from_str(&canonical_result_json(&result)).unwrap();
    assert_eq!(parsed.schema, result.schema);
    assert_eq!(parsed.symbols.len(), 10);

    let invalid = analyzer()
        .analyze(
            ProfileId::JvmJacocoV1,
            Path::new("../../fixtures/jacoco/malformed.xml"),
        )
        .unwrap_err();
    assert_eq!(invalid.code(), ErrorCode::InvalidInput);
    assert_eq!(
        invalid.details().path.as_deref(),
        Some("../../fixtures/jacoco/malformed.xml")
    );
    assert_eq!(
        invalid
            .details()
            .sha256
            .as_ref()
            .map(|digest| digest.as_str()),
        Some(sha256_hex(fixture("malformed")).as_str())
    );
    let parsed: ErrorDocument =
        serde_json::from_str(&canonical_error_json(&invalid.document())).unwrap();
    assert_eq!(parsed, invalid.document());

    let unsupported = AnalysisError::unsupported_profile("unknown-v1");
    assert!(unsupported.details().path.is_none() && unsupported.details().sha256.is_none());
    let unsupported_json = canonical_error_json(&unsupported.document());
    assert!(!unsupported_json.contains("PASS") && !unsupported_json.contains("FAIL"));
}

#[test]
fn golden_order_summary_digest_and_numbers_are_stable_except_timestamp() {
    let (result, _) = valid_result();
    let encoded = canonical_result_json(&result);
    assert!(encoded.ends_with('\n'));
    assert_eq!(result.provenance.input.sha256, sha256_hex(fixture("valid")));
    assert!(
        result
            .symbols
            .windows(2)
            .all(|pair| pair[0].symbol.id().as_bytes() <= pair[1].symbol.id().as_bytes())
    );
    let scores = result
        .symbols
        .iter()
        .map(|symbol| symbol.metrics.crap.unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        result.summary.crap.as_ref().unwrap().max,
        scores.iter().copied().reduce(f64::max)
    );
    assert_eq!(
        result.summary.crap.as_ref().unwrap().mean,
        Some(scores.iter().sum::<f64>() / scores.len() as f64)
    );
    for (value, expected) in [
        (0.0000000000005, "0"),
        (0.0000000000015, "0.000000000002"),
        (12.340000000000, "12.34"),
        (-0.0, "0"),
    ] {
        assert_eq!(format_canonical_number(value), expected);
    }

    let mut actual: Value = serde_json::from_str(&encoded).unwrap();
    mask_timestamp(&mut actual);
    assert_eq!(actual, serde_json::from_str::<Value>(GOLDEN).unwrap());
    assert!(!encoded.contains("PASS") && !encoded.contains("FAIL"));
}

#[test]
fn bounded_formula_properties_hold_for_all_test_domain_values() {
    for complexity in (1..=32).map(f64::from) {
        let scores = (0..=64)
            .map(|step| score(complexity, step as f64 / 64.0))
            .collect::<Vec<_>>();
        assert!(scores.windows(2).all(|pair| pair[0] >= pair[1]));
        assert_eq!(score(complexity, 1.0), complexity);
    }
    for coverage in (0..=64).map(|step| step as f64 / 64.0) {
        let scores = (1..=32)
            .map(|complexity| score(complexity as f64, coverage))
            .collect::<Vec<_>>();
        assert!(scores.windows(2).all(|pair| pair[0] <= pair[1]));
    }
}

#[test]
fn renamed_jvm_profile_is_canonical_and_legacy_names_are_rejected() {
    assert_eq!(profile_id("jvm-jacoco-v1"), Some(ProfileId::JvmJacocoV1));
    assert!(profile_id("java-jacoco-v1").is_none());
    assert!(profile_id("kotlin-jacoco-v1").is_none());
    assert!(profile_id("kotlin-kover-v1").is_none());
}

#[test]
fn repeatability_and_descriptor_identity_have_no_path_range_or_policy_fallback() {
    let (first, _) = valid_result();
    let (second, _) = valid_result();
    assert_eq!(
        first.provenance.input.sha256,
        second.provenance.input.sha256
    );
    let mut first_json: Value = serde_json::from_str(&canonical_result_json(&first)).unwrap();
    let mut second_json: Value = serde_json::from_str(&canonical_result_json(&second)).unwrap();
    mask_timestamp(&mut first_json);
    mask_timestamp(&mut second_json);
    assert_eq!(first_json, second_json);

    let report = collect(fixture("valid")).unwrap();
    let overloads = report
        .symbols
        .iter()
        .filter(|symbol| symbol.symbol.name() == "overload")
        .map(|symbol| symbol.symbol.id())
        .collect::<Vec<_>>();
    assert_eq!(
        overloads,
        [
            "java:com/acme/Order#overload()V",
            "java:com/acme/Order#overload(I)V"
        ]
    );
    for symbol in report.symbols {
        let identity = serde_json::to_value(symbol.symbol).unwrap();
        assert!(identity.get("path").is_none());
        assert!(identity.get("start_line").is_none());
        assert!(identity.get("range").is_none());
    }
}

#[test]
fn typescript_vector_emits_role_provenance_and_stable_golden() {
    let inputs = [
        AnalysisInput {
            role: InputRole::Source,
            path: TYPESCRIPT_SOURCE_PATH.into(),
        },
        AnalysisInput {
            role: InputRole::Coverage,
            path: TYPESCRIPT_COVERAGE_PATH.into(),
        },
    ];
    let (result, diagnostics) = typescript_analyzer()
        .analyze_with_diagnostics(ProfileId::TypescriptOxcIstanbulV2, &inputs)
        .unwrap();
    assert!(diagnostics.is_empty());
    assert_eq!(result.schema, codegauge_model::ResultSchemaId::V2);
    assert_eq!(result.profile, ProfileId::TypescriptOxcIstanbulV2);
    let evidence = result.analysis.evidence.as_ref().unwrap();
    assert_eq!(evidence.measured, result.symbols.len() as u64);
    assert_eq!(evidence.omitted, evidence.omissions.len() as u64);
    assert_eq!(
        evidence.expected,
        evidence.measured + evidence.omitted + evidence.excluded
    );
    assert_eq!(evidence.excluded, 0);
    assert_eq!(result.provenance.provider, "typescript-oxc-istanbul");
    assert_eq!(result.provenance.inputs.len(), 2);
    assert_eq!(result.provenance.inputs[0].role, InputRole::Coverage);
    assert_eq!(result.provenance.inputs[1].role, InputRole::Source);
    assert!(result.symbols.iter().all(|symbol| {
        symbol.symbol.language() == "typescript"
            && symbol.metrics.crap.is_some()
            && symbol.complexity.is_some()
            && symbol.coverage.is_some()
    }));

    let mut actual: Value = serde_json::from_str(&canonical_result_json(&result)).unwrap();
    mask_timestamp(&mut actual);
    assert_eq!(
        actual,
        serde_json::from_str::<Value>(TYPESCRIPT_GOLDEN).unwrap()
    );
}

#[test]
fn typescript_hostile_coverage_vectors_reject_without_fallback() {
    for coverage_path in [
        "../../fixtures/typescript/raw-v8.json",
        "../../fixtures/typescript/malformed.json",
    ] {
        let error = typescript_analyzer()
            .analyze(
                ProfileId::TypescriptOxcIstanbulV2,
                &[
                    AnalysisInput {
                        role: InputRole::Coverage,
                        path: coverage_path.into(),
                    },
                    AnalysisInput {
                        role: InputRole::Source,
                        path: TYPESCRIPT_SOURCE_PATH.into(),
                    },
                ][..],
            )
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::InvalidInput);
        assert_eq!(error.details().path.as_deref(), Some(coverage_path));
    }
}

#[test]
fn typescript_reordered_inputs_are_timestamp_masked_identical() {
    let first = typescript_analyzer()
        .analyze(
            ProfileId::TypescriptOxcIstanbulV2,
            &[
                AnalysisInput {
                    role: InputRole::Coverage,
                    path: TYPESCRIPT_COVERAGE_PATH.into(),
                },
                AnalysisInput {
                    role: InputRole::Source,
                    path: TYPESCRIPT_SOURCE_PATH.into(),
                },
            ][..],
        )
        .unwrap();
    let second = typescript_analyzer()
        .analyze(
            ProfileId::TypescriptOxcIstanbulV2,
            &[
                AnalysisInput {
                    role: InputRole::Source,
                    path: TYPESCRIPT_SOURCE_PATH.into(),
                },
                AnalysisInput {
                    role: InputRole::Coverage,
                    path: TYPESCRIPT_COVERAGE_PATH.into(),
                },
            ][..],
        )
        .unwrap();
    let mut first_json: Value = serde_json::from_str(&canonical_result_json(&first)).unwrap();
    let mut second_json: Value = serde_json::from_str(&canonical_result_json(&second)).unwrap();
    mask_timestamp(&mut first_json);
    mask_timestamp(&mut second_json);
    assert_eq!(first_json, second_json);
}

#[test]
fn typescript_tsx_scope_is_supported_by_the_pinned_oxc_parser() {
    let result = typescript_analyzer()
        .analyze(
            ProfileId::TypescriptOxcIstanbulV2,
            &[
                AnalysisInput {
                    role: InputRole::Coverage,
                    path: "../../fixtures/typescript/tsx-coverage.json".into(),
                },
                AnalysisInput {
                    role: InputRole::Source,
                    path: "../../fixtures/typescript/tsx.tsx".into(),
                },
            ][..],
        )
        .unwrap();
    assert_eq!(result.symbols.len(), 1);
    assert_eq!(result.symbols[0].symbol.language(), "typescript");
}
