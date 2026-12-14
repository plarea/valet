//! Scenario tests for the `engine` spec.

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;
use tokio::sync::mpsc;

use super::*;
use crate::cache::{Cache, Cached};
use crate::config::{self, Config, KeyChord};
use crate::frecency::Frecency;
use crate::item::{Item, ItemId};
use crate::protocol::Env;

const NOW: u64 = 1_800_000_000;

const CONFIG: &str = r#"
[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+v"
source = "builtin:clipboard"
actions = [{ run = "builtin:clipboard.set" }]

[[command]]
id = "repos"
name = "Plarea repos"
keyword = "gh"
source = { exec = ["plarea-repos"], cache = "1h" }
actions = [
    { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
    { key = "cmd+c", name = "Copy SSH clone URL", run = "builtin:copy", with = "{{data.sshUrl}}" },
    { key = "cmd+p", name = "Pull requests", push = "repo-prs", args = { repo = "plarea/{{title}}" } },
    { key = "cmd+s", name = "Share", exec = ["share", "{{id}}"] },
]

[[command]]
id = "env"
name = "Reload environment"
source = "builtin:apps"
actions = [{ run = "builtin:reload-environment" }]

[[source]]
id = "repo-prs"
name = "Pull requests"
exec = ["gh", "pr", "list", "-R", "{{args.repo}}"]

[[command]]
id = "search"
name = "Search"
source = { exec = ["search", "{{query}}"], query = true }
actions = [{ run = "builtin:open" }]
"#;

fn load(text: &str) -> Arc<Config> {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("valet.toml"), text).unwrap();
    Arc::new(config::load(dir.path()).unwrap_or_else(|problems| panic!("{problems:#?}")))
}

fn env() -> Env {
    [("PATH", "/usr/bin:/bin"), ("HOME", "/Users/ada")]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

fn session() -> Session {
    Session::new(load(CONFIG), env(), Frecency::new(), None, NOW)
}

fn repo(name: &str) -> Item {
    let mut item = Item::new(
        ItemId::new(format!("https://github.com/plarea/{name}")).unwrap(),
        name,
    );
    item.data = Some(
        json!({"url": format!("https://github.com/plarea/{name}"), "sshUrl": format!("git@github.com:plarea/{name}.git")}),
    );
    item
}

fn repos() -> Vec<Item> {
    ["valet", "valet-cookbook", "eval-harness", "intervals"]
        .into_iter()
        .map(repo)
        .collect()
}

fn titles(view: &View) -> Vec<String> {
    view.sections
        .iter()
        .flat_map(|section| section.rows.iter().map(|row| row.title.clone()))
        .collect()
}

fn source_run(effects: &[Effect]) -> &SourceRun {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunSource(run) => Some(run),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no RunSource in {effects:#?}"))
}

fn argv(run: &SourceRun) -> Vec<String> {
    match &run.kind {
        SourceRunKind::Exec { invocation, .. } => invocation.argv.clone(),
        SourceRunKind::Builtin { name, .. } => vec![format!("builtin:{name}")],
    }
}

/// Opens `repos` and loads its items.
fn opened_repos() -> (Session, SourceRun) {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: repos(),
        },
        NOW,
    );
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Ok(NOW),
        },
        NOW,
    );
    (session, run)
}

fn chord(text: &str) -> KeyChord {
    text.parse().unwrap()
}

#[test]
fn root_list() {
    let session = session();
    let view = session.view(NOW);
    assert_eq!(view.sections[0].label, "Commands");
    assert_eq!(
        titles(&view),
        [
            "Clipboard history",
            "Plarea repos",
            "Reload environment",
            "Search"
        ]
    );
    let rows = &view.sections[0].rows;
    assert_eq!(rows[0].subtitle.as_deref(), Some("builtin:clipboard"));
    assert_eq!(rows[0].keys, ["⌘", "⇧", "V"]);
    assert_eq!(rows[1].subtitle.as_deref(), Some("plarea-repos"));
    assert_eq!(rows[1].keyword.as_deref(), Some("gh"));
    assert_eq!(view.selected, Some(0));
    assert_eq!(view.primary.as_deref(), Some("Open command"));
    assert_eq!(view.placeholder, "Search commands and apps…");
    let status: Vec<_> = view.status.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(status, ["valet.toml", "4 commands"]);
    assert_eq!(view.state, SourceState::Idle);
}

#[test]
fn typing_at_root_highlights_and_hints_tab() {
    let mut session = session();
    session.set_query("cl", NOW);
    let view = session.view(NOW);
    assert_eq!(titles(&view), ["Clipboard history"]);
    assert_eq!(view.sections[0].rows[0].positions, [0, 1]);
    assert_eq!(view.status[0].key.as_deref(), Some("⇥"));
    assert_eq!(view.status[0].text, "Search in Clipboard history");
}

#[test]
fn keyword_shortcut() {
    let mut session = session();
    let effects = session.set_query("gh ", NOW);
    assert_eq!(argv(source_run(&effects)), ["plarea-repos"]);
    let view = session.view(NOW);
    assert_eq!(view.crumbs, ["Plarea repos"]);
    assert_eq!(view.query, "");
    assert_eq!(view.state, SourceState::Loading);
    assert!(view.busy);
    assert_eq!(view.placeholder, "Search Plarea repos");
}

#[test]
fn tab_carries_the_query() {
    let mut session = session();
    session.set_query("plar", NOW);
    let effects = session.tab(NOW);
    assert_eq!(argv(source_run(&effects)), ["plarea-repos"]);
    let view = session.view(NOW);
    assert_eq!(view.crumbs, ["Plarea repos"]);
    assert_eq!(view.query, "plar");
}

#[test]
fn results_and_counts() {
    let (mut session, _) = opened_repos();
    session.set_query("val", NOW);
    let view = session.view(NOW);
    assert_eq!(
        titles(&view),
        ["valet", "valet-cookbook", "eval-harness", "intervals"]
    );
    assert_eq!((view.matched, view.total), (4, 4));
    assert_eq!(view.sections[0].rows[0].positions, [0, 1, 2]);
    assert_eq!(view.primary.as_deref(), Some("Open in browser"));
    let status: Vec<_> = view.status.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(status, ["Plarea repos", "4 of 4"]);
    session.set_query("cook", NOW);
    assert_eq!(titles(&session.view(NOW)), ["valet-cookbook"]);
}

