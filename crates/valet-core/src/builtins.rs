//! The catalog of built-in sources and actions.
//!
//! This is the single list of built-in names: configuration validation, the
//! CLI's introspection and the docs use it, and `valet-builtins` implements
//! exactly these names.

/// The prefix of built-in names in configuration, e.g. `builtin:clipboard`.
pub const PREFIX: &str = "builtin:";

/// Whether a built-in produces items or acts on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A source of items.
    Source,
    /// An action on selected items.
    Action,
}

/// One built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Builtin {
    /// The name without the prefix, e.g. `clipboard.paste`.
    pub name: &'static str,
    /// Source or action.
    pub kind: Kind,
    /// The default name shown in the launcher.
    pub title: &'static str,
    /// What it does, in one line.
    pub description: &'static str,
}

const fn source(name: &'static str, title: &'static str, description: &'static str) -> Builtin {
    Builtin {
        name,
        kind: Kind::Source,
        title,
        description,
    }
}

const fn action(name: &'static str, title: &'static str, description: &'static str) -> Builtin {
    Builtin {
        name,
        kind: Kind::Action,
        title,
        description,
    }
}

/// Every built-in, sources first.
pub const CATALOG: &[Builtin] = &[
    source("apps", "Applications", "Installed applications"),
    source("clipboard", "Clipboard history", "Recent clipboard entries"),
    action(
        "open",
        "Open",
        "Open a URL, file or app; `with` defaults to the item id",
    ),
    action(
        "copy",
        "Copy",
        "Copy text to the clipboard; `with` defaults to the item title",
    ),
    action(
        "paste",
        "Paste",
        "Paste text into the previous app; `with` defaults to the item title",
    ),
    action(
        "reveal",
        "Reveal in Finder",
        "Show a file in the file manager; `with` defaults to the item id",
    ),
    action(
        "clipboard.set",
        "Copy to clipboard",
        "Put a clipboard history entry back on the clipboard",
    ),
    action(
        "clipboard.paste",
        "Paste",
        "Paste a clipboard history entry into the previous app",
    ),
    action(
        "clipboard.pin",
        "Pin",
        "Pin or unpin a clipboard history entry (pinned entries stay first and are never pruned)",
    ),
    action(
        "clipboard.delete",
        "Delete from history",
        "Remove an entry from clipboard history",
    ),
    action(
        "clipboard.clear",
        "Clear history",
        "Delete clipboard history: `with` is `all` (pinned entries too) or a duration such as `5m` (unpinned entries copied that recently)",
    ),
    action("app.open", "Open", "Open or focus an application"),
    action(
        "app.reveal",
        "Reveal in Finder",
        "Show an application bundle in Finder",
    ),
    action("app.quit", "Quit", "Quit a running application"),
    action(
        "reload-environment",
        "Reload environment",
        "Re-read PATH and other variables from the login shell",
    ),
];

/// A built-in source's default action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultAction {
    /// The built-in action, without the prefix.
    pub action: &'static str,
    /// Its key chord, e.g. `cmd+shift+f`; empty for none.
    pub key: &'static str,
    /// Its name; empty for the built-in's title.
    pub name: &'static str,
    /// Its `with` template; empty for none.
    pub with: &'static str,
}

const fn default(action: &'static str, key: &'static str) -> DefaultAction {
    DefaultAction {
        action,
        key,
        name: "",
        with: "",
    }
}

const APP_DEFAULTS: &[DefaultAction] = &[
    default("app.open", "enter"),
    default("app.reveal", "cmd+shift+f"),
    default("app.quit", ""),
];

const CLIPBOARD_DEFAULTS: &[DefaultAction] = &[
    default("clipboard.set", "enter"),
    default("clipboard.paste", "cmd+enter"),
    default("clipboard.pin", "cmd+p"),
    default("clipboard.delete", "ctrl+backspace"),
    DefaultAction {
        name: "Clear last 5 minutes",
        with: "5m",
        ..default("clipboard.clear", "")
    },
    DefaultAction {
        name: "Clear last 15 minutes",
        with: "15m",
        ..default("clipboard.clear", "")
    },
    DefaultAction {
        name: "Clear all history",
        with: "all",
        ..default("clipboard.clear", "")
    },
];

/// The actions a command with built-in source `source` gets when it has no
/// `actions`; empty when the source has none.
#[must_use]
pub fn default_actions(source: &str) -> &'static [DefaultAction] {
    match source {
        "apps" => APP_DEFAULTS,
        "clipboard" => CLIPBOARD_DEFAULTS,
        _ => &[],
    }
}

