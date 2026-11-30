#[rustfmt::skip]
mod tests {
use serde_json::Value; use std::process::Command; use std::time::{SystemTime,UNIX_EPOCH};
const VALID:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../fixtures/jacoco/valid-methods.xml"); const MALFORMED:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../fixtures/jacoco/malformed.xml");
const OFFICIAL_JACOCO:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../fixtures/jacoco/official-report.xml");
fn run(a:&[&str])->(i32,String,String){let o=Command::new(std::env::var("CARGO_BIN_EXE_codegauge").unwrap()).args(a).output().unwrap();(o.status.code().unwrap(),String::from_utf8(o.stdout).unwrap(),String::from_utf8(o.stderr).unwrap())}
fn code(s:&str)->String{serde_json::from_str::<Value>(s).unwrap()["code"].as_str().unwrap().into()}
#[test]fn profiles_and_version_are_exact(){assert_eq!(run(&["profiles"]),(0,"jvm-jacoco-v1\ntypescript-oxc-istanbul-v2\n".into(),"".into()));assert_eq!(run(&["version"]),(0,concat!("codegauge ",env!("CARGO_PKG_VERSION"),"\n").into(),"".into()));}
#[test]
fn help_is_available_at_the_top_level_and_for_analyze() {
    let (status, stdout, stderr) = run(&["--help"]);
    assert_eq!(status, 0, "stdout: {stdout}\nstderr: {stderr}");
    assert!(stderr.is_empty());
    for text in ["Usage:", "Commands:", "analyze", "profiles", "version"] {
        assert!(stdout.contains(text), "missing {text:?} in help:\n{stdout}");
    }

    let (status, stdout, stderr) = run(&["analyze", "--help"]);
    assert_eq!(status, 0, "stdout: {stdout}\nstderr: {stderr}");
    assert!(stderr.is_empty());
    for text in [
        "Usage:",
        "--profile",
        "jvm-jacoco-v1",
        "typescript-oxc-istanbul-v2",
        "--input",
        "ROLE=PATH",
        "--format",
        "json",
    ] {
        assert!(stdout.contains(text), "missing {text:?} in analyze help:\n{stdout}");
    }
}
#[test]fn analyze_accepts_official_jacoco_report(){let input=format!("coverage={OFFICIAL_JACOCO}");let(s,o,_)=run(&["analyze","--profile","jvm-jacoco-v1","--input",&input,"--format","json"]);assert_eq!(s,0);let value:Value=serde_json::from_str(&o).unwrap();assert_eq!(value["schema"],"codegauge-result/v1");assert_eq!(value["analysis"]["status"],"COMPLETE");assert!(value["symbols"].as_array().unwrap().iter().any(|symbol|symbol["symbol"]["id"]=="java:com/acme/Fixture#covered()I"));}
  #[test]fn analyze_emits_one_json_document_and_maps_outcomes(){let(s,o,e)=run(&["analyze","--profile","jvm-jacoco-v1","--input",&format!("coverage={VALID}"),"--format","json"]);assert_eq!(s,6);assert_eq!(serde_json::from_str::<Value>(&o).unwrap()["analysis"]["status"],"PARTIAL");assert!(!e.is_empty()&&!o.contains("PASS")&&!o.contains("FAIL"));for(a,x)in[(vec!["analyze","--profile","jvm-jacoco-v1","--input","coverage=missing.xml","--format","json"],(3,"INPUT_NOT_FOUND")),(vec!["analyze","--profile","unknown-v1","--input","coverage=missing.xml","--format","json"],(4,"UNSUPPORTED_PROFILE"))]{let(s,o,_)=run(&a);assert_eq!((s,code(&o)),(x.0,x.1.into()));}let malformed=format!("coverage={MALFORMED}");let(s,o,_)=run(&["analyze","--profile","jvm-jacoco-v1","--input",&malformed,"--format","json"]);assert_eq!((s,code(&o)),(5,"INVALID_INPUT".into()));}
 #[test]fn args_partial_incompatible_and_internal_exit_are_stable(){let(s,o,e)=run(&["analyze","--profile","jvm-jacoco-v1","--input","coverage=missing.xml","--format","text"]);assert_eq!((s,code(&o)),(2,"CLI_ERROR".into()));assert!(!e.is_empty());let f=std::env::temp_dir().join(format!("codegauge-full-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::write(&f,"<report><class name=\"C\"><method name=\"m\" desc=\"()V\"><counter type=\"COMPLEXITY\" missed=\"0\" covered=\"1\"/><counter type=\"INSTRUCTION\" missed=\"0\" covered=\"1\"/></method></class></report>").unwrap();let input=format!("coverage={}",f.to_str().unwrap());let(s,o,_)=run(&["analyze","--profile","jvm-jacoco-v1","--input",&input,"--format","json"]);std::fs::remove_file(f).unwrap();assert_eq!(s,0);assert_eq!(serde_json::from_str::<Value>(&o).unwrap()["analysis"]["status"],"COMPLETE");let p=std::env::temp_dir().join(format!("codegauge-empty-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));std::fs::write(&p,"<report/>").unwrap();let input=format!("coverage={}",p.to_str().unwrap());let(s,o,_)=run(&["analyze","--profile","jvm-jacoco-v1","--input",&input,"--format","json"]);std::fs::remove_file(p).unwrap();assert_eq!((s,code(&o)),(6,"INCOMPATIBLE_MEASUREMENTS".into()));assert_eq!(codegauge_application::exit_code_for_error(codegauge_model::ErrorCode::InternalError),10);}
  #[test]fn typed_input_syntax_errors_and_duplicates_are_stable(){for input in ["coverage","covrage=report.xml","coverage="]{let(s,o,e)=run(&["analyze","--profile","jvm-jacoco-v1","--input",input,"--format","json"]);assert_eq!((s,code(&o)),(2,"CLI_ERROR".into()));assert!(!e.is_empty());}let(s,o,e)=run(&["analyze","--profile","jvm-jacoco-v1","--format","json"]);assert_eq!((s,code(&o)),(5,"INVALID_INPUT".into()));assert!(!e.is_empty());let(s,o,e)=run(&["analyze","--profile","jvm-jacoco-v1","--input","coverage=duplicate.xml","--input","coverage=duplicate.xml","--format","json"]);assert_eq!((s,code(&o)),(5,"INVALID_INPUT".into()));assert!(!e.is_empty());}

  #[test]fn typescript_profile_accepts_coverage_and_source_inputs(){
    let root=std::env::temp_dir().join(format!("codegauge-typescript-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&root).unwrap();
    let source_path=root.join("sample.ts");
    let source="function add(value: number) {\n    return value + 1;\n}\n";
    std::fs::write(&source_path,source).unwrap();
    let source_path_text=source_path.to_string_lossy().replace('\\',"/");
    let coverage=serde_json::json!({"path":source_path_text,"statementMap":{"0":{"start":{"line":2,"column":4},"end":{"line":2,"column":21}}},"s":{"0":1}});
    let coverage_path=root.join("coverage.json");
    std::fs::write(&coverage_path,serde_json::to_vec(&coverage).unwrap()).unwrap();
    let coverage_path_text=coverage_path.to_string_lossy().into_owned();
    let source_path_text=source_path.to_string_lossy().into_owned();
    let(s,o,e)=run(&["analyze","--profile","typescript-oxc-istanbul-v2","--input",&format!("coverage={coverage_path_text}"),"--input",&format!("source={source_path_text}"),"--format","json"]);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(s,0,"stderr: {e}");
    let value:Value=serde_json::from_str(&o).unwrap();
    assert_eq!(value["profile"],"typescript-oxc-istanbul-v2");
    assert_eq!(value["schema"],"codegauge-result/v2");
    assert_eq!(value["analysis"]["status"],"COMPLETE");
    assert_eq!(value["symbols"].as_array().unwrap().len(),1);
    assert_eq!(value["provenance"]["provider"],"typescript-oxc-istanbul");
    assert_eq!(value["provenance"]["inputs"].as_array().unwrap().len(),2);
    assert!(value["symbols"][0]["symbol"]["id"].as_str().unwrap().starts_with("typescript:"));
  }

  #[test]fn typescript_missing_evidence_is_partial_with_machine_readable_reasons(){
    let workspace=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output=Command::new(std::env::var("CARGO_BIN_EXE_codegauge").unwrap())
      .args(["analyze","--profile","typescript-oxc-istanbul-v2","--input","coverage=fixtures/typescript/vitest/coverage-final.json","--input","source=fixtures/typescript/vitest/src/covered.ts","--input","source=fixtures/typescript/vitest/src/omitted.ts","--format","json"])
      .current_dir(workspace)
      .output()
      .unwrap();
    let status=output.status.code().unwrap();
    let stdout=String::from_utf8(output.stdout).unwrap();
    let stderr=String::from_utf8(output.stderr).unwrap();
    assert_eq!(status,6,"stderr: {stderr}");
    let value:Value=serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["schema"],"codegauge-result/v2");
    assert_eq!(value["profile"],"typescript-oxc-istanbul-v2");
    assert_eq!(value["analysis"]["status"],"PARTIAL");
    assert_eq!(value["analysis"]["symbols"],1);
    assert_eq!(value["analysis"]["evidence"]["expected"],3);
    assert_eq!(value["analysis"]["evidence"]["measured"],1);
    assert_eq!(value["analysis"]["evidence"]["omitted"],2);
    assert_eq!(value["analysis"]["evidence"]["excluded"],0);
    let omissions=value["analysis"]["evidence"]["omissions"].as_array().unwrap();
    assert_eq!(omissions.len(),2);
    assert_eq!(omissions[0]["symbol_id"],"typescript:fixtures/typescript/vitest/src/covered.ts#empty@55-80");
    assert_eq!(omissions[0]["reason"],"no-owned-statements");
    assert_eq!(omissions[1]["symbol_id"],"typescript:fixtures/typescript/vitest/src/omitted.ts#omitted@7-49");
    assert_eq!(omissions[1]["reason"],"coverage-file-missing");
    assert!(omissions[0]["symbol_id"].as_str().unwrap()<omissions[1]["symbol_id"].as_str().unwrap());
    assert_eq!(value["analysis"]["evidence"]["expected"].as_u64().unwrap(),value["analysis"]["evidence"]["measured"].as_u64().unwrap()+value["analysis"]["evidence"]["omitted"].as_u64().unwrap()+value["analysis"]["evidence"]["excluded"].as_u64().unwrap());
    assert_eq!(value["symbols"].as_array().unwrap()[0]["symbol"]["id"],"typescript:fixtures/typescript/vitest/src/covered.ts#covered@7-47");
  }

  #[test]fn typescript_malformed_source_remains_invalid_input(){
    let root=std::env::temp_dir().join(format!("codegauge-typescript-invalid-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("invalid.ts"),"function {\n").unwrap();
    let coverage=serde_json::json!({"path":"invalid.ts","statementMap":{},"s":{}});
    std::fs::write(root.join("coverage.json"),serde_json::to_vec(&coverage).unwrap()).unwrap();
    let output=Command::new(std::env::var("CARGO_BIN_EXE_codegauge").unwrap())
      .args(["analyze","--profile","typescript-oxc-istanbul-v2","--input","coverage=coverage.json","--input","source=invalid.ts","--format","json"])
      .current_dir(&root)
      .output()
      .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(output.status.code().unwrap(),5);
    let value:Value=serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema"],"codegauge-error/v1");
    assert_eq!(value["code"],"INVALID_INPUT");
  }

  #[test]fn typescript_zero_measured_callables_remain_partial_without_crap_summary(){
    let root=std::env::temp_dir().join(format!("codegauge-typescript-empty-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("empty.ts"),"export function empty(): void {}\n").unwrap();
    let coverage=serde_json::json!({"path":"empty.ts","statementMap":{},"s":{}});
    std::fs::write(root.join("coverage.json"),serde_json::to_vec(&coverage).unwrap()).unwrap();
    let output=Command::new(std::env::var("CARGO_BIN_EXE_codegauge").unwrap())
      .args(["analyze","--profile","typescript-oxc-istanbul-v2","--input","coverage=coverage.json","--input","source=empty.ts","--format","json"])
      .current_dir(&root)
      .output()
      .unwrap();
    let status=output.status.code().unwrap();
    let stdout=String::from_utf8(output.stdout).unwrap();
    let stderr=String::from_utf8(output.stderr).unwrap();
    assert_eq!(status,6,"stderr: {stderr}");
    let value:Value=serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["analysis"]["status"],"PARTIAL");
    assert_eq!(value["analysis"]["symbols"],0);
    assert_eq!(value["analysis"]["evidence"]["expected"],1);
    assert_eq!(value["analysis"]["evidence"]["measured"],0);
    assert_eq!(value["analysis"]["evidence"]["omitted"],1);
    assert_eq!(value["analysis"]["evidence"]["excluded"],0);
    assert_eq!(value["analysis"]["evidence"]["omissions"][0]["reason"],"no-owned-statements");
    assert!(value["summary"].get("crap").is_none());
    std::fs::write(root.join("empty.ts"),"type Empty = void;\n").unwrap();
    let empty_output=Command::new(std::env::var("CARGO_BIN_EXE_codegauge").unwrap())
      .args(["analyze","--profile","typescript-oxc-istanbul-v2","--input","coverage=coverage.json","--input","source=empty.ts","--format","json"])
      .current_dir(&root)
      .output()
      .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(empty_output.status.code().unwrap(),6);
    assert_eq!(code(&String::from_utf8(empty_output.stdout).unwrap()),"INCOMPATIBLE_MEASUREMENTS");
  }

  #[test]fn typescript_v1_is_unsupported(){
    let(status,stdout,_)=run(&["analyze","--profile","typescript-oxc-istanbul-v1","--input","coverage=missing.json","--format","json"]);
    assert_eq!(status,4);
    assert_eq!(code(&stdout),"UNSUPPORTED_PROFILE");
  }
}