#[test]
fn streaming_state() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: vec![repo("valet")],
        },
        NOW,
    );
    let view = session.view(NOW);
    assert_eq!(view.state, SourceState::Streaming);
    assert!(view.busy);
    assert_eq!(titles(&view), ["valet"]);
    assert!(!session.settled());
}

#[test]
fn query_change_resets_selection() {
    let (mut session, _) = opened_repos();
    session.move_selection(2);
    assert_eq!(session.view(NOW).selected, Some(2));
    session.move_selection(10);
    assert_eq!(session.view(NOW).selected, Some(3));
    session.move_selection(-10);
    assert_eq!(session.view(NOW).selected, Some(0));
    session.move_selection(2);
    session.set_query("v", NOW);
    assert_eq!(session.view(NOW).selected, Some(0));
}

#[test]
fn drill_down_and_back() {
    let (mut session, _) = opened_repos();
    session.set_query("valet", NOW);
    let effects = session.key(&chord("cmd+p"), NOW).unwrap();
    let run = source_run(&effects);
    assert_eq!(argv(run), ["gh", "pr", "list", "-R", "plarea/valet"]);
    let SourceRunKind::Exec { invocation, .. } = &run.kind else {
        panic!("exec");
    };
    assert_eq!(invocation.context.args["repo"], json!("plarea/valet"));
    let view = session.view(NOW);
    assert_eq!(view.crumbs, ["Plarea repos", "valet", "Pull requests"]);
    assert_eq!(view.escape, "esc back");
    assert_eq!(view.placeholder, "Filter pull requests");
    assert_eq!(view.status[0].key.as_deref(), Some("esc"));
    assert_eq!(view.status[0].text, "Back to valet");

    let effects = session.escape(NOW);
    assert_eq!(effects, [Effect::Cancel { frame: run.frame }]);
    let view = session.view(NOW);
    assert_eq!(view.crumbs, ["Plarea repos"]);
    assert_eq!(view.query, "valet");
    assert_eq!(session.escape(NOW), []);
    assert_eq!(session.view(NOW).query, "");
    assert!(matches!(session.escape(NOW)[..], [Effect::Cancel { .. }]));
    assert!(session.at_root());
    assert_eq!(session.escape(NOW), [Effect::Close]);
}

#[test]
fn reset_returns_to_root() {
    let (mut session, run) = opened_repos();
    session.set_query("val", NOW);
    session.key(&chord("cmd+p"), NOW).unwrap();
    session.toggle_palette();
    let effects = session.reset(NOW);
    assert_eq!(effects.len(), 2);
    assert!(effects.contains(&Effect::Cancel { frame: run.frame }));
    assert!(session.at_root());
    assert!(!session.palette_open());
    let view = session.view(NOW);
    assert_eq!(view.query, "");
    assert_eq!(view.selected, Some(0));
    session.notify(NoticeKind::Error, "1 problem in the configuration");
    assert_eq!(
        session.view(NOW).notice.unwrap().message,
        "1 problem in the configuration"
    );
}

#[test]
fn builtin_action_renders_with() {
    let (mut session, _) = opened_repos();
    let effects = session.key(&chord("cmd+c"), NOW).unwrap();
    assert!(effects.contains(&Effect::SaveFrecency));
    let run = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunAction(run) => Some(run),
            _ => None,
        })
        .unwrap();
    assert_eq!(run.name, "Copy SSH clone URL");
    assert_eq!(
        run.kind,
        ActionRunKind::Builtin {
            name: "copy".into(),
            with: Some("git@github.com:plarea/valet.git".into())
        }
    );
    assert!(
        session
            .frecency()
            .value("repos", "https://github.com/plarea/valet", NOW)
            > 0.0
    );
    assert!(!session.settled());
}

#[test]
fn exec_action_results() {
    let (mut session, _) = opened_repos();
    let effects = session.key(&chord("cmd+s"), NOW).unwrap();
    let run = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunAction(run) => Some(run.clone()),
            _ => None,
        })
        .unwrap();
    let ActionRunKind::Exec { invocation } = &run.kind else {
        panic!("exec");
    };
    assert_eq!(
        invocation.argv,
        ["share", "https://github.com/plarea/valet"]
    );
    assert_eq!(run.items, [repo("valet")]);

    let pushed = ActionOutcome {
        result: crate::protocol::ActionResult::Push(vec![repo("link")]),
        notifications: vec!["Shared".into()],
        set_query: None,
        reload: false,
        paste: false,
    };
    let effects = session.handle(
        Event::ActionDone {
            frame: run.frame,
            name: run.name.clone(),
            result: Ok(pushed),
        },
        NOW,
    );
    assert_eq!(effects, []);
    let view = session.view(NOW);
    assert_eq!(view.crumbs, ["Plarea repos", "Share"]);
    assert_eq!(titles(&view), ["link"]);
    assert_eq!(view.notice.unwrap().message, "Shared");
    assert!(session.settled());

    // `reload` on pushed items (no source) only stays open.
    let effects = session.handle(
        Event::ActionDone {
            frame: session.top().id,
            name: "Refresh".into(),
            result: Ok(ActionOutcome::reload()),
        },
        NOW,
    );
    assert_eq!(effects, []);
    assert_eq!(titles(&session.view(NOW)), ["link"]);

    let effects = session.handle(
        Event::ActionDone {
            frame: run.frame,
            name: run.name,
            result: Ok(ActionOutcome::close()),
        },
        NOW,
    );
    assert_eq!(effects, [Effect::Close]);
}

#[test]
fn missing_placeholder() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: vec![Item::new(ItemId::new("x").unwrap(), "x")],
        },
        NOW,
    );
    let effects = session.enter(NOW);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::RunAction(_)))
    );
    let notice = session.view(NOW).notice.unwrap();
    assert_eq!(notice.kind, NoticeKind::Error);
    assert!(notice.message.contains("data.url"), "{}", notice.message);
}

