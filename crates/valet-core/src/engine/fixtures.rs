//! The launcher views the frontend is developed and tested against.
//!
//! Each screen is built by driving a real [`Session`] with fixed events and a
//! fixed clock; nothing runs. The views are written to
//! `crates/valet-app/fixtures/views.json`, which `ui/dev.html` shows and the
//! frontend tests render. A test fails when the file is out of date; run
//! `just fixtures` to rewrite it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Value, json};

use super::{Effect, Event, Failure, FrameId, PreviewRun, Session, SourceRun, View};
use crate::cache::Cached;
use crate::config::{self, Config, KeyChord};
use crate::frecency::Frecency;
use crate::item::{Icon, Item, ItemId};
use crate::protocol::Env;

const NOW: u64 = 1_800_000_000;

const CONFIG: &str = r#"
[settings]
apps_in_root = false

[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+;"
source = "builtin:clipboard"
actions = [
    { key = "enter", name = "Paste", run = "builtin:clipboard.paste" },
    { key = "cmd+enter", name = "Copy to clipboard", run = "builtin:clipboard.set" },
]

[[command]]
id = "repos"
name = "Plarea repos"
keyword = "pg"
icon = { symbol = "repo" }
source = { exec = ["plarea-repos"], cache = "1h" }
preview = { exec = ["readme-preview"] }
actions = [
    { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
    { key = "cmd+c", name = "Copy SSH clone URL", run = "builtin:copy", with = "{{data.sshUrl}}" },
    { key = "cmd+p", name = "Pull requests", push = "repo-prs", args = { repo = "plarea/{{title}}" } },
]

[[command]]
id = "tabs"
name = "Browser tabs"
hotkey = "cmd+shift+'"
icon = { symbol = "tabs" }
source = { exec = ["browser-tabs", "list"] }
actions = [{ key = "enter", name = "Switch to tab", exec = ["browser-tabs", "focus", "{{id}}"] }]

[[command]]
id = "shots"
name = "Screenshots"
source = { exec = ["screenshots"] }
actions = [{ key = "enter", name = "Open", run = "builtin:open", with = "{{id}}" }]

[[source]]
id = "repo-prs"
name = "Pull requests"
exec = ["gh", "pr", "list", "-R", "{{args.repo}}"]

[[quicklink]]
keyword = "npm"
name = "npm"
url = "https://www.npmjs.com/search?q={{query}}"
"#;

const REPOS: [(&str, &str); 7] = [
    ("valet", "Keyboard launcher with plain-text config"),
    ("valet-cookbook", "Recipes for Valet sources and actions"),
    ("eval-harness", "Model evaluation scripts"),
    ("intervals", "Scheduling utilities"),
    ("plarea.dev", "Company site"),
    ("design-notes", "Working notes and sketches"),
    ("dotfiles", "Shell and editor config"),
];

/// A named screen.
#[derive(Serialize)]
struct Screen {
    name: &'static str,
    view: View,
}

fn config() -> Arc<Config> {
    let dir = tempfile::TempDir::new().unwrap();
    std::fs::write(dir.path().join("valet.toml"), CONFIG).unwrap();
    Arc::new(config::load(dir.path()).unwrap_or_else(|problems| panic!("{problems:#?}")))
}

fn session() -> Session {
    let env: Env = [("PATH".to_owned(), "/usr/bin:/bin".to_owned())]
        .into_iter()
        .collect();
    let mut session = Session::new(config(), env, Frecency::new(), None, NOW);
    assert_eq!(session.start(), []);
    session
}

fn item(id: &str, title: &str, subtitle: &str, data: Value) -> Item {
    let mut item = Item::new(ItemId::new(id).unwrap(), title);
    item.subtitle = Some(subtitle.to_owned());
    item.data = Some(data);
    item
}

fn repos() -> Vec<Item> {
    REPOS
        .iter()
        .map(|(name, description)| {
            let url = format!("https://github.com/plarea/{name}");
            let mut repo = item(&url, name, description, json!({ "url": url }));
            repo.icon = Some(Icon::Symbol("repo".to_owned()));
            repo
        })
        .collect()
}

fn source_run(effects: &[Effect]) -> SourceRun {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunSource(run) => Some(run.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no RunSource in {effects:#?}"))
}

fn preview_run(effects: &[Effect]) -> PreviewRun {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::RunPreview(run) => Some(run.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no RunPreview in {effects:#?}"))
}

/// Delivers `items` to the run and finishes it.
fn load(session: &mut Session, run: &SourceRun, items: Vec<Item>) {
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
}

/// Opens command `id` and loads `items` into it.
fn opened(id: &str, items: Vec<Item>) -> Session {
    let mut session = session();
    let run = source_run(&session.open_command(id, "", NOW));
    load(&mut session, &run, items);
    session
}

/// Opens `repos`, selects row `index` and finishes its preview with `result`.
fn previewed(index: usize, items: Vec<Item>, result: Option<Result<Value, Failure>>) -> View {
    let mut session = opened("repos", items);
    session.select(index);
    let run = preview_run(&session.sync_preview());
    if let Some(result) = result {
        finish_preview(&mut session, run.frame, &run.item, result);
    }
    session.view(NOW)
}

fn finish_preview(
    session: &mut Session,
    frame: FrameId,
    item: &Item,
    result: Result<Value, Failure>,
) {
    session.handle(
        Event::PreviewDone {
            frame,
            item: item.id.as_str().to_owned(),
            result: result.map(|value| value.as_object().cloned().unwrap()),
        },
        NOW,
    );
}

fn meta(pairs: &[(&str, &str)]) -> Value {
    pairs
        .iter()
        .map(|(label, value)| json!({ "label": label, "value": value }))
        .collect()
}

fn root() -> View {
    session().view(NOW)
}

fn typing() -> View {
    let mut session = session();
    session.set_query("re", NOW);
    session.view(NOW)
}

fn results() -> View {
    let mut session = opened("repos", repos());
    session.toggle_preview();
    session.view(NOW)
}

fn actions() -> View {
    let mut session = opened("repos", repos());
    session.toggle_preview();
    session.toggle_palette();
    session.view(NOW)
}

fn pull_requests() -> View {
    let mut session = opened("repos", repos());
    session.toggle_preview();
    let chord: KeyChord = "cmd+p".parse().unwrap();
    let run = source_run(&session.key(&chord, NOW).unwrap());
    let prs = [
        (42, "Details pane", "tyler"),
        (41, "Root search by use", "tyler"),
        (38, "Clipboard history pins", "sam"),
    ]
    .into_iter()
    .map(|(number, title, author)| {
        let url = format!("https://github.com/plarea/valet/pull/{number}");
        item(
            &url,
            &format!("#{number} {title}"),
            author,
            json!({ "url": url }),
        )
    })
    .collect();
    load(&mut session, &run, prs);
    session.view(NOW)
}

fn error() -> View {
    let mut session = session();
    let run = source_run(&session.open_command("repos", "", NOW));
    session.toggle_preview();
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
    session.handle(
        Event::SourceDone {
            frame: run.frame,
            generation: run.generation,
            result: Err(Failure {
                summary: "plarea-repos exited with status 1".to_owned(),
                stderr: "To get started with GitHub CLI, please run:  gh auth login\n".to_owned(),
            }),
        },
        NOW,
    );
    session.view(NOW)
}

fn split_markdown() -> View {
    let readme = concat!(
        "# valet\n\nA keyboard launcher whose configuration is plain text.\n\n",
        "## Install\n\n```sh\nbrew install --cask plarea/tap/valet\n```\n\n",
        "- Sources print items\n- Actions run on the selection\n",
    );
    previewed(
        0,
        repos(),
        Some(Ok(json!({
            "markdown": readme,
            "meta": meta(&[("Repository", "plarea/valet"), ("Branch", "main"), ("Language", "Rust")]),
        }))),
    )
}

fn split_loading() -> View {
    previewed(1, repos(), None)
}

fn split_empty() -> View {
    previewed(
        3,
        repos(),
        Some(Ok(json!({
            "message": "intervals has no README.",
            "meta": meta(&[("Repository", "plarea/intervals"), ("Branch", "main")]),
        }))),
    )
}

fn split_error() -> View {
    let mut items = repos();
    items[2].preview = json!({ "meta": meta(&[("Repository", "plarea/eval-harness")]) })
        .as_object()
        .cloned();
    previewed(
        2,
        items,
        Some(Err(Failure {
            summary: "readme-preview exited with status 1".to_owned(),
            stderr: "gh: Not Found (HTTP 404)\n".to_owned(),
        })),
    )
}

fn split_tab() -> View {
    let tabs = [
        (
            "1",
            "Valet — design canvas",
            "claude.ai",
            "https://claude.ai/code/artifact/valet",
        ),
        (
            "2",
            "plarea/valet: Keyboard launcher",
            "github.com",
            "https://github.com/plarea/valet",
        ),
        (
            "3",
            "Tauri 2 — Window customization",
            "v2.tauri.app",
            "https://v2.tauri.app/learn/window-customization/",
        ),
    ];
    let count = tabs.len().to_string();
    let items = tabs
        .iter()
        .map(|(id, title, host, url)| {
            let mut tab = item(id, title, host, json!({ "url": url }));
            tab.icon = Some(Icon::Symbol("globe".to_owned()));
            tab.preview = json!({
                "url": url,
                "meta": meta(&[("Browser", "Brave Browser"), ("Window", "Window 1 of 2"), ("Tab", &format!("{id} of {count}"))]),
            })
            .as_object()
            .cloned();
            tab
        })
        .collect();
    let mut session = opened("tabs", items);
    session.select(1);
    session.view(NOW)
}

fn split_image() -> View {
    let items = [(
        "1",
        "Screenshot 2026-12-14 at 09.41.png",
        "1440 × 900 · 412 KB",
    )]
    .iter()
    .map(|(id, title, subtitle)| {
        let path = format!("/Users/ada/Desktop/{title}");
        let mut shot = item(id, title, subtitle, json!({ "path": path }));
        shot.icon = Some(Icon::Symbol("file".to_owned()));
        shot.preview = json!({
            "image": path,
            "meta": meta(&[("Dimensions", "1440 × 900"), ("Size", "412 KB")]),
        })
        .as_object()
        .cloned();
        shot
    })
    .collect();
    opened("shots", items).view(NOW)
}

/// Highlights after a character outside the Basic Multilingual Plane, so
/// the frontend's tests check that both sides count positions in code points.
fn highlights() -> View {
    let items = [
        ("1", "🎉 Café notes", "Party planning"),
        ("2", "Notes", "Inbox"),
    ]
    .iter()
    .map(|(id, title, subtitle)| item(id, title, subtitle, json!({})))
    .collect();
    let mut session = opened("shots", items);
    session.set_query("no", NOW);
    session.view(NOW)
}

fn screens() -> Vec<Screen> {
    vec![
        Screen {
            name: "root",
            view: root(),
        },
        Screen {
            name: "typing",
            view: typing(),
        },
        Screen {
            name: "results",
            view: results(),
        },
        Screen {
            name: "actions",
            view: actions(),
        },
        Screen {
            name: "pullRequests",
            view: pull_requests(),
        },
        Screen {
            name: "error",
            view: error(),
        },
        Screen {
            name: "splitImage",
            view: split_image(),
        },
        Screen {
            name: "splitMarkdown",
            view: split_markdown(),
        },
        Screen {
            name: "splitTab",
            view: split_tab(),
        },
        Screen {
            name: "splitLoading",
            view: split_loading(),
        },
        Screen {
            name: "splitEmpty",
            view: split_empty(),
        },
        Screen {
            name: "splitError",
            view: split_error(),
        },
        Screen {
            name: "highlights",
            view: highlights(),
        },
    ]
}

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../valet-app/fixtures/views.json")
}

#[test]
fn views_fixture_is_up_to_date() {
    let mut generated = serde_json::to_string_pretty(&screens()).unwrap();
    generated.push('\n');
    let path = fixture_path();
    if std::env::var_os("VALET_UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &generated).unwrap();
        return;
    }
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        current == generated,
        "{} is out of date; run `just fixtures`",
        path.display()
    );
}
