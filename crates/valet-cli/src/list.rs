//! `valet list`: commands, sources, actions and quicklinks.

use std::fmt::Write as _;
use std::path::Path;

use clap::ValueEnum;
use serde_json::{Value, json};
use valet_core::builtins::{self, Kind};
use valet_core::config::{self, ActionKind, Config, Source};

use crate::validate::print_problems;

/// What to list.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum What {
    /// Configured commands.
    Commands,
    /// Built-in and configured sources.
    Sources,
    /// Built-in actions and each command's actions.
    Actions,
    /// Quicklinks (keyword searches and bookmarks).
    Quicklinks,
}

/// Lists `what`; returns whether the config loaded.
pub fn run(dir: &Path, what: What, as_json: bool) -> bool {
    let config = match config::load(dir) {
        Ok(config) => config,
        Err(problems) => {
            print_problems(&problems);
            return false;
        }
    };
    let entries = match what {
        What::Commands => commands(&config),
        What::Sources => sources(&config),
        What::Actions => actions(&config),
        What::Quicklinks => quicklinks(&config),
    };
    if as_json {
        println!("{}", Value::Array(entries));
    } else {
        for entry in &entries {
            println!("{}", line(entry));
        }
    }
    true
}

fn source_label(source: &Source) -> String {
    match source {
        Source::Builtin(name) => format!("{}{name}", builtins::PREFIX),
        Source::Exec(exec) => exec.id.clone().unwrap_or_else(|| {
            let argv: Vec<&str> = exec
                .argv
                .iter()
                .map(valet_core::template::Template::as_str)
                .collect();
            format!("exec {}", argv.join(" "))
        }),
    }
}

fn action_kind_label(kind: &ActionKind) -> String {
    match kind {
        ActionKind::Builtin { name, .. } => format!("{}{name}", builtins::PREFIX),
        ActionKind::Exec { argv, .. } => {
            let argv: Vec<&str> = argv
                .iter()
                .map(valet_core::template::Template::as_str)
                .collect();
            format!("exec {}", argv.join(" "))
        }
        ActionKind::Push { .. } => "push".to_owned(),
    }
}

fn commands(config: &Config) -> Vec<Value> {
    config
        .commands
        .iter()
        .map(|command| {
            json!({
                "id": command.id,
                "name": command.name,
                "keyword": command.keyword,
                "hotkey": command.hotkey.as_ref().map(ToString::to_string),
                "source": command.source.as_ref().map_or_else(
                    || {
                        command.direct_action().map_or_else(String::new, |action| {
                            format!("action {}", action_kind_label(&action.kind))
                        })
                    },
                    source_label,
                ),
            })
        })
        .collect()
}

fn quicklinks(config: &Config) -> Vec<Value> {
    config
        .quicklinks
        .iter()
        .map(|link| {
            json!({
                "keyword": link.keyword,
                "name": link.name,
                "url": link.url.as_str(),
                "hotkey": link.hotkey.as_ref().map(ToString::to_string),
            })
        })
        .collect()
}

fn sources(config: &Config) -> Vec<Value> {
    let builtin = builtins::CATALOG
        .iter()
        .filter(|b| b.kind == Kind::Source)
        .map(|b| {
            json!({
                "id": format!("{}{}", builtins::PREFIX, b.name),
                "name": b.title,
                "description": b.description,
            })
        });
    let configured = config.sources.values().map(|source| {
        let argv: Vec<&str> = source
            .argv
            .iter()
            .map(valet_core::template::Template::as_str)
            .collect();
        json!({
            "id": source.id,
            "name": source.name,
            "description": format!("exec {}", argv.join(" ")),
        })
    });
    builtin.chain(configured).collect()
}

fn actions(config: &Config) -> Vec<Value> {
    let builtin = builtins::CATALOG
        .iter()
        .filter(|b| b.kind == Kind::Action)
        .map(|b| {
            json!({
                "id": format!("{}{}", builtins::PREFIX, b.name),
                "name": b.title,
                "description": b.description,
            })
        });
    let configured = config.commands.iter().flat_map(|command| {
        command.actions.iter().map(|action| {
            let runs = match &action.kind {
                ActionKind::Builtin { name, .. } => format!("{}{name}", builtins::PREFIX),
                ActionKind::Exec { argv, .. } => {
                    let argv: Vec<&str> = argv
                        .iter()
                        .map(valet_core::template::Template::as_str)
                        .collect();
                    format!("exec {}", argv.join(" "))
                }
                ActionKind::Push { source, .. } => format!("push {}", source_label(source)),
            };
            json!({
                "command": command.id,
                "name": action.name,
                "keys": action.keys.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "description": runs,
            })
        })
    });
    builtin.chain(configured).collect()
}

/// One text line for an entry: `id  name  — description`.
fn line(entry: &Value) -> String {
    let field = |name: &str| {
        entry
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    if let Some(command) = entry.get("command").and_then(Value::as_str) {
        let keys: Vec<&str> = entry["keys"].as_array().map_or_else(Vec::new, |keys| {
            keys.iter().filter_map(Value::as_str).collect()
        });
        return format!(
            "{command}: {} [{}] — {}",
            field("name"),
            keys.join(", "),
            field("description")
        );
    }
    if let Some(url) = entry.get("url").and_then(Value::as_str) {
        let mut text = format!("{} <term>  {}  — {url}", field("keyword"), field("name"));
        if let Some(hotkey) = entry["hotkey"].as_str() {
            let _ = write!(text, "  hotkey: {hotkey}");
        }
        return text;
    }
    if entry.get("source").is_some() {
        let mut text = format!("{}  {}  — {}", field("id"), field("name"), field("source"));
        if let Some(keyword) = entry["keyword"].as_str() {
            let _ = write!(text, "  keyword: {keyword}");
        }
        if let Some(hotkey) = entry["hotkey"].as_str() {
            let _ = write!(text, "  hotkey: {hotkey}");
        }
        return text;
    }
    format!(
        "{}  {}  — {}",
        field("id"),
        field("name"),
        field("description")
    )
}