#[test]
fn action_failure_is_a_notice() {
    let (mut session, _) = opened_repos();
    let effects = session.enter(NOW);
    let frame = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunAction(run) => Some(run.frame),
            _ => None,
        })
        .unwrap();
    session.handle(
        Event::ActionDone {
            frame,
            name: "Open in browser".into(),
            result: Err(Failure {
                summary: "open exited with status 1".into(),
                stderr: "boom\n".into(),
            }),
        },
        NOW,
    );
    assert_eq!(
        session.view(NOW).notice.unwrap().message,
        "Open in browser failed: open exited with status 1\nboom"
    );
}

#[test]
fn reload_environment() {
    let mut session = session();
    let effects = session.open_command("env", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: vec![Item::new(ItemId::new("x").unwrap(), "x")],
        },
        NOW,
    );
    let effects = session.enter(NOW);
    assert_eq!(
        effects,
        [
            Effect::SaveFrecency,
            Effect::ReloadEnvironment,
            Effect::Close
        ]
    );
}

#[test]
fn refresh_failure_over_cache() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    assert!(run.cache.is_some());
    session.handle(
        Event::Cached {
            frame: run.frame,
            generation: run.generation,
            cached: Cached {
                items: repos(),
                fetched_at: NOW - 2 * 3_600,
            },
            fresh: false,
        },
        NOW,
    );
    let view = session.view(NOW);
    assert_eq!(
        view.state,
        SourceState::Refreshing {
            cached_at: NOW - 7_200
        }
    );
    let status: Vec<_> = view.status.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(status, ["Plarea repos", "4 items", "Refreshing…"]);

    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Err(Failure {
                summary: "plarea-repos exited with status 1".into(),
                stderr: "To get started with GitHub CLI, please run:  gh auth login\n\n".into(),
            }),
        },
        NOW,
    );
    let view = session.view(NOW);
    let banner = view.banner.clone().unwrap();
    assert_eq!(banner.title, "Couldn’t refresh Plarea repos");
    assert_eq!(
        banner.message,
        "plarea-repos exited with status 1. Showing results cached 2 h ago."
    );
    assert_eq!(
        banner.detail.as_deref(),
        Some("To get started with GitHub CLI, please run:  gh auth login")
    );
    assert_eq!(view.sections[0].label, "Cached results");
    assert!(view.sections[0].dimmed);
    assert_eq!(titles(&view).len(), 4);
    let status: Vec<_> = view.status.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(status, ["Plarea repos", "4 cached", "Refresh failed"]);
    assert!(session.settled());

    // Retry ignores the fresh-cache check and keeps the cached items visible.
    let effects = session.retry();
    let retry = source_run(&effects);
    assert!(retry.cache.as_ref().unwrap().force);
    assert_eq!(
        session.view(NOW).state,
        SourceState::Refreshing {
            cached_at: NOW - 7_200
        }
    );
}

#[test]
fn fresh_cache() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Cached {
            frame: run.frame,
            generation: run.generation,
            cached: Cached {
                items: repos(),
                fetched_at: NOW - 60,
            },
            fresh: true,
        },
        NOW,
    );
    let view = session.view(NOW);
    assert_eq!(
        view.state,
        SourceState::Ready {
            cached_at: Some(NOW - 60)
        }
    );
    assert!(session.settled());
    assert_eq!(view.status.last().unwrap().text, "cached 1 min ago");
}

#[test]
fn query_sources_debounce_and_ignore_stale_runs() {
    let mut session = session();
    let first = source_run(&session.open_command("search", "", NOW)).clone();
    assert_eq!(first.delay, Duration::ZERO);
    let mut runs = Vec::new();
    for query in ["r", "ru", "rus"] {
        runs.push(source_run(&session.set_query(query, NOW)).clone());
    }
    assert!(runs.iter().all(|run| run.delay == QUERY_DEBOUNCE));
    assert_eq!(argv(&runs[2]), ["search", "rus"]);
    let SourceRunKind::Exec { invocation, .. } = &runs[2].kind else {
        panic!("exec");
    };
    assert_eq!(invocation.context.query.as_deref(), Some("rus"));
    assert!(runs[0].generation < runs[2].generation);

    // A late result from an earlier run is ignored.
    session.handle(
        Event::Items {
            frame: runs[0].frame,
            generation: runs[0].generation,
            items: vec![Item::new(ItemId::new("old").unwrap(), "old")],
        },
        NOW,
    );
    assert_eq!(titles(&session.view(NOW)), Vec::<String>::new());
    session.handle(
        Event::Items {
            frame: runs[2].frame,
            generation: runs[2].generation,
            items: vec![Item::new(ItemId::new("rust").unwrap(), "Rust book")],
        },
        NOW,
    );
    // Query sources are not filtered again.
    assert_eq!(titles(&session.view(NOW)), ["Rust book"]);
}

#[test]
fn palette() {
    let (mut session, _) = opened_repos();
    session.toggle_palette();
    let view = session.view(NOW);
    let palette = view.palette.unwrap();
    let names: Vec<_> = palette.actions.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Open in browser",
            "Copy SSH clone URL",
            "Pull requests",
            "Share"
        ]
    );
    assert_eq!(palette.actions[0].keys, ["↵"]);
    assert_eq!(palette.actions[1].keys, ["⌘", "C"]);
    assert!(palette.actions[2].push);
    session.set_query("pull", NOW);
    assert_eq!(session.view(NOW).query, "");
    let effects = session.enter(NOW);
    assert_eq!(
        argv(source_run(&effects)),
        ["gh", "pr", "list", "-R", "plarea/valet"]
    );
    assert!(!session.palette_open());
}

#[test]
fn view_caps_rows() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    let items: Vec<Item> = (0..500)
        .map(|i| Item::new(ItemId::new(i.to_string()).unwrap(), format!("item {i}")))
        .collect();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items,
        },
        NOW,
    );
    let view = session.view(NOW);
    assert_eq!(view.sections[0].rows.len(), VIEW_ROWS);
    assert_eq!(view.total, 500);
    session.select(250);
    assert_eq!(session.view(NOW).sections[0].rows.len(), 251);
}

