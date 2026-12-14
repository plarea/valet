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
    let failure = s.provider.action("nope", None, item()).await.unwrap_err();
    assert_eq!(failure.summary, "builtin:nope is not available yet");
    let request = valet_core::engine::SourceRequest {
        command: "x".into(),
        query: None,
        args: serde_json::Map::default(),
    };
    let failure = s
        .provider
        .source("nope", request.clone())
        .await
        .unwrap_err();
    assert_eq!(failure.summary, "builtin:nope is not available yet");
    let failure = s.provider.source("clipboard", request).await.unwrap_err();
    assert!(failure.summary.contains("needs a data directory"));
    let none = Provider {
        programs: None,
        history: None,
        paste: false,
    };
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

mod clipboard {
    use super::{Builtins, Provider, TempDir, log, setup};
    use crate::clipboard::{ClearScope, History, PRIVATE_TYPES, should_record};
    use valet_core::engine::SourceRequest;

    fn request() -> SourceRequest {
        SourceRequest {
            command: "clipboard".into(),
            query: None,
            args: serde_json::Map::default(),
        }
    }

    #[test]
    fn filter_skips_private_and_blank() {
        assert!(should_record("hello", &["public.utf8-plain-text".into()]));
        assert!(!should_record("  \n", &[]));
        for kind in PRIVATE_TYPES {
            assert!(!should_record("secret", &[(*kind).to_owned()]));
        }
    }

    #[test]
    fn record_moves_dedupes_and_prunes() {
        let dir = TempDir::new().unwrap();
        let history = History::open(&dir.path().join("data/clipboard.sqlite")).unwrap();
        history.record("one", 10, 3).unwrap();
        history.record("two", 20, 3).unwrap();
        let one = history.entries().unwrap()[1].id;
        history.record("one", 30, 3).unwrap();
        let entries = history.entries().unwrap();
        let texts: Vec<_> = entries.iter().map(|entry| entry.text.as_str()).collect();
        assert_eq!(texts, ["one", "two"]);
        assert_eq!(entries[0].id, one);
        assert_eq!(entries[0].copied_at, 30);

        history.toggle_pin(entries[1].id).unwrap();
        for text in ["three", "four", "five"] {
            history.record(text, 40, 3).unwrap();
        }
        let texts: Vec<_> = history
            .entries()
            .unwrap()
            .into_iter()
            .map(|entry| entry.text)
            .collect();
        // "two" is pinned (first, never pruned); "one" fell off.
        assert_eq!(texts, ["two", "five", "four", "three"]);

        history.record("ignored", 50, 0).unwrap();
        assert_eq!(history.entries().unwrap().len(), 4);
        assert_eq!(history.clear().unwrap(), 4);
        assert_eq!(history.entries().unwrap(), []);
    }

    #[test]
    fn clear_recent_keeps_pinned_and_older_entries() {
        let dir = TempDir::new().unwrap();
        let history = History::open(&dir.path().join("clipboard.sqlite")).unwrap();
        let now = 10_000;
        history.record("an hour ago", now - 3600, 10).unwrap();
        history
            .record("pinned, a minute ago", now - 60, 10)
            .unwrap();
        history.record("two minutes ago", now - 120, 10).unwrap();
        let pinned = history
            .entries()
            .unwrap()
            .into_iter()
            .find(|entry| entry.text.starts_with("pinned"))
            .unwrap();
        history.toggle_pin(pinned.id).unwrap();

        let scope = ClearScope::parse("5m").unwrap();
        assert_eq!(scope.describe(), "the last 5 minutes");
        assert_eq!(history.clear_scope(scope, now).unwrap(), 1);
        let texts: Vec<_> = history
            .entries()
            .unwrap()
            .into_iter()
            .map(|entry| entry.text)
            .collect();
        assert_eq!(texts, ["pinned, a minute ago", "an hour ago"]);

        assert_eq!(ClearScope::parse("ALL").unwrap(), ClearScope::All);
        assert_eq!(ClearScope::parse("1h").unwrap().describe(), "the last hour");
        assert!(ClearScope::parse("soon").is_err());
        assert_eq!(history.clear_scope(ClearScope::All, now).unwrap(), 2);
    }

    #[tokio::test]
    async fn source_and_actions() {
        let s = setup(0);
        let path = s.log.parent().unwrap().join("clipboard.sqlite");
        let history = History::open(&path).unwrap();
        history.record("  first line  \nsecond", 0, 10).unwrap();
        history.record("https://example.com", 0, 10).unwrap();
        let provider = Provider {
            history: Some(path),
            ..s.provider.clone()
        };

        let items = provider.source("clipboard", request()).await.unwrap();
        let titles: Vec<_> = items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, ["https://example.com", "first line"]);
        assert_eq!(
            items[1].data.as_ref().unwrap()["text"],
            "  first line  \nsecond"
        );
        assert!(items[1].subtitle.as_deref().unwrap().ends_with("· 2 lines"));

        let outcome = provider
            .action("clipboard.set", None, vec![items[1].clone()])
            .await
            .unwrap();
        assert_eq!(outcome.notifications, ["Copied"]);
        assert_eq!(log(&s), "|  first line  \nsecond\n");

