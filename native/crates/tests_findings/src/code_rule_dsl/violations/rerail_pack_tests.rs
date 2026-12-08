//! The rerail pack's rules against stored addresses (decision 0749), run on their cases through the engine itself:
//! each caught case must report the rule and each passed case must not. `test/cli/rerail-pack.test.ts` runs every
//! rule of the pack the same way through the CLI; this runs these two where the engine is built, without the addon.

use serde_json::{Value, json};

const CAPABILITIES: &str = include_str!("../../../../../src/code_rule_dsl/capabilities.json");

fn repository(path: &str) -> String {
    format!("{}/../../../{path}", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> Value {
    let text = std::fs::read_to_string(repository(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The violations `rule` reports on one file.
fn reported_json(rule: &Value, path: &str, content: &str) -> Vec<Value> {
    let mut capabilities: Value = serde_json::from_str(CAPABILITIES).expect("capabilities");
    capabilities["factRelations"] = json!({ "symbols": {} });
    let compiled = crate::code_rule_dsl::rule_api::compile(&rule.to_string(), "json", &capabilities.to_string())
        .unwrap_or_else(|e| panic!("{}: {e:?}", rule["id"]));
    let language = if path.ends_with(".rs") { "rust" } else { "text" };
    let snapshot = json!({
        "facts": [],
        "files": [{ "language": language, "path": path, "source": content }],
        "format": "rerail.repository-snapshot/v1",
        "revision": 0,
    });
    let output = compiled.evaluate(snapshot.to_string(), "report".to_owned()).expect("evaluation succeeds");
    let result: Value = serde_json::from_str(&output).expect("JSON");
    assert_eq!(result["failures"], json!([]), "{path}: {result}");
    result["violations"].as_array().expect("violations").clone()
}

/// The findings a `.rerail` policy at `rule_path` reports on one file.
fn reported_rerail(rule_path: &str, path: &str, content: &str) -> Vec<Value> {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path().join("corpus");
    let out = temp.path().join("out");
    let target = root.join(path);
    std::fs::create_dir_all(target.parent().expect("case parent")).expect("create case parent");
    std::fs::create_dir_all(&out).expect("create out");
    std::fs::write(&target, content).expect("write case");
    let request = json!({
        "root": root,
        "policies": [rule_path],
        "out": out,
    });
    let output = crate::code_rule_dsl::rr_host::run::run(&request.to_string()).expect("rerail run succeeds");
    let result: Value = serde_json::from_str(&output).expect("JSON");
    assert_eq!(result["failures"], json!([]), "{path}: {result}");
    result["findings"].as_array().expect("findings").clone()
}

fn runs_on_its_cases(id: &str) {
    let json_rel = format!("packs/rerail/rules/{id}.json");
    let rerail_rel = format!("packs/rerail/rules/{id}.rerail");
    let rule = if std::path::Path::new(&repository(&json_rel)).exists() {
        Ok(read(&json_rel))
    } else {
        Err(repository(&rerail_rel))
    };
    let cases = read(&format!("fixtures/rerail/{id}.cases.json"));
    let mut wrong = Vec::new();
    for (expected, list) in [("caught", &cases["caught"]), ("passed", &cases["passed"])] {
        let list = list.as_array().unwrap_or_else(|| panic!("{id}: no {expected} cases"));
        assert!(!list.is_empty(), "{id}: no {expected} cases");
        for case in list {
            let (path, content) = (case["path"].as_str().expect("a path"), case["content"].as_str().expect("content"));
            let found = match &rule {
                Ok(json_rule) => reported_json(json_rule, path, content),
                Err(rerail_path) => reported_rerail(rerail_path, path, content),
            };
            if found.is_empty() == (expected == "caught") {
                wrong.push(format!("{expected} {path}: {} found\n{content}{found:#?}", found.len()));
            }
        }
    }
    assert!(wrong.is_empty(), "{id}:\n{}", wrong.join("\n"));
}

#[test]
fn no_address_as_integer_on_its_cases() {
    runs_on_its_cases("rerail-no-address-as-integer");
}

#[test]
fn no_address_in_kernels_on_its_cases() {
    runs_on_its_cases("rerail-no-address-in-kernels");
}