#[test]
fn frecency_orders_root() {
    let mut session = session();
    session.open_command("search", "", NOW);
    session.escape(NOW);
    assert_eq!(titles(&session.view(NOW))[0], "Search");
}

// ----- driver integration --------------------------------------------------

fn now_fixed() -> u64 {
    NOW
}

struct Harness {
    session: Session,
    driver: Driver,
    events: mpsc::UnboundedReceiver<Event>,
    _cache: TempDir,
}

fn harness(config: &str, cache: Option<TempDir>) -> Harness {
    let cache = cache.unwrap_or_else(|| TempDir::new().unwrap());
    let (tx, rx) = mpsc::unbounded_channel();
    let driver = Driver::new(
        Arc::new(NoBuiltins),
        Some(Cache::new(cache.path().to_path_buf())),
        tx,
    )
    .with_clock(now_fixed);
    Harness {
        session: Session::new(load(config), env(), Frecency::new(), None, NOW),
        driver,
        events: rx,
        _cache: cache,
    }
}

impl Harness {
    async fn open(&mut self, id: &str) -> Vec<Effect> {
        let effects = self.session.open_command(id, "", NOW);
        run_until_settled(
            &mut self.session,
            &mut self.driver,
            &mut self.events,
            effects,
            now_fixed,
        )
        .await
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn streamed_exec_source() {
    let mut h = harness(
        r#"
[[command]]
id = "s"
name = "S"
source = { exec = ["sh", "-c", "echo '{\"id\":\"a\",\"title\":\"Alpha\"}'; echo '{\"id\":\"b\",\"title\":\"Beta\"}'"] }
actions = [{ run = "builtin:open" }]
"#,
        None,
    );
    h.open("s").await;
    let view = h.session.view(NOW);
    assert_eq!(titles(&view), ["Alpha", "Beta"]);
    assert_eq!(view.state, SourceState::Ready { cached_at: None });
}

#[tokio::test(flavor = "multi_thread")]
async fn mapped_source_with_pretty_array() {
    let mut h = harness(
        r##"
[[command]]
id = "prs"
name = "PRs"
source = { exec = ["sh", "-c", "printf '[\\n  {\"number\": 48, \"title\": \"stream\", \"url\": \"u48\"},\\n  {\"number\": 47, \"title\": \"focus\", \"url\": \"u47\"}\\n]\\n'"], item = { id = "{{url}}", title = "#{{number}} {{title}}" } }
actions = [{ run = "builtin:open", with = "{{data.url}}" }]
"##,
        None,
    );
    h.open("prs").await;
    assert_eq!(titles(&h.session.view(NOW)), ["#48 stream", "#47 focus"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn cache_serves_fresh_results_without_running() {
    let dir = TempDir::new().unwrap();
    let counter = dir.path().join("runs");
    let config = format!(
        r#"
[[command]]
id = "c"
name = "C"
source = {{ exec = ["sh", "-c", "echo x >> '{}'; echo '{{\"id\":\"a\",\"title\":\"A\"}}'"], cache = "1h" }}
actions = [{{ run = "builtin:open" }}]
"#,
        counter.display()
    );
    let cache = TempDir::new().unwrap();
    let cache_path = cache.path().to_path_buf();
    let mut h = harness(&config, Some(cache));
    h.open("c").await;
    assert_eq!(fs::read_to_string(&counter).unwrap().lines().count(), 1);

    // A new session with the same cache: fresh, so no second run.
    let (tx, rx) = mpsc::unbounded_channel();
    let mut second = Harness {
        session: Session::new(load(&config), env(), Frecency::new(), None, NOW),
        driver: Driver::new(Arc::new(NoBuiltins), Some(Cache::new(cache_path)), tx)
            .with_clock(now_fixed),
        events: rx,
        _cache: TempDir::new().unwrap(),
    };
    second.open("c").await;
    let view = second.session.view(NOW);
    assert_eq!(titles(&view), ["A"]);
    assert_eq!(
        view.state,
        SourceState::Ready {
            cached_at: Some(NOW)
        }
    );
    assert_eq!(fs::read_to_string(&counter).unwrap().lines().count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn missing_builtin_provider() {
    let mut h = harness(CONFIG, None);
    h.open("clipboard").await;
    let view = h.session.view(NOW);
    let SourceState::Failed { failure, .. } = &view.state else {
        panic!("{:?}", view.state);
    };
    assert_eq!(failure.summary, "builtin:clipboard is not available yet");
    assert_eq!(
        view.banner.unwrap().title,
        "Couldn’t load Clipboard history"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn exec_action_pushes_items() {
    let mut h = harness(
        r#"
[[command]]
id = "s"
name = "S"
source = { exec = ["sh", "-c", "echo '{\"id\":\"a\",\"title\":\"Alpha\"}'"] }
actions = [{ name = "Expand", exec = ["sh", "-c", "echo '{\"id\":\"b\",\"title\":\"Child of Alpha\"}'"] }]
"#,
        None,
    );
    h.open("s").await;
    let effects = h.session.enter(NOW);
    let app = run_until_settled(
        &mut h.session,
        &mut h.driver,
        &mut h.events,
        effects,
        now_fixed,
    )
    .await;
    assert_eq!(app, [Effect::SaveFrecency]);
    let view = h.session.view(NOW);
    assert_eq!(view.crumbs, ["S", "Expand"]);
    assert_eq!(titles(&view), ["Child of Alpha"]);
}

fn app(name: &str) -> Item {
    let mut item = Item::new(
        ItemId::new(format!("/Applications/{name}.app")).unwrap(),
        name,
    );
    item.subtitle = Some("/Applications".into());
    item
}

/// A session whose root search has loaded `apps`.
fn with_root_apps(apps: Vec<Item>) -> Session {
    load_root_apps(session(), apps)
}

/// A session with `[settings] root_order = "kind"`.
fn kind_session() -> Session {
    let config = format!("[settings]\nroot_order = \"kind\"\n{CONFIG}");
    Session::new(load(&config), env(), Frecency::new(), None, NOW)
}

fn load_root_apps(mut session: Session, apps: Vec<Item>) -> Session {
    let effects = session.start();
    let run = source_run(&effects).clone();
    assert_eq!(argv(&run), ["builtin:apps"]);
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: apps,
        },
        NOW,
    );
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Ok(NOW),
        },
        NOW,
    );
    session
}

#[test]
fn root_apps_appear_when_typing() {
    let mut session = with_root_apps(vec![app("Clock"), app("Zed")]);
    let view = session.view(NOW);
    let labels: Vec<_> = view.sections.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["Commands"]);
    assert_eq!(view.state, SourceState::Idle);

    session.set_query("cl", NOW);
    let view = session.view(NOW);
    let labels: Vec<_> = view.sections.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(labels, ["Results"]);
    assert_eq!(titles(&view), ["Clipboard history", "Clock"]);
    assert_eq!(view.sections[0].rows[1].positions, [0, 1]);
    assert_eq!(view.primary.as_deref(), Some("Open command"));

    session.move_selection(1);
    let view = session.view(NOW);
    assert_eq!(view.primary.as_deref(), Some("Open"));
    let names: Vec<_> = view.actions.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["Open", "Reveal in Finder", "Quit"]);

    let effects = session.enter(NOW);
    let run = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunAction(run) => Some(run),
            _ => None,
        })
        .expect("an action runs");
    assert_eq!(
        run.kind,
        ActionRunKind::Builtin {
            name: "app.open".into(),
            with: None
        }
    );
    assert_eq!(run.items, [app("Clock")]);
    assert!(effects.contains(&Effect::SaveFrecency));
    assert!(
        session
            .frecency()
            .value(ROOT_NAMESPACE, "/Applications/Clock.app", NOW)
            > 0.0
    );
}

#[test]
fn root_apps_failure_is_quiet() {
    let mut session = session();
    let run = source_run(&session.start()).clone();
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Err(Failure::new(
                "builtin:apps is not available on this platform",
            )),
        },
        NOW,
    );
    session.set_query("cl", NOW);
    let view = session.view(NOW);
    assert!(view.banner.is_none());
    assert!(!view.busy);
    assert_eq!(titles(&view), ["Clipboard history"]);
}

