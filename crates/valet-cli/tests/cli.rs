//! Scenario tests for the `cli` spec, running the built `valet` binary.

use std::fs;
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

const VALID: &str = r#"
[[command]]
id = "clipboard"
name = "Clipboard history"
source = "builtin:clipboard"
actions = [{ run = "builtin:clipboard.set" }]

[[command]]
id = "apps"
name = "Applications"
source = "builtin:apps"
actions = [{ run = "builtin:app.open" }]
"#;

fn config(text: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("valet.toml"), text).unwrap();
    dir
}

fn valet(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn valid_config() {
    let dir = config(VALID);
    let path = dir.path().to_str().unwrap();
    let output = valet(&["validate", "--config", path]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("valet.toml: ok, 2 commands"), "{text}");
}

#[test]
fn invalid_config() {
    let dir = config(&VALID.replace("builtin:apps\"", "builtin:aps\""));
    let output = valet(&["validate", "--config", dir.path().to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let file = dir.path().join("valet.toml");
    assert!(
        text.starts_with(&format!("{}:11:", file.display())),
        "{text}"
    );
    assert!(
        text.contains("  hint: did you mean `builtin:apps`?"),
        "{text}"
    );
}

#[test]
fn json_output_for_an_agent() {
    let dir = config(&VALID.replace("builtin:apps\"", "builtin:aps\""));
    let output = valet(&[
        "validate",
        "--json",
        "--config",
        dir.path().to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let json: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(json["ok"], Value::Bool(false));
    let problems = json["problems"].as_array().unwrap();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0]["line"], 11);
    for key in ["file", "column", "message", "hint"] {
        assert!(problems[0].get(key).is_some(), "missing {key}");
    }
}

#[test]
fn json_output_when_valid() {
    let dir = config(VALID);
    let output = valet(&[
        "validate",
        "--json",
        "--config",
        dir.path().to_str().unwrap(),
    ]);
    assert!(output.status.success());
    let json: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(json["ok"], Value::Bool(true));
    assert_eq!(json["problems"], Value::Array(Vec::new()));
}

#[test]
fn print_schema() {
    let output = valet(&["schema"]);
    assert!(output.status.success());
    let schema: Value = serde_json::from_str(&stdout(&output)).unwrap();
    for key in ["settings", "env", "command", "source"] {
        assert!(schema["properties"].get(key).is_some(), "missing {key}");
    }
}
