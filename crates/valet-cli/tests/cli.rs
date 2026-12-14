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

const RUNNABLE: &str = r#"
[[command]]
id = "repos"
name = "Repos"
source = { exec = ["sh", "-c", "echo '{\"id\":\"r1\",\"title\":\"valet\",\"subtitle\":\"launcher\",\"data\":{\"url\":\"https://x/valet\"}}'; echo '{\"id\":\"r2\",\"title\":\"intervals\",\"data\":{\"url\":\"https://x/intervals\"}}'"], cache = "1h" }
actions = [
    { key = "enter", name = "Open", run = "builtin:open", with = "{{data.url}}" },
    { key = "cmd+v", name = "Paste", run = "builtin:paste" },
    { key = "cmd+e", name = "Echo", exec = ["sh", "-c", "cat > /dev/null; echo '{\"id\":\"e\",\"title\":\"echoed {{title}}\"}'"] },
]

[[command]]
id = "broken"
name = "Broken"
source = { exec = ["sh", "-c", "echo 'gh auth login' >&2; exit 1"] }
actions = [{ run = "builtin:open" }]
"#;

/// Runs `valet` with an isolated home, data and cache directory.
fn valet_isolated(home: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("PATH", "/usr/bin:/bin")
        .env("SHELL", "/nonexistent/shell")
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn run_prints_ranked_results() {
    let dir = config(RUNNABLE);
    let path = dir.path().to_str().unwrap();
    let output = valet_isolated(dir.path(), &["run", "repos", "--config", path]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "valet — launcher\nintervals\n");
    let output = valet_isolated(dir.path(), &["run", "repos", "-q", "int", "--config", path]);
    assert_eq!(stdout(&output), "intervals\n");
}

#[test]
fn run_json_view() {
    let dir = config(RUNNABLE);
    let path = dir.path().to_str().unwrap();
    let output = valet_isolated(
        dir.path(),
        &["run", "repos", "--query", "val", "--json", "--config", path],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let view: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(view["crumbs"], serde_json::json!(["Repos"]));
    assert_eq!(view["sections"][0]["rows"][0]["title"], "valet");
    assert_eq!(
        view["sections"][0]["rows"][0]["positions"],
        serde_json::json!([0, 1, 2])
    );
    assert_eq!(view["primary"], "Open");
    // The second run is served from the cache written by the first.
    let output = valet_isolated(dir.path(), &["run", "repos", "--json", "--config", path]);
    let view: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(view["state"]["kind"], "ready");
    assert!(view["state"]["cached_at"].is_u64(), "{view}");
}

#[test]
fn run_failure_exits_1() {
    let dir = config(RUNNABLE);
    let output = valet_isolated(
        dir.path(),
        &["run", "broken", "--config", dir.path().to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(
        err.contains("Couldn’t load Broken: sh exited with status 1."),
        "{err}"
    );
    assert!(err.contains("gh auth login"), "{err}");
}

#[test]
fn run_dry_run_action() {
    let dir = config(RUNNABLE);
    let path = dir.path().to_str().unwrap();
    let output = valet_isolated(
        dir.path(),
        &[
            "run",
            "repos",
            "--select",
            "r1",
            "--action",
            "enter",
            "--dry-run",
            "--json",
            "--config",
            path,
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let plan: Value = serde_json::from_str(stdout(&output).trim()).unwrap();
    assert_eq!(
        plan,
        serde_json::json!({"action": "Open", "builtin": "open", "with": "https://x/valet"})
    );
}

#[test]
fn run_exec_action() {
    let dir = config(RUNNABLE);
    let path = dir.path().to_str().unwrap();
    let output = valet_isolated(
        dir.path(),
        &[
            "run", "repos", "--select", "r2", "--action", "Echo", "--config", path,
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "echoed intervals\n");
    // Paste fails outside the launcher, before touching the clipboard.
    // (Never run open here: it opens a real browser.)
    let output = valet_isolated(
        dir.path(),
        &[
            "run", "repos", "--select", "r2", "--action", "cmd+v", "--config", path,
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("builtin:paste works only in the launcher"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn run_unknown_command() {
    let dir = config(RUNNABLE);
    let output = valet_isolated(
        dir.path(),
        &["run", "nope", "--config", dir.path().to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("unknown command `nope`"));
}

#[test]
fn list_builtins_and_commands() {
    let dir = config(RUNNABLE);
    let path = dir.path().to_str().unwrap();
    let output = valet_isolated(dir.path(), &["list", "sources", "--config", path]);
    assert!(output.status.success());
    let text = stdout(&output);
    for name in ["builtin:apps", "builtin:clipboard"] {
        assert!(text.contains(name), "{text}");
    }
    let output = valet_isolated(
        dir.path(),
        &["list", "commands", "--json", "--config", path],
    );
    let commands: Value = serde_json::from_str(&stdout(&output)).unwrap();
    assert_eq!(commands[0]["id"], "repos");
    let output = valet_isolated(dir.path(), &["list", "actions", "--config", path]);
    assert!(
        stdout(&output).contains("repos: Echo [cmd+e] — exec sh -c"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn clipboard_history_and_clear() {
    let config = TempDir::new().unwrap();
    let data = TempDir::new().unwrap();
    fs::write(
        config.path().join("valet.toml"),
        "[[command]]\nid = \"clip\"\nname = \"Clipboard\"\nsource = \"builtin:clipboard\"\n",
    )
    .unwrap();
    let history = valet_builtins::clipboard::History::open(
        &data
            .path()
            .join("valet")
            .join(valet_builtins::clipboard::FILE_NAME),
    )
    .unwrap();
    history.record("hello\nworld", 0, 10).unwrap();
    drop(history);
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_valet"))
            .args(args)
            .env("XDG_DATA_HOME", data.path())
            .output()
            .unwrap()
    };
    let dir = config.path().to_str().unwrap();
    let listed = run(&["run", "clip", "--config", dir]);
    assert!(
        listed.status.success(),
        "{}",
        String::from_utf8_lossy(&listed.stderr)
    );
    assert!(
        stdout(&listed).starts_with("hello — "),
        "{}",
        stdout(&listed)
    );

    // Copied at time 0, long ago: a recent clear keeps it.
    let recent = run(&["clipboard", "clear", "--last", "5m"]);
    assert!(recent.status.success());
    assert!(
        stdout(&recent).starts_with("Cleared 0 entries from the last 5 minutes"),
        "{}",
        stdout(&recent)
    );
    assert!(stdout(&run(&["run", "clip", "--config", dir])).starts_with("hello — "));
    assert_eq!(
        run(&["clipboard", "clear", "--last", "soon"]).status.code(),
        Some(2)
    );

    let cleared = run(&["clipboard", "clear"]);
    assert!(cleared.status.success());
    assert!(
        stdout(&cleared).starts_with("Cleared 1 entry from all clipboard history"),
        "{}",
        stdout(&cleared)
    );
    assert_eq!(stdout(&run(&["run", "clip", "--config", dir])), "");
}

#[test]
fn init_writes_a_valid_starter_config() {
    let dir = TempDir::new().unwrap();
    let config = dir.path().join("valet");
    let path = config.to_str().unwrap();
    let output = valet(&["init", "--config", path]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("wrote"));
    for file in ["valet.toml", "AGENTS.md", "schema.json"] {
        assert!(config.join(file).is_file(), "{file}");
    }
    assert!(valet(&["validate", "--config", path]).status.success());

    fs::write(config.join("valet.toml"), "# mine\n").unwrap();
    let output = valet(&["init", "--force", "--config", path]);
    assert!(output.status.success());
    assert!(stdout(&output).contains("kept"));
    assert_eq!(
        fs::read_to_string(config.join("valet.toml")).unwrap(),
        "# mine\n"
    );
}

#[test]
fn docs_topics() {
    let output = valet(&["docs"]);
    assert!(stdout(&output).contains("builtins"));
    let output = valet(&["docs", "builtins"]);
    assert!(stdout(&output).contains("`builtin:clipboard`"));
    let output = valet(&["docs", "nope"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("topics: configuration"));
}

#[test]
fn llms_txt_is_current() {
    let committed = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/llms.txt"))
        .unwrap_or_default();
    assert!(
        committed == stdout(&valet(&["docs", "all"])),
        "docs/llms.txt is out of date: run `just docs-gen`"
    );
}

#[test]
fn list_quicklinks() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("valet.toml"),
        "[[quicklink]]\nkeyword = \"npm\"\nname = \"npm\"\nurl = \"https://www.npmjs.com/search?q={{query}}\"\nhotkey = \"ctrl+alt+n\"\n",
    )
    .unwrap();
    let path = dir.path().to_str().unwrap();
    let output = valet(&["list", "quicklinks", "--config", path]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "npm <term>  npm  — https://www.npmjs.com/search?q={{query}}  hotkey: ctrl+alt+n\n"
    );
}

fn valet_with_data(args: &[&str], data: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(args)
        .env("XDG_DATA_HOME", data)
        // The status is also looked for in ~/.local/share/valet; keep the
        // real one out.
        .env("HOME", data)
        .output()
        .unwrap()
}

fn write_status(data: &std::path::Path, app: &std::path::Path, updated_at: u64) {
    write_status_with_config(data, app, updated_at, None);
}

fn write_status_with_config(
    data: &std::path::Path,
    app: &std::path::Path,
    updated_at: u64,
    config_dir: Option<&std::path::Path>,
) {
    let dir = data.join("valet");
    fs::create_dir_all(&dir).unwrap();
    let status = serde_json::json!({
        "version": "0.1.0",
        "app_path": app,
        "pid": 1,
        "accessibility": true,
        "launch_at_login": true,
        "updated_at": updated_at,
        "config_dir": config_dir,
    });
    fs::write(dir.join("status.json"), status.to_string()).unwrap();
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[test]
fn setup_reports_app_not_running() {
    let dir = config(VALID);
    let data = TempDir::new().unwrap();
    // A stale status: the app stopped a minute ago.
    write_status(data.path(), data.path(), now() - 60);
    let path = dir.path().to_str().unwrap();
    let output = valet_with_data(&["setup", "--config", path], data.path());
    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(text.contains("✗ Valet is not running"), "{text}");
    assert!(text.contains("open -b com.plarea.valet"), "{text}");
    assert!(
        text.contains("? Accessibility: unknown until Valet is running"),
        "{text}"
    );
}

#[test]
fn setup_all_good() {
    let dir = config(VALID);
    let data = TempDir::new().unwrap();
    let app = data.path().join("Valet.app");
    fs::create_dir_all(&app).unwrap();
    write_status(data.path(), &app, now());
    let path = dir.path().to_str().unwrap();
    let output = valet_with_data(&["setup", "--config", path], data.path());
    let text = stdout(&output);
    assert!(output.status.success(), "{text}");
    for step in [
        "✓ Valet.app is installed at",
        "✓ Valet is running",
        "✓ Config at",
        "✓ Accessibility is on",
        "✓ Valet starts when you log in",
        "Press ⌥Space",
        "Valet is ready.",
    ] {
        assert!(text.contains(step), "missing {step:?} in\n{text}");
    }
}

#[test]
fn setup_warns_when_the_app_reads_another_config() {
    let dir = config(VALID);
    let other = config(VALID);
    let data = TempDir::new().unwrap();
    let app = data.path().join("Valet.app");
    fs::create_dir_all(&app).unwrap();
    write_status_with_config(data.path(), &app, now(), Some(other.path()));
    let path = dir.path().to_str().unwrap();
    let output = valet_with_data(&["setup", "--config", path], data.path());
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("✗ Valet reads its config from"), "{text}");
}

#[test]
fn setup_finds_the_status_in_the_default_data_dir() {
    // The app started from Finder writes to ~/.local/share/valet even when
    // the shell sets XDG_DATA_HOME.
    let dir = config(VALID);
    let home = TempDir::new().unwrap();
    let xdg = TempDir::new().unwrap();
    let app = home.path().join("Valet.app");
    fs::create_dir_all(&app).unwrap();
    write_status(&home.path().join(".local/share"), &app, now());
    let output = Command::new(env!("CARGO_BIN_EXE_valet"))
        .args(["setup", "--config", dir.path().to_str().unwrap()])
        .env("HOME", home.path())
        .env("XDG_DATA_HOME", xdg.path())
        .output()
        .unwrap();
    let text = stdout(&output);
    assert!(text.contains("✓ Valet is running"), "{text}");
}

#[test]
fn doctor_reports_app_status() {
    let dir = config(VALID);
    let data = TempDir::new().unwrap();
    let path = dir.path().to_str().unwrap();
    let output = valet_with_data(&["doctor", "--json", "--config", path], data.path());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["app"]["running"], false);

    write_status(data.path(), data.path(), now());
    let output = valet_with_data(&["doctor", "--json", "--config", path], data.path());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["app"]["running"], true);
    assert_eq!(report["app"]["accessibility"], true);
}

#[test]
fn source_prints_builtin_items_as_protocol_lines() {
    // A temporary HOME, so the history is never the user's.
    let home = TempDir::new().unwrap();
    let data = home.path().join(".local/share/valet");
    fs::create_dir_all(&data).unwrap();
    let history =
        valet_builtins::clipboard::History::open(&data.join(valet_builtins::clipboard::FILE_NAME))
            .unwrap();
    history.record("first", 1_000, 100).unwrap();
    history.record("second", 2_000, 100).unwrap();
    drop(history);

    let output = valet_isolated(home.path(), &["source", "builtin:clipboard"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    for line in &lines {
        let value: Value = serde_json::from_str(line).unwrap();
        let (item, unknown) = valet_core::item::item_from_value(value).expect("a valid item");
        assert_eq!(unknown, []);
        let data = item.data.unwrap();
        assert!(data["text"].is_string() && data["pinned"].is_boolean());
    }
    // The prefix is optional.
    let output = valet_isolated(home.path(), &["source", "clipboard"]);
    assert_eq!(stdout(&output).lines().count(), 2);
}

#[test]
fn source_rejects_unknown_builtins_and_bad_args() {
    let home = TempDir::new().unwrap();
    let output = valet_isolated(home.path(), &["source", "builtin:clipbaord"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("did you mean `builtin:clipboard`?"));
    let output = valet_isolated(home.path(), &["source", "apps", "--args", "[1]"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--args must be a JSON object"));
}