#[test]
fn root_apps_can_be_turned_off() {
    let config = format!("[settings]\napps_in_root = false\n{CONFIG}");
    let mut session = Session::new(load(&config), env(), Frecency::new(), None, NOW);
    assert_eq!(session.start(), []);
}

#[test]
fn reload_outcome_reruns_the_source_and_keeps_position() {
    let (mut session, first) = opened_repos();
    session.move_selection(2);
    let effects = session.handle(
        Event::ActionDone {
            frame: first.frame,
            name: "Delete".into(),
            result: Ok(ActionOutcome::reload()),
        },
        NOW,
    );
    let run = source_run(&effects).clone();
    assert_eq!(run.frame, first.frame);
    assert!(run.generation > first.generation);
    assert!(!effects.contains(&Effect::Close));
    let mut fewer = repos();
    fewer.remove(2);
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items: fewer,
        },
        NOW,
    );
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Ok(NOW),
        },
        NOW,
    );
    let view = session.view(NOW);
    assert_eq!(titles(&view), ["valet", "valet-cookbook", "intervals"]);
    assert_eq!(view.selected, Some(2));
}

#[test]
fn paste_outcome_closes_then_pastes() {
    let (mut session, run) = opened_repos();
    let effects = session.handle(
        Event::ActionDone {
            frame: run.frame,
            name: "Paste".into(),
            result: Ok(ActionOutcome::paste()),
        },
        NOW,
    );
    assert_eq!(effects, [Effect::Close, Effect::Paste]);
}

const QUICKLINKS: &str = r#"
[[quicklink]]
keyword = "npm"
name = "npm"
url = "https://www.npmjs.com/search?q={{query}}"

[[quicklink]]
keyword = "news"
name = "Hacker News"
url = "https://news.ycombinator.com"
"#;

fn with_quicklinks() -> Session {
    let config = format!("{CONFIG}{QUICKLINKS}");
    Session::new(load(&config), env(), Frecency::new(), None, NOW)
}

fn opened_url(effects: &[Effect]) -> Option<String> {
    effects.iter().find_map(|effect| match effect {
        Effect::RunAction(ActionRun {
            kind: ActionRunKind::Builtin { name, with },
            ..
        }) if name == "open" => with.clone(),
        _ => None,
    })
}

#[test]
fn quicklink_keyword_search() {
    let mut session = with_quicklinks();
    session.set_query("npm react dom", NOW);
    let view = session.view(NOW);
    assert_eq!(view.sections[0].label, "Results");
    assert_eq!(view.selected, Some(0));
    let row = &view.sections[0].rows[0];
    assert_eq!(row.title, "Search npm for “react dom”");
    assert_eq!(
        row.subtitle.as_deref(),
        Some("https://www.npmjs.com/search?q=react%20dom")
    );
    assert_eq!(view.primary.as_deref(), Some("Search"));
    let effects = session.enter(NOW);
    assert_eq!(
        opened_url(&effects).as_deref(),
        Some("https://www.npmjs.com/search?q=react%20dom")
    );
    assert!(effects.contains(&Effect::SaveFrecency));
    assert!(
        session
            .frecency()
            .value(ROOT_NAMESPACE, "quicklink:npm", NOW)
            > 0.0
    );
}

#[test]
fn quicklink_without_term_waits() {
    let mut session = with_quicklinks();
    session.set_query("npm ", NOW);
    assert_eq!(session.view(NOW).sections[0].rows[0].title, "Search npm…");
    assert_eq!(session.enter(NOW), []);
}

#[test]
fn finding_a_quicklink_fills_its_keyword() {
    let mut session = with_quicklinks();
    session.set_query("np", NOW);
    let view = session.view(NOW);
    let index = titles(&view)
        .iter()
        .position(|title| title == "npm")
        .expect("the npm quicklink");
    session.select(index);
    assert_eq!(session.enter(NOW), []);
    assert_eq!(session.view(NOW).query, "npm ");

    // A bookmark opens at once.
    session.set_query("hacker", NOW);
    let effects = session.enter(NOW);
    assert_eq!(
        opened_url(&effects).as_deref(),
        Some("https://news.ycombinator.com")
    );
}

