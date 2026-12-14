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

/// A fake login shell that sets `PATH` and runs Valet's `-c` script.
fn fake_shell(dir: &std::path::Path, path: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let shell = dir.join("fake-shell");
    fs::write(
        &shell,
        format!("#!/bin/sh\nexport PATH='{path}'\nexec /bin/sh -c \"$4\"\n"),
    )
    .unwrap();
    fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)).unwrap();
    shell
}

fn doctor(config_dir: &std::path::Path, shell: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(["doctor", "--json", "--config", config_dir.to_str().unwrap()])
        .env_clear()
        .env("HOME", "/Users/ada")
        .env("SHELL", shell)
        .output()
        .unwrap()
}

#[test]
fn doctor_reports_missing_programs_and_origins() {
    let dir = config(
        r#"
[env]
PATH = ["~/shims", "$PATH"]

[[command]]
id = "repos"
name = "Repos"
source = { exec = ["plarea-repos"] }
actions = [{ exec = ["{{data.tool}}"] }, { exec = ["sh", "-c", "true"] }]
"#,
    );
    let shell = fake_shell(dir.path(), "/usr/bin:/bin");
    let output = doctor(dir.path(), &shell);
    assert_eq!(output.status.code(), Some(1), "{}", stdout(&output));
    let json: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(json["shell"]["ok"], Value::Bool(true), "{json}");
    assert_eq!(
        json["missing"],
        serde_json::json!([{"program": "plarea-repos", "used_by": "command repos"}])
    );
    let path = json["path"].as_array().unwrap();
    assert_eq!(
        path[0],
        serde_json::json!({"dir": "/Users/ada/shims", "origin": "config"})
    );
    assert_eq!(
        path[1],
        serde_json::json!({"dir": "/usr/bin", "origin": "shell"})
    );
    assert!(path.contains(&serde_json::json!({"dir": "/opt/homebrew/bin", "origin": "default"})));
}

#[test]
fn doctor_ok_and_shell_failure() {
    let dir = config(VALID);
    let output = doctor(dir.path(), std::path::Path::new("/nonexistent/shell"));
    assert!(output.status.success(), "{}", stdout(&output));
    let json: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(json["ok"], Value::Bool(true));
    assert_eq!(json["shell"]["ok"], Value::Bool(false));
    assert!(
        json["shell"]["error"]
            .as_str()
            .unwrap()
            .contains("could not start")
    );
}

#[test]
fn doctor_text_output() {
    let dir = config(VALID);
    let shell = fake_shell(dir.path(), "/usr/bin:/bin");
    let output = Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(["doctor", "--config", dir.path().to_str().unwrap()])
        .env_clear()
        .env("HOME", "/Users/ada")
        .env("SHELL", &shell)
        .output()
        .unwrap();
    let text = stdout(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("(login, interactive): ok"), "{text}");
    assert!(text.contains("  /usr/bin  (shell)"), "{text}");
    assert!(text.ends_with("everything looks fine\n"), "{text}");
}
