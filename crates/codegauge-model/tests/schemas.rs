use codegauge_model::{ErrorDocument, ResultDocumentV2};
use schemars::schema_for;
use serde_json::Value;

#[test]
fn checked_in_schemas_match_authoritative_dtos() {
    let result_v1: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-result-v1.schema.json"
    ))
    .unwrap();
    let result_v2: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-result-v2.schema.json"
    ))
    .unwrap();
    let error: Value = serde_json::from_str(include_str!(
        "../../../schemas/codegauge-error-v1.schema.json"
    ))
    .unwrap();
    assert_eq!(result_v1["$id"], "codegauge-result/v1");
    assert_eq!(result_v2["$id"], "codegauge-result/v2");
    assert_eq!(error["$id"], "codegauge-error/v1");
    assert_eq!(
        result_v1["$defs"]["InputArtifact"]["properties"]["sha256"]["$ref"],
        "#/$defs/Sha256Digest"
    );
    assert_eq!(
        error["$defs"]["ErrorDetails"]["properties"]["sha256"]["anyOf"][0]["$ref"],
        "#/$defs/Sha256Digest"
    );
    assert_eq!(
        result_v1["$defs"]["Sha256Digest"]["pattern"],
        "^[0-9a-f]{64}$"
    );
    assert_eq!(error["$defs"]["Sha256Digest"]["pattern"], "^[0-9a-f]{64}$");
    let mut generated_result_v2 = serde_json::to_value(schema_for!(ResultDocumentV2)).unwrap();
    let mut generated_error = serde_json::to_value(schema_for!(ErrorDocument)).unwrap();
    generated_result_v2["$id"] = result_v2["$id"].clone();
    generated_error["$id"] = error["$id"].clone();
    assert_eq!(
        result_v1["$defs"]["ProfileId"]["enum"],
        serde_json::json!(["jvm-jacoco-v1"])
    );
    assert_eq!(
        result_v2["$defs"]["TypescriptProfileV2Id"]["enum"],
        serde_json::json!(["typescript-oxc-istanbul-v2"])
    );
    assert!(
        result_v2["$defs"]["AnalysisV2"]["required"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("evidence"))
    );
    assert!(result_v1["$defs"]["Provenance"]["properties"]["inputs"].is_object());
    assert_eq!(result_v2, generated_result_v2);
    assert_eq!(error, generated_error);
}