#[test]
fn quicklink_hotkey_types_the_keyword() {
    let mut session = with_quicklinks();
    session.open_command("repos", "", NOW);
    session.start_quicklink("npm", NOW);
    let view = session.view(NOW);
    assert_eq!(view.query, "npm ");
    assert_eq!(view.crumbs, session_root_crumbs());
}

fn session_root_crumbs() -> Vec<String> {
    session().view(NOW).crumbs
}

#[test]
fn escape_close_mode_closes_at_once() {
    let config = format!("[settings]\nescape = \"close\"\n{CONFIG}");
    let mut session = Session::new(load(&config), env(), Frecency::new(), None, NOW);
    session.open_command("repos", "", NOW);
    session.set_query("val", NOW);
    session.toggle_palette();
    // The palette closes first.
    assert_eq!(session.escape(NOW), []);
    assert_eq!(session.escape(NOW), [Effect::Close]);
    assert_eq!(session.view(NOW).escape, "esc");
}

#[test]
fn action_command_runs_from_root() {
    let config = format!(
        "{CONFIG}\n[[command]]\nid = \"clear-5m\"\nname = \"Clear clipboard: last 5 minutes\"\naction = {{ run = \"builtin:clipboard.clear\", with = \"5m\" }}\n"
    );
    let mut session = Session::new(load(&config), env(), Frecency::new(), None, NOW);
    session.set_query("clear 5", NOW);
    let view = session.view(NOW);
    assert_eq!(
        view.sections[0].rows[0].title,
        "Clear clipboard: last 5 minutes"
    );
    assert_eq!(
        view.primary.as_deref(),
        Some("Clear clipboard: last 5 minutes")
    );
    let effects = session.enter(NOW);
    let run = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunAction(run) => Some(run.clone()),
            _ => None,
        })
        .expect("runs the action");
    assert_eq!(
        run.kind,
        ActionRunKind::Builtin {
            name: "clipboard.clear".to_owned(),
            with: Some("5m".to_owned())
        }
    );
    assert_eq!(run.items, []);
    assert!(session.at_root());
    assert!(session.frecency().value(ROOT_NAMESPACE, "clear-5m", NOW) > 0.0);

    let mut outcome = ActionOutcome::reload();
    outcome.notifications.push("Cleared 2 entries".to_owned());
    let effects = session.handle(
        Event::ActionDone {
            frame: run.frame,
            name: run.name.clone(),
            result: Ok(outcome),
        },
        NOW,
    );
    assert_eq!(effects, []);
    assert!(session.view(NOW).notice.is_some());
}

/// Section labels of the current view.
fn labels(session: &Session) -> Vec<String> {
    session
        .view(NOW)
        .sections
        .iter()
        .map(|section| section.label.clone())
        .collect()
}

/// Types `query` in root search and presses Enter on the first row.
fn choose(session: &mut Session, query: &str) {
    session.reset(NOW);
    session.set_query(query, NOW);
    session.select(0);
    session.enter(NOW);
}

#[test]
fn learned_prefix_favours_the_choice() {
    let mut session = with_root_apps(vec![app("Safari"), app("Slack")]);
    session.set_query("s", NOW);
    assert_eq!(titles(&session.view(NOW))[0], "Search");
    for _ in 0..3 {
        choose(&mut session, "saf");
    }
    session.reset(NOW);
    session.set_query("s", NOW);
    let view = session.view(NOW);
    assert_eq!(view.sections[0].label, "Results");
    assert_eq!(titles(&view)[0], "Safari");
}

#[test]
fn a_much_better_match_beats_a_weak_learned_choice() {
    let mut session = with_root_apps(vec![app("Clock")]);
    choose(&mut session, "c");
    session.reset(NOW);
    session.set_query("clo", NOW);
    assert_eq!(titles(&session.view(NOW))[0], "Clock");
}

#[test]
fn frequently_used_comes_first_with_an_empty_query() {
    let mut session = with_root_apps(vec![app("Safari"), app("Zed")]);
    assert_eq!(labels(&session), ["Commands"]);
    for _ in 0..5 {
        choose(&mut session, "safari");
    }
    choose(&mut session, "plarea");
    session.reset(NOW);
    assert_eq!(labels(&session), ["Frequently used", "Commands"]);
    let view = session.view(NOW);
    assert_eq!(view.sections[0].rows.len(), 2);
    assert_eq!(
        titles(&view),
        [
            "Safari",
            "Plarea repos",
            "Clipboard history",
            "Reload environment",
            "Search"
        ]
    );
    assert_eq!(view.total, 4);
}

#[test]
fn kind_order_keeps_sections() {
    let mut session = load_root_apps(kind_session(), vec![app("Clock")]);
    choose(&mut session, "clock");
    session.reset(NOW);
    assert_eq!(labels(&session), ["Commands"]);
    session.set_query("cl", NOW);
    assert_eq!(labels(&session), ["Commands", "Applications"]);
    assert_eq!(titles(&session.view(NOW)), ["Clipboard history", "Clock"]);
}

// ----- details pane (`preview-pane` spec) -----------------------------------

/// `CONFIG` with a preview program on `repos`, and `settings` prepended.
fn preview_config(settings: &str) -> String {
    let config = CONFIG.replace(
        r#"source = { exec = ["plarea-repos"], cache = "1h" }"#,
        r#"source = { exec = ["plarea-repos"], cache = "1h" }
preview = { exec = ["/usr/local/bin/readme-preview", "{{data.url}}"], timeout = "3s" }"#,
    );
    format!("{settings}\n{config}")
}

/// Opens `repos` (with a preview program) and loads `items`.
fn previewing(settings: &str, items: Vec<Item>) -> Session {
    let mut session = Session::new(
        load(&preview_config(settings)),
        env(),
        Frecency::new(),
        None,
        NOW,
    );
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items,
        },
        NOW,
    );
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Ok(NOW),
        },
        NOW,
    );
    session
}

