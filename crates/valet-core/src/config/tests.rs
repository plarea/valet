//! Scenario tests for the `configuration` spec.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use serde_json::json;
use tempfile::TempDir;

use super::*;

/// A config directory with the given files (relative path, content).
fn dir(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for (path, content) in files {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    dir
}

fn load_ok(files: &[(&str, &str)]) -> Config {
    let dir = dir(files);
    load(dir.path()).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

fn problems(files: &[(&str, &str)]) -> Vec<Problem> {
    let dir = dir(files);
    let problems = load(dir.path()).expect_err("expected problems");
    // Report paths relative to the directory, for stable assertions.
    problems
        .into_iter()
        .map(|mut problem| {
            problem.file = problem.file.strip_prefix(dir.path()).unwrap().to_path_buf();
            problem
        })
        .collect()
}

fn one_problem(files: &[(&str, &str)]) -> Problem {
    let mut all = problems(files);
    assert_eq!(all.len(), 1, "{all:#?}");
    all.remove(0)
}

const CLIPBOARD: &str = r#"
[[command]]
id = "clipboard"
name = "Clipboard history"
source = "builtin:clipboard"
actions = [{ run = "builtin:clipboard.set" }]
"#;

#[test]
fn default_location_on_macos() {
    assert_eq!(
        config_dir_from(None, Some(OsStr::new("/Users/ada"))).unwrap(),
        Path::new("/Users/ada/.config/valet")
    );
    assert_eq!(
        config_dir_from(Some(OsStr::new("relative")), Some(OsStr::new("/Users/ada"))).unwrap(),
        Path::new("/Users/ada/.config/valet")
    );
    assert_eq!(config_dir_from(None, None), None);
}

#[test]
fn data_and_cache_dirs() {
    let home = Some(OsStr::new("/Users/ada"));
    assert_eq!(
        data_dir_from(None, home).unwrap(),
        Path::new("/Users/ada/.local/share/valet")
    );
    assert_eq!(
        cache_dir_from(Some(OsStr::new("/c")), home).unwrap(),
        Path::new("/c/valet")
    );
}

#[test]
fn xdg_override() {
    assert_eq!(
        config_dir_from(Some(OsStr::new("/tmp/cfg")), Some(OsStr::new("/Users/ada"))).unwrap(),
        Path::new("/tmp/cfg/valet")
    );
}

#[test]
fn first_run() {
    let missing = TempDir::new().unwrap().path().join("nope");
    let config = load(&missing).unwrap();
    assert_eq!(config.commands, []);
    assert_eq!(config.hotkey.to_string(), "alt+space");
    assert_eq!(config.files, Vec::<std::path::PathBuf>::new());
}

#[test]
fn commands_dir_without_main_file() {
    let config = load_ok(&[("commands/clip.toml", CLIPBOARD)]);
    assert_eq!(config.commands.len(), 1);
}

#[test]
fn merged_command() {
    let config = load_ok(&[
        ("valet.toml", CLIPBOARD),
        (
            "commands/repos.toml",
            r#"
[[command]]
id = "repos"
name = "Plarea repos"
source = { exec = ["plarea-repos"], cache = "1h" }
actions = [{ run = "builtin:open", with = "{{data.url}}" }]
"#,
        ),
        ("commands/notes.txt", "ignored"),
    ]);
    let ids: Vec<_> = config.commands.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["clipboard", "repos"]);
    assert_eq!(config.files.len(), 2);
    let Some(Source::Exec(source)) = &config.commands[1].source else {
        panic!("expected an exec source");
    };
    assert_eq!(source.cache, Some(std::time::Duration::from_secs(3600)));
}

#[test]
fn settings_in_a_command_file() {
    let problem = one_problem(&[(
        "commands/repos.toml",
        "\n[settings]\nhotkey = \"alt+space\"\n",
    )]);
    assert_eq!(problem.file, Path::new("commands/repos.toml"));
    assert_eq!(problem.line, Some(2));
    assert!(problem.message.contains("only allowed in valet.toml"));
}

#[test]
fn custom_hotkey() {
    let config = load_ok(&[("valet.toml", "[settings]\nhotkey = \"cmd+shift+space\"\n")]);
    assert_eq!(config.hotkey.to_string(), "cmd+shift+space");
}

#[test]
fn path_as_an_array() {
    let config = load_ok(&[(
        "valet.toml",
        "[env]\nPATH = [\"~/.local/bin\", \"$PATH\"]\nGH_HOST = \"github.com\"\n",
    )]);
    assert_eq!(config.env["PATH"], "~/.local/bin:$PATH");
    assert_eq!(config.env["GH_HOST"], "github.com");
}

#[test]
fn unknown_field() {
    let problem = one_problem(&[(
        "valet.toml",
        "[[command]]\nid = \"a\"\nname = \"A\"\nhotky = \"cmd+a\"\nsource = \"builtin:apps\"\nactions = [{ run = \"builtin:open\" }]\n",
    )]);
    assert_eq!(problem.line, Some(4));
    assert!(
        problem.message.contains("unknown field `hotky`"),
        "{}",
        problem.message
    );
    assert_eq!(problem.hint.as_deref(), Some("did you mean `hotkey`?"));
}

#[test]
fn duplicate_command_id() {
    let problem = one_problem(&[
        (
            "valet.toml",
            &format!(
                "\n{}",
                CLIPBOARD.replace("clipboard\"\nname", "repos\"\nname")
            ),
        ),
        (
            "commands/a.toml",
            &CLIPBOARD.replace("clipboard\"\nname", "repos\"\nname"),
        ),
    ]);
    assert_eq!(problem.file, Path::new("commands/a.toml"));
    assert!(
        problem
            .message
            .starts_with("duplicate command id `repos`; first defined at ")
    );
    assert!(
        problem.message.ends_with("valet.toml:4"),
        "{}",
        problem.message
    );
}

#[test]
fn invalid_id() {
    let problem = one_problem(&[(
        "valet.toml",
        &CLIPBOARD.replace("\"clipboard\"\nname", "\"My Repos\"\nname"),
    )]);
    assert_eq!(problem.message, "invalid command id `My Repos`");
    assert!(
        problem
            .hint
            .unwrap()
            .contains("lowercase letters, digits, `-`, `_` and `.`")
    );
}

#[test]
fn unknown_built_in_source() {
    let problem = one_problem(&[(
        "valet.toml",
        &CLIPBOARD.replace("builtin:clipboard\"", "builtin:clipbaord\""),
    )]);
    assert_eq!(
        problem.message,
        "unknown built-in source `builtin:clipbaord`"
    );
    assert_eq!(
        problem.hint.as_deref(),
        Some("did you mean `builtin:clipboard`?")
    );
    assert_eq!(problem.line, Some(5));
}

const REPO_PRS: &str = r##"
[[source]]
id = "repo-prs"
name = "Pull requests"
exec = ["gh", "pr", "list", "-R", "{{args.repo}}", "--json", "number,title,url"]
item = { id = "{{url}}", title = "#{{number}} {{title}}" }
"##;

#[test]
fn reference_to_a_reusable_source() {
    let config = load_ok(&[(
        "valet.toml",
        &format!(
            "{REPO_PRS}\n[[command]]\nid = \"prs\"\nname = \"PRs\"\nsource = \"repo-prs\"\nactions = [{{ run = \"builtin:open\" }}]\n"
        ),
    )]);
    let Some(Source::Exec(source)) = &config.commands[0].source else {
        panic!("expected exec");
    };
    assert_eq!(source.id.as_deref(), Some("repo-prs"));
    assert_eq!(
        source.item.as_ref().unwrap().title.as_str(),
        "#{{number}} {{title}}"
    );
    assert!(config.sources.contains_key("repo-prs"));
}

#[test]
fn unknown_source_id() {
    let problem = one_problem(&[(
        "valet.toml",
        &format!(
            "{REPO_PRS}\n[[command]]\nid = \"prs\"\nname = \"PRs\"\nsource = \"repo-pr\"\nactions = [{{ run = \"builtin:open\" }}]\n"
        ),
    )]);
    assert!(problem.message.starts_with("unknown source `repo-pr`"));
    assert_eq!(problem.hint.as_deref(), Some("did you mean `repo-prs`?"));
}

#[test]
fn builtin_name_without_prefix() {
    let problem = one_problem(&[(
        "valet.toml",
        &CLIPBOARD.replace("\"builtin:clipboard\"", "\"clipboard\""),
    )]);
    assert_eq!(
        problem.hint.as_deref(),
        Some("did you mean `builtin:clipboard`?")
    );
}

fn command_with_actions(actions: &str) -> String {
    format!(
        "[[command]]\nid = \"a\"\nname = \"A\"\nsource = \"builtin:apps\"\nactions = [\n{actions}\n]\n"
    )
}

#[test]
fn two_kinds_in_one_action() {
    let problem = one_problem(&[(
        "valet.toml",
        &command_with_actions(r#"{ run = "builtin:open", exec = ["x"] },"#),
    )]);
    assert_eq!(
        problem.message,
        "an action must have exactly one of `run`, `exec` or `push`"
    );
    assert_eq!(problem.line, Some(6));
}

#[test]
fn misspelled_built_in_action() {
    let problem = one_problem(&[(
        "valet.toml",
        &command_with_actions(r#"{ run = "builtin:brower.open" },"#),
    )]);
    assert_eq!(
        problem.message,
        "unknown built-in action `builtin:brower.open`"
    );
    // "brower.open" is more than two edits from any built-in, so the hint lists them.
    assert!(
        problem
            .hint
            .unwrap()
            .starts_with("built-in actions: `builtin:open`")
    );
    let problem = one_problem(&[(
        "valet.toml",
        &command_with_actions(r#"{ run = "builtin:opne" },"#),
    )]);
    assert_eq!(
        problem.hint.as_deref(),
        Some("did you mean `builtin:open`?")
    );
}

#[test]
fn default_enter_key() {
    let config = load_ok(&[(
        "valet.toml",
        &command_with_actions(
            r#"{ key = "cmd+c", run = "builtin:copy" },
                { exec = ["share"] },"#,
        ),
    )]);
    let actions = &config.commands[0].actions;
    let keys: Vec<String> = actions[0].keys.iter().map(ToString::to_string).collect();
    assert_eq!(keys, ["cmd+c", "enter"]);
    assert_eq!(actions[1].keys, []);
    assert_eq!(actions[0].name, "Copy");
    assert_eq!(actions[1].name, "Run share");
}

#[test]
fn explicit_enter_is_kept() {
    let config = load_ok(&[(
        "valet.toml",
        &command_with_actions(
            r#"{ run = "builtin:copy" },
                { key = "enter", run = "builtin:open", name = "Open it" },"#,
        ),
    )]);
    let actions = &config.commands[0].actions;
    assert_eq!(actions[0].keys, []);
    assert_eq!(actions[1].keys, [KeyChord::enter()]);
    assert_eq!(actions[1].name, "Open it");
}

#[test]
fn duplicate_key() {
    let problem = one_problem(&[(
        "valet.toml",
        &command_with_actions(
            r#"{ key = "cmd+c", run = "builtin:copy" },
                { key = "Cmd+C", run = "builtin:open" },"#,
        ),
    )]);
    assert_eq!(
        problem.message,
        "key `cmd+c` is used by another action of this command"
    );
}

#[test]
fn push_action() {
    let config = load_ok(&[(
        "valet.toml",
        &format!(
            "{REPO_PRS}\n{}",
            command_with_actions(
                r#"{ key = "cmd+p", push = "repo-prs", args = { repo = "plarea/{{title}}" } },"#
            )
        ),
    )]);
    let action = &config.commands[0].actions[0];
    assert_eq!(action.name, "Pull requests");
    let ActionKind::Push { source, args } = &action.kind else {
        panic!("expected push");
    };
    assert!(matches!(source, Source::Exec(exec) if exec.id.as_deref() == Some("repo-prs")));
    assert_eq!(args["repo"].as_str(), "plarea/{{title}}");
}

#[test]
fn malformed_template() {
    let problem = one_problem(&[(
        "valet.toml",
        "[[command]]\nid = \"a\"\nname = \"A\"\nsource = { exec = [\"open\", \"{{data.url\"] }\nactions = [{ run = \"builtin:open\" }]\n",
    )]);
    assert_eq!(problem.line, Some(4));
    assert!(
        problem.message.contains("unclosed placeholder"),
        "{}",
        problem.message
    );
}

#[test]
fn invalid_key_chord() {
    let problem = one_problem(&[(
        "valet.toml",
        &command_with_actions(r#"{ key = "cmd+shift", run = "builtin:copy" },"#),
    )]);
    assert!(
        problem.message.contains("has no key"),
        "{}",
        problem.message
    );
    assert_eq!(problem.line, Some(6));
}

#[test]
fn several_problems() {
    let all = problems(&[(
        "valet.toml",
        &format!(
            "{}\n{}",
            CLIPBOARD.replace("builtin:clipboard\"", "builtin:nope\""),
            command_with_actions(
                r#"{ key = "cmd+c", run = "builtin:copy" },
                    { key = "cmd+c", run = "builtin:open" },"#
            )
        ),
    )]);
    assert_eq!(all.len(), 2, "{all:#?}");
    assert!(all[0].message.contains("builtin:nope"));
    assert!(all[1].message.contains("key `cmd+c`"));
    assert!(all.iter().all(|problem| problem.line.is_some()));
}

#[test]
fn command_without_actions() {
    let problem = one_problem(&[(
        "valet.toml",
        "[[command]]\nid = \"a\"\nname = \"A\"\nsource = { exec = [\"x\"] }\n",
    )]);
    assert_eq!(problem.message, "command `a` has no actions");
}

#[test]
fn problem_display() {
    let problem = Problem {
        file: "/c/valet.toml".into(),
        line: Some(7),
        column: Some(10),
        message: "boom".into(),
        hint: None,
    };
    assert_eq!(problem.to_string(), "/c/valet.toml:7:10: error: boom");
}

#[test]
fn schema_covers_commands() {
    let schema = schema();
    let properties = &schema["properties"];
    for key in ["settings", "env", "command", "source"] {
        assert!(properties.get(key).is_some(), "missing {key}");
    }
    let command = &schema["$defs"]["CommandDef"]["properties"];
    for key in ["id", "name", "source", "actions"] {
        assert!(command.get(key).is_some(), "missing command.{key}");
        assert!(
            command[key].get("description").is_some(),
            "no description for command.{key}"
        );
    }
    assert_eq!(schema["title"], json!("Valet configuration"));
}

#[test]
fn programs_lists_literal_programs() {
    let config = load_ok(&[(
        "valet.toml",
        &format!(
            "{REPO_PRS}\n{}",
            command_with_actions(
                r#"{ exec = ["share", "{{id}}"] },
                    { exec = ["{{data.tool}}"] },
                    { push = "repo-prs" },"#
            )
        ),
    )]);
    let programs = config.programs();
    let programs: Vec<(&str, &str)> = programs
        .iter()
        .map(|(program, used_by)| (program.as_str(), used_by.as_str()))
        .collect();
    assert_eq!(
        programs,
        [("gh", "source repo-prs"), ("share", "command a")]
    );
}

#[test]
fn builtin_source_default_actions() {
    let config = load_ok(&[(
        "valet.toml",
        r#"
[[command]]
id = "apps"
name = "Apps"
source = "builtin:apps"
"#,
    )]);
    let actions = &config.commands[0].actions;
    let names: Vec<&str> = actions.iter().map(|action| action.name.as_str()).collect();
    assert_eq!(names, ["Open", "Reveal in Finder", "Quit"]);
    assert_eq!(actions[0].keys, [KeyChord::enter()]);
    assert_eq!(
        actions[1].keys,
        ["cmd+shift+f".parse::<KeyChord>().unwrap()]
    );
    assert_eq!(actions[2].keys, []);
}

#[test]
fn clipboard_defaults_and_setting() {
    let config = load_ok(&[(
        "valet.toml",
        r#"
[settings]
clipboard_history = 0

[[command]]
id = "clipboard"
name = "Clipboard"
source = "builtin:clipboard"
"#,
    )]);
    assert_eq!(config.clipboard_history, 0);
    let actions = &config.commands[0].actions;
    let names: Vec<&str> = actions.iter().map(|action| action.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Copy to clipboard",
            "Paste",
            "Pin",
            "Delete from history",
            "Clear last 5 minutes",
            "Clear last 15 minutes",
            "Clear all history"
        ]
    );
    assert_eq!(actions[4].keys, []);
    assert_eq!(
        actions[3].keys,
        ["ctrl+backspace".parse::<KeyChord>().unwrap()]
    );
    assert_eq!(
        load_ok(&[("valet.toml", "")]).clipboard_history,
        crate::config::DEFAULT_CLIPBOARD_HISTORY
    );
}

#[test]
fn retired_browser_tabs_point_to_the_plugin() {
    let problems = problems(&[(
        "valet.toml",
        r#"
[[command]]
id = "tabs"
name = "Tabs"
source = "builtin:browser-tabs"

[[command]]
id = "close"
name = "Close"
source = { exec = ["true"] }
actions = [{ run = "builtin:tab.close" }]
"#,
    )]);
    let messages: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "built-in source `builtin:browser-tabs` was removed",
            "built-in action `builtin:tab.close` was removed",
        ]
    );
    assert!(
        problems
            .iter()
            .all(|p| p.hint.as_deref().unwrap().contains("`browser-tabs` plugin"))
    );
}

#[test]
fn quicklinks_load_and_encode() {
    let config = load_ok(&[(
        "valet.toml",
        r#"
[[quicklink]]
keyword = "npm"
name = "npm"
url = "https://www.npmjs.com/search?q={{query}}"
hotkey = "ctrl+alt+n"

[[quicklink]]
keyword = "cal"
name = "Calendar"
url = "https://calendar.google.com"
"#,
    )]);
    let npm = &config.quicklinks[0];
    assert!(npm.takes_query());
    assert_eq!(npm.url_for("react"), "https://www.npmjs.com/search?q=react");
    assert_eq!(
        npm.url_for("a b&c/é"),
        "https://www.npmjs.com/search?q=a%20b%26c%2F%C3%A9"
    );
    assert_eq!(npm.hotkey, Some("ctrl+alt+n".parse().unwrap()));
    assert!(!config.quicklinks[1].takes_query());
}

#[test]
fn quicklink_problems() {
    let problems = problems(&[(
        "valet.toml",
        r#"
[[command]]
id = "repos"
name = "Repos"
keyword = "gh"
hotkey = "ctrl+alt+g"
source = { exec = ["x"] }
actions = [{ run = "builtin:open" }]

[[quicklink]]
keyword = "gh"
name = "GitHub"
url = "https://github.com/search?q={{query}}"
hotkey = "ctrl+alt+g"

[[quicklink]]
keyword = "two words"
name = "Bad"
url = "https://example.com/{{title}}"
"#,
    )]);
    let messages: Vec<&str> = problems
        .iter()
        .map(|problem| problem.message.as_str())
        .collect();
    assert_eq!(messages.len(), 4, "{messages:#?}");
    assert!(messages[0].starts_with("keyword `gh` is already used at"));
    assert!(messages[1].starts_with("hotkey `ctrl+alt+g` is already used at"));
    assert_eq!(
        messages[2],
        "quicklink keyword `two words` must be one word"
    );
    assert_eq!(
        messages[3],
        "quicklink url may only use {{query}}, not {{title}}"
    );
}

#[test]
fn launch_at_login_setting() {
    assert!(load_ok(&[("valet.toml", "")]).launch_at_login);
    let config = load_ok(&[("valet.toml", "[settings]\nlaunch_at_login = false\n")]);
    assert!(!config.launch_at_login);
}

#[test]
fn escape_setting() {
    use crate::config::EscapeMode;
    assert_eq!(load_ok(&[("valet.toml", "")]).escape, EscapeMode::Back);
    let config = load_ok(&[("valet.toml", "[settings]\nescape = \"close\"\n")]);
    assert_eq!(config.escape, EscapeMode::Close);
    let problem = one_problem(&[("valet.toml", "[settings]\nescape = \"exit\"\n")]);
    assert_eq!(problem.line, Some(2), "{problem:?}");
}

#[test]
fn root_order_setting() {
    use crate::config::RootOrder;
    assert_eq!(load_ok(&[("valet.toml", "")]).root_order, RootOrder::Use);
    let config = load_ok(&[("valet.toml", "[settings]\nroot_order = \"kind\"\n")]);
    assert_eq!(config.root_order, RootOrder::Kind);
    let problem = one_problem(&[("valet.toml", "[settings]\nroot_order = \"alpha\"\n")]);
    assert_eq!(problem.line, Some(2), "{problem:?}");
    assert!(
        problem.message.contains("use") && problem.message.contains("kind"),
        "{problem:?}"
    );
}

#[test]
fn action_commands() {
    let config = load_ok(&[(
        "valet.toml",
        r#"
[[command]]
id = "clear-5m"
name = "Clear clipboard: last 5 minutes"
hotkey = "ctrl+alt+c"
action = { run = "builtin:clipboard.clear", with = "5m" }
"#,
    )]);
    let command = &config.commands[0];
    assert_eq!(command.source, None);
    let action = command.direct_action().unwrap();
    assert_eq!(action.name, "Clear clipboard: last 5 minutes");
    assert_eq!(action.keys, [KeyChord::enter()]);

    let problems = problems(&[(
        "valet.toml",
        r#"
[[command]]
id = "both"
name = "Both"
source = "builtin:apps"
action = { run = "builtin:open" }

[[command]]
id = "neither"
name = "Neither"

[[command]]
id = "keyed"
name = "Keyed"
keyword = "k"
action = { push = "builtin:apps" }
"#,
    )]);
    let messages: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "command `both` needs exactly one of `source` and `action`",
            "command `neither` needs exactly one of `source` and `action`",
            "action command `keyed` cannot have a keyword",
            "action command `keyed` cannot push a list",
        ]
    );
}

