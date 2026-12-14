//! Scenario tests for the `plugin-protocol` spec. They run small `/bin/sh`
//! scripts written into a temporary directory.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

use super::*;
use crate::jsonl::{ErrorKind, WarningKind};

const ITEM_A: &str = r#"{"id":"a","title":"A"}"#;
const ITEM_B: &str = r#"{"id":"b","title":"B"}"#;

/// A temporary directory used as `HOME` and as the first `PATH` entry.
struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        Self {
            dir: TempDir::new().unwrap(),
        }
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Writes an executable `/bin/sh` script named `name`.
    fn script(&self, name: &str, body: &str) -> PathBuf {
        let path = self.path().join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn env(&self) -> Env {
        Env::from([
            ("HOME".to_owned(), self.path().display().to_string()),
            (
                "PATH".to_owned(),
                format!("{}:/usr/bin:/bin", self.path().display()),
            ),
        ])
    }

    fn source(&self, argv: &[&str]) -> Invocation {
        Invocation::source(
            argv.iter().map(|arg| (*arg).to_owned()).collect(),
            self.env(),
            Context {
                command: "test".into(),
                ..Context::default()
            },
        )
    }

    /// A source that runs `body` with `sh -c`. Timing-sensitive tests use
    /// this instead of [`Sandbox::script`]: macOS scans newly written
    /// executables on first run, which can take seconds under load.
    fn sh(&self, body: &str) -> Invocation {
        self.source(&["sh", "-c", body])
    }

    fn action(&self, argv: &[&str]) -> Invocation {
        Invocation {
            timeout: ACTION_TIMEOUT,
            ..self.source(argv)
        }
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path().join(name)).unwrap()
    }

    /// Waits for a script to write a pid to `name`.
    async fn pid(&self, name: &str) -> i32 {
        for _ in 0..100 {
            if let Ok(text) = fs::read_to_string(self.path().join(name))
                && let Ok(pid) = text.trim().parse()
            {
                return pid;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let files: Vec<_> = fs::read_dir(self.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        panic!("no pid written to {name}; files: {files:?}");
    }
}

/// Waits until process `pid` no longer exists.
async fn assert_gone(pid: i32) {
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    for _ in 0..150 {
        if kill(Pid::from_raw(pid), None).is_err() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("process {pid} is still running");
}

fn item(id: &str) -> Item {
    crate::item::item_from_value(json!({"id": id, "title": id.to_uppercase()}))
        .unwrap()
        .0
}

async fn collect(invocation: &Invocation) -> (Result<SourceReport, RunError>, Vec<Line>) {
    let mut lines = Vec::new();
    let result = run_source(invocation, |line| lines.push(line)).await;
    (result, lines)
}

#[test]
fn found_on_path() {
    let first = Sandbox::new();
    let second = Sandbox::new();
    let script = second.script("plarea-repos", "true");
    let env = Env::from([(
        "PATH".to_owned(),
        format!("{}:{}", first.path().display(), second.path().display()),
    )]);
    assert_eq!(resolve_program("plarea-repos", &env).unwrap(), script);
}

#[test]
fn not_found() {
    let env = Env::from([(
        "PATH".to_owned(),
        "/nonexistent-a:/nonexistent-b".to_owned(),
    )]);
    let err = resolve_program("gh", &env).unwrap_err();
    let RunError::NotFound { program, searched } = &err else {
        panic!("expected NotFound, got {err:?}");
    };
    assert_eq!(program, "gh");
    assert_eq!(
        searched,
        &[
            PathBuf::from("/nonexistent-a"),
            PathBuf::from("/nonexistent-b")
        ]
    );
    assert!(
        err.to_string().contains("/nonexistent-a, /nonexistent-b"),
        "{err}"
    );
}

#[test]
fn tilde_path_uses_run_home() {
    let sandbox = Sandbox::new();
    let script = sandbox.script("tool", "true");
    assert_eq!(resolve_program("~/tool", &sandbox.env()).unwrap(), script);
    assert!(matches!(
        resolve_program("~/missing", &sandbox.env()),
        Err(RunError::NotFound { searched, .. }) if searched.is_empty()
    ));
}

#[test]
fn non_executable_files_are_skipped() {
    let sandbox = Sandbox::new();
    fs::write(sandbox.path().join("data"), "").unwrap();
    let env = Env::from([("PATH".to_owned(), sandbox.path().display().to_string())]);
    assert!(resolve_program("data", &env).is_err());
}

#[tokio::test]
async fn empty_command() {
    let sandbox = Sandbox::new();
    let (result, _) = collect(&sandbox.source(&[])).await;
    assert!(matches!(result, Err(RunError::EmptyCommand)));
}

#[tokio::test]
async fn arguments_are_not_interpreted() {
    let sandbox = Sandbox::new();
    sandbox.script("record", r#"printf '%s' "$1" > "$HOME/arg""#);
    let (result, _) = collect(&sandbox.source(&["record", "$HOME; rm -rf /"])).await;
    result.unwrap();
    assert_eq!(sandbox.read("arg"), "$HOME; rm -rf /");
}

#[tokio::test]
async fn context_variables() {
    let sandbox = Sandbox::new();
    sandbox.script("dump", r#"env > "$HOME/env""#);
    let cache = sandbox.path().join("cache/repos");
    let mut invocation = sandbox.source(&["dump"]);
    invocation.context = Context {
        command: "repos".into(),
        query: Some("val".into()),
        args: json!({"org": "plarea"}).as_object().unwrap().clone(),
        cache_dir: Some(cache.clone()),
    };
    collect(&invocation).await.0.unwrap();
    let env = sandbox.read("env");
    for expected in [
        "VALET_PROTOCOL=1".to_owned(),
        "VALET_COMMAND=repos".to_owned(),
        "VALET_QUERY=val".to_owned(),
        r#"VALET_ARGS={"org":"plarea"}"#.to_owned(),
        format!("VALET_CACHE_DIR={}", cache.display()),
    ] {
        assert!(
            env.lines().any(|line| line == expected),
            "missing {expected} in:\n{env}"
        );
    }
    assert!(cache.is_dir());
}

#[tokio::test]
async fn no_inherited_environment() {
    // Cargo sets this for the test process; it must not reach the plugin.
    assert!(std::env::var("CARGO_PKG_NAME").is_ok());
    let sandbox = Sandbox::new();
    sandbox.script("dump", r#"env > "$HOME/env""#);
    collect(&sandbox.source(&["dump"])).await.0.unwrap();
    let env = sandbox.read("env");
    assert!(!env.contains("CARGO_PKG_NAME"), "{env}");
    assert!(!env.lines().any(|line| line.starts_with("VALET_QUERY=")));
}

#[tokio::test]
async fn first_item_before_exit() {
    let sandbox = Sandbox::new();
    let invocation = sandbox.sh(&format!("echo '{ITEM_A}'; sleep 1; echo '{ITEM_B}'"));
    let mut arrivals = Vec::new();
    let report = run_source(&invocation, |_| arrivals.push(Instant::now()))
        .await
        .unwrap();
    assert_eq!(report.items, 2);
    // Had the output only been read at exit, both would arrive together.
    // (Absolute times are not checked: process start can be slow under load.)
    let gap = arrivals[1] - arrivals[0];
    assert!(
        gap >= Duration::from_millis(800),
        "items arrived {gap:?} apart"
    );
}

#[tokio::test]
async fn non_zero_exit() {
    let sandbox = Sandbox::new();
    sandbox.script(
        "fail",
        &format!("echo '{ITEM_A}'; echo 'gh: not logged in' >&2; exit 1"),
    );
    let (result, lines) = collect(&sandbox.source(&["fail"])).await;
    assert_eq!(lines.len(), 1);
    let err = result.unwrap_err();
    assert!(
        matches!(
            err,
            RunError::Failed {
                exit: Exit::Code(1),
                ..
            }
        ),
        "{err:?}"
    );
    assert!(err.stderr().unwrap().contains("gh: not logged in"));
    assert_eq!(err.to_string(), "`fail` exited with status 1");
}

#[tokio::test]
async fn noisy_stderr() {
    let sandbox = Sandbox::new();
    sandbox.script(
        "noisy",
        "head -c 1048576 /dev/zero | tr '\\0' x >&2; printf END >&2",
    );
    let report = collect(&sandbox.source(&["noisy"])).await.0.unwrap();
    assert_eq!(report.stderr.len(), STDERR_LIMIT);
    assert!(report.stderr.ends_with("xxxEND"));
}

#[tokio::test]
async fn hanging_source() {
    let sandbox = Sandbox::new();
    let mut invocation = sandbox.sh(r#"sleep 60 & echo $! > "$HOME/pid"; wait"#);
    invocation.timeout = Duration::from_secs(1);
    let start = Instant::now();
    let err = collect(&invocation).await.0.unwrap_err();
    assert!(matches!(err, RunError::Timeout { after, .. } if after == Duration::from_secs(1)));
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(
        err.to_string(),
        "`sh` did not finish within 1s and was stopped"
    );
    assert_gone(sandbox.pid("pid").await).await;
}

#[tokio::test]
async fn query_changes_while_a_source_runs() {
    let sandbox = Sandbox::new();
    let invocation = sandbox.sh(&format!(
        r#"sleep 60 & echo $! > "$HOME/pid"; echo '{ITEM_A}'; wait"#
    ));
    let mut delivered = 0;
    let run = run_source(&invocation, |_| delivered += 1);
    let started = async {
        let pid = sandbox.pid("pid").await;
        tokio::time::sleep(Duration::from_millis(200)).await;
        pid
    };
    // Cancelling = dropping the run future when `started` wins.
    let pid = tokio::select! {
        result = run => panic!("the run should still be going: {result:?}"),
        pid = started => pid,
    };
    assert_eq!(delivered, 1);
    assert_gone(pid).await;
}

#[tokio::test]
async fn two_items_selected() {
    let sandbox = Sandbox::new();
    sandbox.script("save", r#"cat > "$HOME/stdin""#);
    let report = run_action(&sandbox.action(&["save"]), &[item("a"), item("b")])
        .await
        .unwrap();
    assert_eq!(report.result, ActionResult::Close);
    let stdin: Value = serde_json::from_str(&sandbox.read("stdin")).unwrap();
    assert_eq!(
        stdin,
        json!([{"id": "a", "title": "A"}, {"id": "b", "title": "B"}])
    );
}

#[tokio::test]
async fn action_ignores_stdin() {
    let sandbox = Sandbox::new();
    let big: Vec<Item> = (0..500)
        .map(|n| {
            let mut item = item(&format!("item-{n}"));
            item.data = Some(Value::String("x".repeat(1024)));
            item
        })
        .collect();
    let report = run_action(&sandbox.action(&["true"]), &big).await.unwrap();
    assert_eq!(report.result, ActionResult::Close);
}

#[tokio::test]
async fn silent_action_closes() {
    let sandbox = Sandbox::new();
    sandbox.script("quiet", "true");
    let report = run_action(&sandbox.action(&["quiet"]), &[item("a")])
        .await
        .unwrap();
    assert_eq!(report.result, ActionResult::Close);
    assert_eq!(report.notifications, Vec::<String>::new());
}

#[tokio::test]
async fn action_pushes_a_list() {
    let sandbox = Sandbox::new();
    sandbox.script("drill", &format!("echo '{ITEM_A}'; echo '{ITEM_B}'"));
    let report = run_action(&sandbox.action(&["drill"]), &[item("x")])
        .await
        .unwrap();
    assert_eq!(
        report.result,
        ActionResult::Push(vec![item("a"), item("b")])
    );
}

#[tokio::test]
async fn action_stays_open() {
    let sandbox = Sandbox::new();
    sandbox.script("stay", r#"echo '{"$valet": "stay"}'"#);
    let report = run_action(&sandbox.action(&["stay"]), &[item("x")])
        .await
        .unwrap();
    assert_eq!(report.result, ActionResult::Stay);
}

#[tokio::test]
async fn action_reloads() {
    let sandbox = Sandbox::new();
    sandbox.script("close", r#"echo '{"$valet": "reload"}'"#);
    let report = run_action(&sandbox.action(&["close"]), &[item("x")])
        .await
        .unwrap();
    assert_eq!(report.result, ActionResult::Stay);
    assert!(report.reload);
    assert_eq!(report.warnings, []);
}

#[tokio::test]
async fn items_win_over_reload() {
    let sandbox = Sandbox::new();
    sandbox.script(
        "both",
        r#"echo '{"id": "a", "title": "A"}'; echo '{"$valet": "reload"}'"#,
    );
    let report = run_action(&sandbox.action(&["both"]), &[item("x")])
        .await
        .unwrap();
    assert!(matches!(report.result, ActionResult::Push(ref items) if items.len() == 1));
    assert!(!report.reload);
    assert_eq!(report.warnings.len(), 1);
    assert_eq!(report.warnings[0].line, 2);
    assert!(report.warnings[0].message.contains("`reload` is ignored"));
}

#[tokio::test]
async fn notification_from_an_action() {
    let sandbox = Sandbox::new();
    sandbox.script(
        "copy",
        r#"echo '{"$valet": "notify", "message": "Copied"}'; echo '{"$valet": "set-query", "query": "next"}'"#,
    );
    let report = run_action(&sandbox.action(&["copy"]), &[item("x")])
        .await
        .unwrap();
    assert_eq!(report.result, ActionResult::Close);
    assert_eq!(report.notifications, ["Copied"]);
    assert_eq!(report.set_query.as_deref(), Some("next"));
}

#[tokio::test]
async fn notify_without_a_message() {
    let sandbox = Sandbox::new();
    sandbox.script("bad", r#"echo '{"$valet": "notify"}'"#);
    let report = run_action(&sandbox.action(&["bad"]), &[item("x")])
        .await
        .unwrap();
    assert_eq!(report.notifications, Vec::<String>::new());
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].kind, ErrorKind::InvalidDirective);
    assert_eq!(report.errors[0].line, 1);
}

#[tokio::test]
async fn unknown_directive_in_a_source() {
    let sandbox = Sandbox::new();
    sandbox.script(
        "party",
        &format!(r#"echo '{{"$valet": "confetti"}}'; echo '{ITEM_A}'"#),
    );
    let (result, lines) = collect(&sandbox.source(&["party"])).await;
    assert_eq!(result.unwrap().items, 1);
    let Outcome::Skipped(warning) = &lines[0].outcome else {
        panic!("expected a warning, got {:?}", lines[0].outcome);
    };
    assert_eq!(warning.kind, WarningKind::UnknownDirective);
    assert!(warning.message.contains("confetti"));
}

#[tokio::test]
async fn valid_directive_in_a_source_is_delivered() {
    let sandbox = Sandbox::new();
    sandbox.script("hello", r#"echo '{"$valet": "notify", "message": "hi"}'"#);
    let (_, lines) = collect(&sandbox.source(&["hello"])).await;
    assert!(matches!(&lines[0].outcome, Outcome::Directive(d) if d.name == "notify"));
}

/// The launcher spawns runs on a multi-threaded runtime.
#[allow(dead_code, clippy::let_underscore_future)]
fn runs_are_send(invocation: &Invocation, items: &[Item]) {
    fn is_send<T: Send>(_: &T) {}
    let source = run_source(invocation, |_| {});
    is_send(&source);
    let action = run_action(invocation, items);
    is_send(&action);
    let raw = run_source_raw(invocation);
    is_send(&raw);
}

#[tokio::test]
async fn raw_output() {
    let sandbox = Sandbox::new();
    let invocation = sandbox.sh(r#"printf '[\n  {"a": 1}\n]\n'; echo warn >&2"#);
    let (out, stderr) = run_source_raw(&invocation).await.unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "[\n  {\"a\": 1}\n]\n");
    assert_eq!(stderr, "warn\n");
}

#[tokio::test]
async fn preview_reads_the_item_and_prints_an_object() {
    let sandbox = Sandbox::new();
    let invocation = sandbox.sh(r##"cat > "$HOME/stdin"; echo '{"markdown": "# a"}'"##);
    let (out, _) = run_preview(&invocation, &item("a")).await.unwrap();
    let preview: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(preview, json!({"markdown": "# a"}));
    let stdin: Value = serde_json::from_str(&sandbox.read("stdin")).unwrap();
    assert_eq!(stdin, json!([{"id": "a", "title": "A"}]));
}

#[tokio::test]
async fn failed_preview() {
    let sandbox = Sandbox::new();
    let invocation = sandbox.sh("echo 'gh: Not Found (HTTP 404)' >&2; exit 1");
    let error = run_preview(&invocation, &item("a")).await.unwrap_err();
    assert_eq!(error.stderr(), Some("gh: Not Found (HTTP 404)\n"));
}