fn preview_run(effects: &[Effect]) -> &PreviewRun {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunPreview(run) => Some(run),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no RunPreview in {effects:#?}"))
}

const NO_EFFECTS: [Effect; 0] = [];

fn with_preview(mut item: Item, preview: serde_json::Value) -> Item {
    item.preview = match preview {
        serde_json::Value::Object(object) => Some(object),
        _ => None,
    };
    item
}

fn done(session: &mut Session, run: &PreviewRun, result: Result<serde_json::Value, Failure>) {
    session.handle(
        Event::PreviewDone {
            frame: run.frame,
            item: run.item.id.as_str().to_owned(),
            result: result.map(|value| value.as_object().cloned().unwrap()),
        },
        NOW,
    );
}

#[test]
fn list_without_previews_has_no_pane() {
    let (mut session, _) = opened_repos();
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let view = session.view(NOW);
    assert_eq!(view.preview, None);
    assert!(!view.can_preview);
}

#[test]
fn inline_preview_with_details() {
    let mut session = session();
    let effects = session.open_command("repos", "", NOW);
    let run = source_run(&effects).clone();
    let mut items = repos();
    items[0] = with_preview(
        items[0].clone(),
        json!({"markdown": "# valet", "meta": [{"label": "Branch", "value": "main"}]}),
    );
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items,
        },
        NOW,
    );
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let view = session.view(NOW);
    assert!(view.can_preview);
    let Some(PreviewPane::Ready { body, meta, header }) = view.preview else {
        panic!("{:#?}", view.preview);
    };
    assert_eq!(header, None);
    assert_eq!(
        body,
        Some(PreviewBody::Markdown {
            html: "<h1>valet</h1>\n".to_owned()
        })
    );
    assert_eq!(meta.len(), 1);
    assert_eq!(
        (meta[0].label.as_str(), meta[0].value.as_str()),
        ("Branch", "main")
    );
    // Another item of the same list has no preview and no program.
    session.move_selection(1);
    assert_eq!(
        session.view(NOW).preview,
        Some(PreviewPane::Empty {
            message: None,
            meta: Vec::new()
        })
    );
}

#[test]
fn program_fills_the_pane() {
    let mut session = previewing("", repos());
    let effects = session.sync_preview();
    let run = preview_run(&effects).clone();
    assert_eq!(run.delay, PREVIEW_DELAY);
    assert_eq!(run.item.title, "valet");
    assert_eq!(
        run.invocation.argv,
        [
            "/usr/local/bin/readme-preview",
            "https://github.com/plarea/valet"
        ]
    );
    assert_eq!(run.invocation.timeout, Duration::from_secs(3));
    assert_eq!(run.invocation.context.command, "repos");
    assert_eq!(
        session.view(NOW).preview,
        Some(PreviewPane::Loading {
            program: "readme-preview".to_owned()
        })
    );
    // Nothing more to start while it runs.
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    done(
        &mut session,
        &run,
        Ok(json!({"url": "https://github.com/plarea/valet", "message": "unused"})),
    );
    let Some(PreviewPane::Ready { header, body, .. }) = session.view(NOW).preview else {
        panic!("not ready");
    };
    assert_eq!(body, None);
    assert_eq!(header.unwrap().title, "valet");
    assert_eq!(session.sync_preview(), NO_EFFECTS);
}

#[test]
fn inline_preview_wins_over_the_program() {
    let mut items = repos();
    items[0] = with_preview(items[0].clone(), json!({"text": "inline"}));
    let mut session = previewing("", items);
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    assert_eq!(
        session.view(NOW).preview,
        Some(PreviewPane::Ready {
            header: None,
            body: Some(PreviewBody::Text {
                text: "inline".to_owned()
            }),
            meta: Vec::new(),
        })
    );
}

#[test]
fn moving_on_cancels_and_returning_uses_the_cache() {
    let mut session = previewing("", repos());
    let first = preview_run(&session.sync_preview()).clone();
    done(&mut session, &first, Ok(json!({"text": "valet readme"})));
    // Scroll past two items: each new run replaces the previous one.
    session.move_selection(1);
    let second = preview_run(&session.sync_preview()).clone();
    assert_eq!(second.item.title, "valet-cookbook");
    session.move_selection(1);
    let third = preview_run(&session.sync_preview()).clone();
    assert_eq!(third.item.title, "eval-harness");
    // The cancelled item is not cached; the finished one is.
    let frame = session.top();
    assert!(!frame.previews.contains_key(second.item.id.as_str()));
    assert!(frame.previews.contains_key(first.item.id.as_str()));
    // Back to the first item: shown from the cache, the running one stops.
    session.select(0);
    assert_eq!(session.sync_preview(), [Effect::CancelPreview]);
    assert_eq!(
        session.view(NOW).preview,
        Some(PreviewPane::Ready {
            header: None,
            body: Some(PreviewBody::Text {
                text: "valet readme".to_owned()
            }),
            meta: Vec::new(),
        })
    );
}

#[test]
fn failed_preview_and_retry() {
    let mut session = previewing("", repos());
    let run = preview_run(&session.sync_preview()).clone();
    done(
        &mut session,
        &run,
        Err(Failure {
            summary: "readme-preview exited with status 1".to_owned(),
            stderr: "gh: Not Found (HTTP 404)\n".to_owned(),
        }),
    );
    assert_eq!(
        session.view(NOW).preview,
        Some(PreviewPane::Failed {
            title: "Preview failed".to_owned(),
            message: "readme-preview exited with status 1.".to_owned(),
            detail: Some("gh: Not Found (HTTP 404)".to_owned()),
            log: "gh: Not Found (HTTP 404)\n".to_owned(),
            meta: Vec::new(),
        })
    );
    assert_eq!(
        session.preview_log().as_deref(),
        Some("gh: Not Found (HTTP 404)\n")
    );
    // Not retried on its own.
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let again = session.retry();
    assert_eq!(preview_run(&again).item.title, "valet");
}

#[test]
fn bad_output_is_a_failure() {
    let mut session = previewing("", repos());
    let run = preview_run(&session.sync_preview()).clone();
    session.handle(
        Event::PreviewDone {
            frame: run.frame,
            item: run.item.id.as_str().to_owned(),
            result: Err(Failure::new(
                "readme-preview did not print a preview object",
            )),
        },
        NOW,
    );
    assert!(matches!(
        session.view(NOW).preview,
        Some(PreviewPane::Failed { .. })
    ));
}