        let outcome = provider
            .action("clipboard.pin", None, vec![items[1].clone()])
            .await
            .unwrap();
        assert!(outcome.reload);
        let items = provider.source("clipboard", request()).await.unwrap();
        assert_eq!(items[0].title, "first line");
        assert!(
            items[0]
                .subtitle
                .as_deref()
                .unwrap()
                .starts_with("Pinned · ")
        );

        provider
            .action("clipboard.delete", None, vec![items[1].clone()])
            .await
            .unwrap();
        let items = provider.source("clipboard", request()).await.unwrap();
        assert_eq!(items.len(), 1);

        let failure = provider
            .action("clipboard.delete", None, super::item())
            .await
            .unwrap_err();
        assert!(failure.summary.contains("not a clipboard history entry"));
    }
}

#[tokio::test]
async fn paste_copies_then_asks_to_paste() {
    let s = setup(0);
    let failure = s.provider.action("paste", None, item()).await.unwrap_err();
    assert_eq!(failure.summary, "builtin:paste works only in the launcher");
    assert_eq!(log(&s), "");

    let provider = s.provider.clone().with_paste();
    let outcome = provider
        .action("paste", Some("snippet".into()), item())
        .await
        .unwrap();
    assert!(outcome.paste);
    let mut entry = Item::new(ItemId::new("7").unwrap(), "first");
    entry.data = Some(serde_json::json!({ "text": "first\nsecond" }));
    let outcome = provider
        .action("clipboard.paste", None, vec![entry])
        .await
        .unwrap();
    assert!(outcome.paste);
    assert_eq!(log(&s), "|snippet\n|first\nsecond\n");
}

mod tabs {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::{Builtins, Item, Programs, Provider, TempDir};
    use valet_core::engine::SourceRequest;

    /// A provider whose osascript logs its last argument list and prints
    /// `stdout`, or fails like a refused Automation request.
    fn fake(stdout: &str, refused: bool) -> (Provider, TempDir) {
        let dir = TempDir::new().unwrap();
        let out = dir.path().join("out");
        fs::write(&out, stdout).unwrap();
        let log = dir.path().join("log");
        let script = dir.path().join("osascript");
        let body = if refused {
            "echo 'execution error: Not authorized to send Apple events to Brave Browser. (-1743)' >&2\nexit 1".to_owned()
        } else {
            format!("cat '{}'", out.display())
        };
        fs::write(
            &script,
            format!(
                "#!/bin/sh\nshift 4\nprintf '%s|' \"$@\" > '{}'\n{body}\n",
                log.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let provider = Provider::with_programs(Programs {
            open: script.clone(),
            copy: script.clone(),
            osascript: script,
            app_dirs: Vec::new(),
        });
        (provider, dir)
    }

    fn logged(dir: &TempDir) -> String {
        fs::read_to_string(dir.path().join("log")).unwrap()
    }

    fn request(browser: Option<&str>) -> SourceRequest {
        let mut args = serde_json::Map::new();
        if let Some(browser) = browser {
            args.insert("browser".into(), browser.into());
        }
        SourceRequest {
            command: "tabs".into(),
            query: None,
            args,
        }
    }

    #[tokio::test]
    async fn lists_tabs() {
        let (provider, dir) = fake(
            concat!(
                r#"[{"window":1,"tab":11,"title":"Valet","url":"https://github.com/plarea/valet"},"#,
                r#"{"window":2,"tab":21,"title":"","url":"https://example.com/"}]"#,
            ),
            false,
        );
        let items = provider
            .source("browser-tabs", request(None))
            .await
            .unwrap();
        // The browser name is an argument, never part of the script.
        assert_eq!(logged(&dir), "Brave Browser|");
        let titles: Vec<_> = items.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, ["Valet", "https://example.com/"]);
        assert_eq!(items[0].id.as_str(), "11");
        assert_eq!(
            items[0].data,
            Some(serde_json::json!({
                "browser": "Brave Browser",
                "window": 1,
                "tab": "11",
                "url": "https://github.com/plarea/valet",
            }))
        );

        provider
            .source("browser-tabs", request(Some("Google Chrome")))
            .await
            .unwrap();
        assert_eq!(logged(&dir), "Google Chrome|");
    }

    #[tokio::test]
    async fn focus_and_close() {
        let (provider, dir) = fake(
            r#"[{"window":1,"tab":11,"title":"A","url":"a"},{"window":1,"tab":12,"title":"B","url":"b"}]"#,
            false,
        );
        let items: Vec<Item> = provider
            .source("browser-tabs", request(None))
            .await
            .unwrap();
        let outcome = provider
            .action("tab.focus", None, vec![items[1].clone()])
            .await
            .unwrap();
        assert!(!outcome.reload);
        assert_eq!(logged(&dir), "Brave Browser|12|");
        let outcome = provider.action("tab.close", None, items).await.unwrap();
        assert!(outcome.reload);
        assert_eq!(logged(&dir), "Brave Browser|11|12|");
    }

    #[tokio::test]
    async fn refused_automation_is_explained() {
        let (provider, _dir) = fake("", true);
        let failure = provider
            .source("browser-tabs", request(None))
            .await
            .unwrap_err();
        assert_eq!(
            failure.summary,
            "Valet may not control Brave Browser: allow it in System Settings → Privacy & Security → Automation"
        );
    }
}
