//! Scenario tests for the `builtin-actions` spec, with recording scripts in
//! place of the system programs.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use valet_core::engine::Builtins;
use valet_core::item::{Item, ItemId};
use valet_core::protocol::ActionResult;

use super::{Programs, Provider};

/// A script that appends its arguments and stdin to `log`, then exits `code`.
fn recorder(dir: &Path, name: &str, log: &Path, code: i32) -> PathBuf {
    let path = dir.join(name);
    let script = format!(
        "#!/bin/sh\nprintf '%s|' \"$@\" >> '{log}'\nif [ ! -t 0 ]; then cat >> '{log}'; fi\necho >> '{log}'\nif [ {code} -ne 0 ]; then echo 'no such file' >&2; fi\nexit {code}\n",
        log = log.display()
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

struct Setup {
    provider: Provider,
    log: PathBuf,
    _dir: TempDir,
}

fn setup(code: i32) -> Setup {
    let dir = TempDir::new().unwrap();
    let log = dir.path().join("log");
    let provider = Provider::with_programs(Programs {
        open: recorder(dir.path(), "open", &log, code),
        copy: recorder(dir.path(), "pbcopy", &log, code),
        osascript: recorder(dir.path(), "osascript", &log, code),
        app_dirs: vec![dir.path().join("Applications"), dir.path().join("System")],
    });
    Setup {
        provider,
        log,
        _dir: dir,
    }
}

fn item() -> Vec<Item> {
    vec![Item::new(
        ItemId::new("/tmp/report.pdf").unwrap(),
        "report.pdf",
    )]
}

fn log(setup: &Setup) -> String {
    fs::read_to_string(&setup.log).unwrap_or_default()
}

#[tokio::test]
async fn open_uses_with_or_the_id() {
    let s = setup(0);
    let outcome = s
        .provider
        .action(
            "open",
            Some("https://github.com/plarea/valet".into()),
            item(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.result, ActionResult::Close);
    s.provider.action("open", None, item()).await.unwrap();
    assert_eq!(
        log(&s),
        "https://github.com/plarea/valet|\n/tmp/report.pdf|\n"
    );
}

#[tokio::test]
async fn copy_writes_stdin_and_notifies() {
    let s = setup(0);
    let outcome = s
        .provider
        .action(
            "copy",
            Some("git@github.com:plarea/valet.git".into()),
            item(),
        )
        .await
        .unwrap();
    assert_eq!(outcome.notifications, ["Copied"]);
    s.provider.action("copy", None, item()).await.unwrap();
    assert_eq!(log(&s), "|git@github.com:plarea/valet.git\n|report.pdf\n");
}

#[tokio::test]
async fn reveal_passes_r() {
    let s = setup(0);
    s.provider.action("reveal", None, item()).await.unwrap();
    assert_eq!(log(&s), "-R|/tmp/report.pdf|\n");
}

#[tokio::test]
async fn failures_carry_stderr() {
    let s = setup(1);
    let failure = s.provider.action("open", None, item()).await.unwrap_err();
    assert_eq!(failure.summary, "open exited with status 1");
    assert_eq!(failure.stderr, "no such file\n");
}

#[tokio::test]
async fn unimplemented_builtins() {
    let s = setup(0);
    let failure = s.provider.action("paste", None, item()).await.unwrap_err();
    assert_eq!(failure.summary, "builtin:paste is not available yet");
    let request = valet_core::engine::SourceRequest {
        command: "clipboard".into(),
        query: None,
        args: serde_json::Map::default(),
    };
    let failure = s
        .provider
        .source("clipboard", request.clone())
        .await
        .unwrap_err();
    assert_eq!(failure.summary, "builtin:clipboard is not available yet");
    let none = Provider { programs: None };
    let failure = none.action("open", None, item()).await.unwrap_err();
    assert_eq!(
        failure.summary,
        "builtin:open is not available on this platform"
    );
}

#[tokio::test]
async fn nothing_to_act_on() {
    let s = setup(0);
    let failure = s
        .provider
        .action("open", None, Vec::new())
        .await
        .unwrap_err();
    assert_eq!(failure.summary, "no item to act on");
}

fn make_app(root: &Path, relative: &str) {
    fs::create_dir_all(root.join(relative).join("Contents")).unwrap();
}

#[tokio::test]
async fn apps_source_lists_bundles() {
    let s = setup(0);
    let root = s.log.parent().unwrap().to_path_buf();
    make_app(&root, "Applications/Zed.app");
    make_app(&root, "Applications/calculator.app");
    make_app(&root, "Applications/Office/Word.app");
    make_app(&root, "Applications/Office/Notes.txt");
    make_app(&root, "Applications/Office/Deep/Hidden.app");
    make_app(&root, "System/Clock.app");
    fs::write(root.join("Applications/readme.txt"), "").unwrap();
    let request = valet_core::engine::SourceRequest {
        command: "apps".into(),
        query: None,
        args: serde_json::Map::default(),
    };
    let items = s.provider.source("apps", request).await.unwrap();
    let titles: Vec<&str> = items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(titles, ["calculator", "Clock", "Word", "Zed"]);
    let clock = &items[1];
    let path = root.join("System/Clock.app").display().to_string();
    assert_eq!(clock.id.as_str(), path);
    assert_eq!(
        clock.subtitle.as_deref(),
        Some(root.join("System").to_str().unwrap())
    );
    assert_eq!(clock.icon, Some(valet_core::item::Icon::App(path.clone())));
    assert_eq!(clock.data, Some(serde_json::json!({ "path": path })));
}

#[tokio::test]
async fn app_actions() {
    let s = setup(0);
    let app = vec![Item::new(
        ItemId::new("/Applications/Notes.app").unwrap(),
        "Notes",
    )];
    s.provider
        .action("app.open", None, app.clone())
        .await
        .unwrap();
    s.provider
        .action("app.reveal", None, app.clone())
        .await
        .unwrap();
    s.provider.action("app.quit", None, app).await.unwrap();
    assert_eq!(
        log(&s),
        concat!(
            "/Applications/Notes.app|\n",
            "-R|/Applications/Notes.app|\n",
            "-e|on run argv|-e|tell application (item 1 of argv) to quit|-e|end run|/Applications/Notes.app|\n",
        )
    );
}