#[test]
fn toggle_hides_the_pane_and_stops_the_run() {
    let mut session = previewing("", repos());
    preview_run(&session.sync_preview());
    assert_eq!(session.toggle_preview(), [Effect::CancelPreview]);
    let view = session.view(NOW);
    assert_eq!(view.preview, None);
    assert!(view.can_preview);
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let shown = session.toggle_preview();
    assert_eq!(preview_run(&shown).item.title, "valet");
}

#[test]
fn preview_setting_off() {
    let mut session = previewing("[settings]\npreview = false", repos());
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let view = session.view(NOW);
    assert_eq!(view.preview, None);
    assert!(view.can_preview);
}

#[test]
fn root_search_never_previews() {
    let mut session = Session::new(load(&preview_config("")), env(), Frecency::new(), None, NOW);
    assert_eq!(session.sync_preview(), NO_EFFECTS);
    let view = session.view(NOW);
    assert_eq!(view.preview, None);
    assert!(!view.can_preview);
}

#[test]
fn pushed_frames_use_their_commands_program() {
    let mut session = previewing("", repos());
    let run = preview_run(&session.sync_preview()).clone();
    done(&mut session, &run, Ok(json!({"text": "x"})));
    // cmd+p pushes the pull requests list.
    let effects = session.key(&chord("cmd+p"), NOW).unwrap();
    let source = source_run(&effects).clone();
    let mut pr = Item::new(
        ItemId::new("https://github.com/plarea/valet/pull/48").unwrap(),
        "#48",
    );
    pr.data = Some(json!({"url": "https://github.com/plarea/valet/pull/48"}));
    session.handle(
        Event::Items {
            frame: source.frame,
            generation: source.generation,
            items: vec![pr],
        },
        NOW,
    );
    let effects = session.sync_preview();
    let pushed = preview_run(&effects);
    assert_eq!(pushed.frame, source.frame);
    assert_eq!(
        pushed.invocation.argv[1],
        "https://github.com/plarea/valet/pull/48"
    );
}

#[test]
fn closing_stops_the_preview_run() {
    let mut session = previewing("", repos());
    preview_run(&session.sync_preview());
    assert!(session.reset(NOW).contains(&Effect::CancelPreview));
    assert_eq!(session.sync_preview(), NO_EFFECTS);
}

#[tokio::test(flavor = "multi_thread")]
async fn preview_program_runs_through_the_driver() {
    let mut h = harness(
        r#"
[[command]]
id = "s"
name = "S"
source = { exec = ["sh", "-c", "echo '{\"id\":\"a\",\"title\":\"Alpha\"}'"] }
preview = { exec = ["sh", "-c", "cat > /dev/null; echo '{\"text\": \"about {{title}}\"}'"] }
actions = [{ run = "builtin:open" }]
"#,
        None,
    );
    h.open("s").await;
    let effects = h.session.sync_preview();
    h.driver.execute(effects);
    let event = h.events.recv().await.unwrap();
    h.session.handle(event, NOW);
    assert_eq!(
        h.session.view(NOW).preview,
        Some(PreviewPane::Ready {
            header: None,
            body: Some(PreviewBody::Text {
                text: "about Alpha".to_owned()
            }),
            meta: Vec::new(),
        })
    );
}

#[test]
fn reopened_list_with_inline_previews_starts_wide() {
    let mut session = session();
    // Before any items with previews were seen, a loading list is narrow.
    let effects = session.open_command("repos", "", NOW);
    assert!(!session.view(NOW).can_preview);
    let run = source_run(&effects).clone();
    let items = vec![with_preview(repo("valet"), json!({"text": "readme"}))];
    session.handle(
        Event::Items {
            frame: run.frame,
            generation: run.generation,
            items,
        },
        NOW,
    );
    assert!(session.view(NOW).preview.is_some());
    session.reset(NOW);
    // Opened again: the pane is there before the items arrive.
    session.open_command("repos", "", NOW);
    let view = session.view(NOW);
    assert_eq!(view.state, SourceState::Loading);
    assert!(view.can_preview);
    assert_eq!(
        view.preview,
        Some(PreviewPane::Empty {
            message: None,
            meta: Vec::new()
        })
    );
}

fn repository(name: &str) -> serde_json::Value {
    json!({"meta": [{"label": "Repository", "value": format!("plarea/{name}")}]})
}

#[test]
fn item_details_with_a_programs_body() {
    let mut items = repos();
    items[0] = with_preview(items[0].clone(), repository("valet"));
    let mut session = previewing("", items);
    let run = preview_run(&session.sync_preview()).clone();
    done(&mut session, &run, Ok(json!({"markdown": "# valet"})));
    let Some(PreviewPane::Ready { body, meta, .. }) = session.view(NOW).preview else {
        panic!("not ready");
    };
    assert!(matches!(body, Some(PreviewBody::Markdown { .. })));
    assert_eq!(meta[0].value, "plarea/valet");
    // The program's own details replace the item's.
    session.move_selection(1);
    let second = preview_run(&session.sync_preview()).clone();
    done(
        &mut session,
        &second,
        Ok(json!({"text": "x", "meta": [{"label": "Branch", "value": "main"}]})),
    );
    let Some(PreviewPane::Ready { meta, .. }) = session.view(NOW).preview else {
        panic!("not ready");
    };
    assert_eq!(meta[0].label, "Branch");
}

#[test]
fn details_rows_under_a_failure() {
    let mut items = repos();
    items[0] = with_preview(items[0].clone(), repository("eval-harness"));
    let mut session = previewing("", items);
    let run = preview_run(&session.sync_preview()).clone();
    done(
        &mut session,
        &run,
        Err(Failure::new("readme-preview exited with status 1")),
    );
    let Some(PreviewPane::Failed { meta, .. }) = session.view(NOW).preview else {
        panic!("not failed");
    };
    assert_eq!(
        (meta[0].label.as_str(), meta[0].value.as_str()),
        ("Repository", "plarea/eval-harness")
    );
}

#[test]
fn quicklink_default_icons_are_valet_icons() {
    for name in [super::view::SEARCH_ICON, super::view::BOOKMARK_ICON] {
        assert!(crate::item::SYMBOLS.contains(&name), "{name}");
    }
}