/// A Markdown reference of every built-in (`valet docs builtins`).
#[must_use]
pub fn reference() -> String {
    use std::fmt::Write as _;

    let mut out = String::from(concat!(
        "# Built-ins\n\nGenerated from Valet's built-in catalog. Use a source as ",
        "`source = \"builtin:<name>\"` and an action as `run = \"builtin:<name>\"`.\n",
    ));
    for (kind, heading) in [(Kind::Source, "Sources"), (Kind::Action, "Actions")] {
        let _ = write!(
            out,
            "\n## {heading}\n\n| Name | Title | Does |\n| --- | --- | --- |\n"
        );
        for builtin in CATALOG.iter().filter(|builtin| builtin.kind == kind) {
            let _ = writeln!(
                out,
                "| `{PREFIX}{}` | {} | {} |",
                builtin.name, builtin.title, builtin.description
            );
        }
    }
    out.push_str(
        "\n## Default actions\n\nA command with one of these sources and no `actions` gets:\n",
    );
    for name in names(Kind::Source) {
        let defaults = default_actions(name);
        if defaults.is_empty() {
            continue;
        }
        let _ = write!(out, "\n`{PREFIX}{name}`:\n\n");
        for default in defaults {
            let builtin = find(default.action, Kind::Action);
            let title = if default.name.is_empty() {
                builtin.map_or(default.action, |builtin| builtin.title)
            } else {
                default.name
            };
            let key = if default.key.is_empty() {
                "action palette".to_owned()
            } else {
                format!("`{}`", default.key)
            };
            let with = if default.with.is_empty() {
                String::new()
            } else {
                format!(", with `{}`", default.with)
            };
            let _ = writeln!(out, "- {title} ({key}): `{PREFIX}{}`{with}", default.action);
        }
    }
    out
}

/// Built-ins that were removed, with what replaced them (ADR-0013).
const RETIRED: &[(&str, Kind, &str)] = &[
    ("browser-tabs", Kind::Source, BROWSER_TABS_PLUGIN),
    ("tab.focus", Kind::Action, BROWSER_TABS_PLUGIN),
    ("tab.close", Kind::Action, BROWSER_TABS_PLUGIN),
];

const BROWSER_TABS_PLUGIN: &str = concat!(
    "the `browser-tabs` plugin: `valet init` writes it to `bin/browser-tabs`, ",
    "and the \"Browser tabs\" recipe in `valet docs cookbook` shows the command to paste",
);

/// What replaced the removed built-in `name` (without the prefix), if it
/// was removed.
#[must_use]
pub fn retired(name: &str, kind: Kind) -> Option<&'static str> {
    RETIRED
        .iter()
        .find(|(retired, retired_kind, _)| *retired == name && *retired_kind == kind)
        .map(|(_, _, replacement)| *replacement)
}

/// The known built-in of `kind` closest to `name` (without the prefix),
/// within two edits.
#[must_use]
pub fn closest(name: &str, kind: Kind) -> Option<&'static str> {
    crate::suggest::closest(name, names(kind))
}

/// Looks up a built-in by name (without the prefix) and kind.
#[must_use]
pub fn find(name: &str, kind: Kind) -> Option<&'static Builtin> {
    CATALOG
        .iter()
        .find(|builtin| builtin.name == name && builtin.kind == kind)
}

/// The names of every built-in of `kind`, without the prefix.
pub fn names(kind: Kind) -> impl Iterator<Item = &'static str> {
    CATALOG
        .iter()
        .filter(move |builtin| builtin.kind == kind)
        .map(|builtin| builtin.name)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn default_actions_are_known_actions_with_valid_keys() {
        for name in names(Kind::Source) {
            for default in default_actions(name) {
                assert!(
                    find(default.action, Kind::Action).is_some(),
                    "{}",
                    default.action
                );
                if !default.key.is_empty() {
                    assert!(
                        default.key.parse::<crate::config::KeyChord>().is_ok(),
                        "{}",
                        default.key
                    );
                }
                if !default.with.is_empty() {
                    assert!(
                        default.with.parse::<crate::template::Template>().is_ok(),
                        "{}",
                        default.with
                    );
                }
            }
        }
        assert_eq!(default_actions("apps").len(), 3);
    }

    #[test]
    fn names_are_unique_per_kind_and_well_formed() {
        let mut seen = HashSet::new();
        for builtin in CATALOG {
            assert!(
                seen.insert((builtin.name, builtin.kind)),
                "duplicate {}",
                builtin.name
            );
            assert!(!builtin.name.starts_with(PREFIX));
            assert!(
                builtin
                    .name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-' || c == '.'),
                "{}",
                builtin.name
            );
        }
        assert!(find("clipboard", Kind::Source).is_some());
        assert!(find("clipboard", Kind::Action).is_none());
        assert!(names(Kind::Action).any(|name| name == "open"));
    }
}