#[test]
fn preview_setting_and_programs() {
    assert!(load_ok(&[("valet.toml", "")]).preview);
    assert!(!load_ok(&[("valet.toml", "[settings]\npreview = false\n")]).preview);
    let config = load_ok(&[(
        "valet.toml",
        r#"
[[command]]
id = "repos"
name = "Repos"
source = { exec = ["repos"] }
preview = { exec = ["repo-readme", "{{data.url}}"], timeout = "5s" }
actions = [{ run = "builtin:open" }]
"#,
    )]);
    let preview = config.commands[0].preview.as_ref().unwrap();
    assert_eq!(preview.argv[0].as_str(), "repo-readme");
    assert_eq!(preview.timeout, Some(Duration::from_secs(5)));
    assert!(
        config
            .programs()
            .contains(&("repo-readme".to_owned(), "command repos".to_owned()))
    );
}

#[test]
fn preview_needs_a_source_and_a_program() {
    let problem = one_problem(&[(
        "valet.toml",
        r#"
[[command]]
id = "clear"
name = "Clear"
action = { run = "builtin:clipboard.clear" }
preview = { exec = ["x"] }
"#,
    )]);
    assert!(problem.message.contains("no `source`"), "{problem:?}");
    let problem = one_problem(&[(
        "valet.toml",
        r#"
[[command]]
id = "repos"
name = "Repos"
source = { exec = ["repos"] }
preview = { exec = [] }
actions = [{ run = "builtin:open" }]
"#,
    )]);
    assert!(problem.message.contains("`exec`"), "{problem:?}");
    let problem = one_problem(&[(
        "valet.toml",
        r#"
[[command]]
id = "repos"
name = "Repos"
source = { exec = ["repos"] }
preview = { run = "x" }
actions = [{ run = "builtin:open" }]
"#,
    )]);
    assert_eq!(problem.line, Some(6), "{problem:?}");
}

#[test]
fn icon_names() {
    let config = load_ok(&[(
        "valet.toml",
        "[[quicklink]]\nkeyword = \"npm\"\nname = \"npm\"\nurl = \"https://npmjs.com\"\nicon = { symbol = \"search\" }\n",
    )]);
    assert_eq!(
        config.quicklinks[0].icon,
        Some(crate::item::Icon::Symbol("search".to_owned()))
    );
    let problem = one_problem(&[(
        "valet.toml",
        r#"
[[command]]
id = "files"
name = "Files"
icon = { symbol = "folders" }
action = { run = "builtin:open", with = "~" }
"#,
    )]);
    assert_eq!(problem.message, "unknown icon `folders`");
    assert_eq!(problem.line, Some(5), "{problem:?}");
    assert_eq!(problem.hint.as_deref(), Some("did you mean `folder`?"));
    let problem = one_problem(&[(
        "valet.toml",
        "[[quicklink]]\nkeyword = \"c\"\nname = \"C\"\nurl = \"https://c.test\"\nicon = { symbol = \"doc.on.clipboard\" }\n",
    )]);
    assert_eq!(problem.message, "unknown icon `doc.on.clipboard`");
}
