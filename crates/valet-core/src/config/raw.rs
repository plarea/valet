//! The config file format exactly as written in TOML.
//!
//! These types are the source of truth for parsing and for the JSON Schema
//! (`valet schema`). Doc comments become schema descriptions. Fields that
//! validation refers back to are `Spanned`, so problems can name a line.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use toml::Spanned;

use super::duration::HumanDuration;
use super::keys::KeyChord;
use crate::item::Icon;
use crate::template::Template;

/// A Valet configuration file: `valet.toml` or a file in `commands/`.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Valet configuration")]
pub struct ConfigFile {
    /// General settings. Only allowed in `valet.toml`.
    #[schemars(with = "Option<Settings>")]
    pub settings: Option<Spanned<Settings>>,
    /// Environment variables for plugins, applied over the login shell
    /// environment. Values are strings, or arrays joined with `:`. `$VAR` and
    /// `~` are expanded. Only allowed in `valet.toml`.
    #[schemars(with = "Option<BTreeMap<String, EnvValue>>")]
    pub env: Option<Spanned<BTreeMap<String, EnvValue>>>,
    /// Commands shown in the launcher.
    #[serde(default, rename = "command")]
    pub commands: Vec<CommandDef>,
    /// Reusable sources, referenced by id from a command's `source` or an
    /// action's `push`.
    #[serde(default, rename = "source")]
    pub sources: Vec<SourceDef>,
    /// Keyword searches and bookmarks: typing `<keyword> <term>` in root
    /// search opens `url` with the term.
    #[serde(default, rename = "quicklink")]
    pub quicklinks: Vec<QuicklinkDef>,
}

/// A quicklink: a URL opened from root search, e.g. `npm react`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuicklinkDef {
    /// Typed before the search term, e.g. `npm`; no spaces. Unique across
    /// commands and quicklinks.
    #[schemars(with = "String")]
    pub keyword: Spanned<String>,
    /// Shown in the launcher, e.g. `npm`.
    pub name: String,
    /// The URL to open. `{{query}}` is replaced by the percent-encoded term;
    /// without it, the quicklink is a bookmark.
    #[schemars(with = "String")]
    pub url: Spanned<Template>,
    /// Icon shown next to the quicklink.
    #[schemars(with = "Option<Icon>")]
    pub icon: Option<Spanned<Icon>>,
    /// A global hotkey that opens the launcher with `<keyword> ` typed.
    #[schemars(with = "Option<KeyChord>")]
    pub hotkey: Option<Spanned<KeyChord>>,
}

/// General settings.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The global hotkey that opens the launcher. Default: `alt+space`.
    pub hotkey: Option<KeyChord>,
    /// Whether installed apps appear in root search. Default: `true`.
    pub apps_in_root: Option<bool>,
    /// The most unpinned clipboard history entries kept; `0` turns recording
    /// off. Default: 500.
    pub clipboard_history: Option<u32>,
    /// Whether Valet.app starts when you log in. Default: `true`.
    pub launch_at_login: Option<bool>,
    /// What Escape does: `back` clears the query, then goes back a level,
    /// then closes; `close` closes at once. Default: `back`.
    pub escape: Option<super::EscapeMode>,
    /// How root search orders its rows: `use` ranks commands, quick links and
    /// apps together by how often you choose them; `kind` keeps sections by
    /// kind. Default: `use`.
    pub root_order: Option<super::RootOrder>,
    /// Whether the details pane starts shown in lists that can preview;
    /// ⌘Y toggles it. Default: `true`.
    pub preview: Option<bool>,
}

/// An environment variable value.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum EnvValue {
    /// A single value.
    One(String),
    /// Parts joined with `:`, e.g. for `PATH`.
    Many(Vec<String>),
}

/// A command: what appears in root search.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommandDef {
    /// Unique id: lowercase letters, digits, `-`, `_` and `.`.
    #[schemars(with = "String", regex(pattern = r"^[a-z0-9][a-z0-9._-]*$"))]
    pub id: Spanned<String>,
    /// Name shown in the launcher.
    pub name: String,
    /// Typing this keyword and a space (or Tab) opens the command directly.
    #[schemars(with = "Option<String>")]
    pub keyword: Option<Spanned<String>>,
    /// A global hotkey that opens this command directly.
    #[schemars(with = "Option<KeyChord>")]
    pub hotkey: Option<Spanned<KeyChord>>,
    /// Icon shown next to the command.
    #[schemars(with = "Option<Icon>")]
    pub icon: Option<Spanned<Icon>>,
    /// Arguments passed to plugins as JSON in `VALET_ARGS`.
    pub args: Option<Map<String, Value>>,
    /// Where items come from: `builtin:<name>`, the id of a `[[source]]`, or
    /// an inline table such as `{ exec = ["my-source"] }`. Either this or
    /// `action`.
    #[schemars(with = "Option<SourceRefSchema>")]
    pub source: Option<Spanned<SourceRef>>,
    /// Instead of `source`: one action that Enter runs directly from root
    /// search, e.g. `{ run = "builtin:clipboard.clear", with = "5m" }`.
    #[schemars(with = "Option<ActionDef>")]
    pub action: Option<Spanned<ActionDef>>,
    /// What can be done with the selected items. The first action runs on
    /// Enter unless another action has `key = "enter"`. May be omitted when
    /// the source is a built-in with default actions (e.g. `builtin:apps`).
    #[serde(default)]
    #[schemars(with = "Vec<ActionDef>")]
    pub actions: Vec<Spanned<ActionDef>>,
    /// A program that previews the selected item in the details pane, e.g.
    /// `{ exec = ["readme-preview", "{{data.url}}"] }`. It reads `[item]` on
    /// stdin and prints one preview object.
    #[schemars(with = "Option<PreviewDef>")]
    pub preview: Option<Spanned<PreviewDef>>,
}

/// A preview program.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewDef {
    /// Program and arguments; templates refer to the selected item's fields.
    pub exec: Vec<Template>,
    /// Run timeout, e.g. `"5s"`. Default: 10 seconds.
    pub timeout: Option<HumanDuration>,
}

/// A reference to a source.
#[derive(Debug)]
pub enum SourceRef {
    /// `builtin:<name>` or the id of a `[[source]]`.
    Name(String),
    /// An inline exec source.
    Inline(Box<ExecSourceDef>),
}

/// Schema-only mirror of [`SourceRef`].
#[derive(JsonSchema)]
#[serde(untagged)]
#[allow(
    dead_code,
    clippy::large_enum_variant,
    reason = "only used to generate the JSON Schema"
)]
enum SourceRefSchema {
    /// `builtin:<name>` or the id of a `[[source]]`.
    Name(String),
    /// An inline exec source.
    Inline(ExecSourceDef),
}

impl<'de> Deserialize<'de> for SourceRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RefVisitor;

        impl<'de> Visitor<'de> for RefVisitor {
            type Value = SourceRef;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(r#"a source name such as "builtin:clipboard" or a table such as { exec = ["my-source"] }"#)
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<SourceRef, E> {
                Ok(SourceRef::Name(value.to_owned()))
            }

            fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<SourceRef, M::Error> {
                ExecSourceDef::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|def| SourceRef::Inline(Box::new(def)))
            }
        }

        deserializer.deserialize_any(RefVisitor)
    }
}

/// A source that runs an executable.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExecSourceDef {
    /// Program and arguments, never run through a shell. Elements may use
    /// `{{query}}` and `{{args.<name>}}`.
    pub exec: Vec<Template>,
    /// Maps each raw JSON object the program prints (one per line, or one
    /// top-level array) to an item. Without it, the program must print items.
    pub item: Option<ItemMappingDef>,
    /// How long results stay fresh. Cached results are shown immediately and
    /// refreshed in the background.
    pub cache: Option<HumanDuration>,
    /// How long a run may take. Default: `10s`.
    pub timeout: Option<HumanDuration>,
    /// Rerun the source with each query instead of filtering its items.
    #[serde(default)]
    pub query: bool,
}

/// A reusable source.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceDef {
    /// Unique id: lowercase letters, digits, `-`, `_` and `.`.
    #[schemars(with = "String", regex(pattern = r"^[a-z0-9][a-z0-9._-]*$"))]
    pub id: Spanned<String>,
    /// Name shown in breadcrumbs and the action palette.
    pub name: Option<String>,
    /// Program and arguments, never run through a shell.
    pub exec: Vec<Template>,
    /// Maps raw JSON objects to items; see `ExecSourceDef.item`.
    pub item: Option<ItemMappingDef>,
    /// How long results stay fresh.
    pub cache: Option<HumanDuration>,
    /// How long a run may take. Default: `10s`.
    pub timeout: Option<HumanDuration>,
    /// Rerun the source with each query instead of filtering its items.
    #[serde(default)]
    pub query: bool,
}

/// How to build an item from a raw JSON object. Templates refer to the
/// object's fields, e.g. `{{url}}`. The whole object becomes the item's `data`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ItemMappingDef {
    /// Template for the item id.
    pub id: Template,
    /// Template for the title.
    pub title: Template,
    /// Template for the subtitle.
    pub subtitle: Option<Template>,
    /// Templates for search keywords.
    #[serde(default)]
    pub keywords: Vec<Template>,
}

/// An action. Exactly one of `run`, `exec` or `push` is required.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActionDef {
    /// Key chord that runs the action, e.g. `cmd+c`.
    #[schemars(with = "Option<KeyChord>")]
    pub key: Option<Spanned<KeyChord>>,
    /// Name shown in the action palette.
    pub name: Option<String>,
    /// A built-in action, e.g. `builtin:open`.
    #[schemars(with = "Option<String>")]
    pub run: Option<Spanned<String>>,
    /// The value passed to the built-in, e.g. `{{data.url}}`.
    pub with: Option<Template>,
    /// Program and arguments; the selected items are written to its stdin
    /// as a JSON array. Elements may use `{{…}}` fields of the first item.
    pub exec: Option<Vec<Template>>,
    /// Push the items of this source (an id or `builtin:<name>`) as a new list.
    #[schemars(with = "Option<String>")]
    pub push: Option<Spanned<String>>,
    /// Arguments for `exec` or the pushed source, rendered from the selected item.
    pub args: Option<BTreeMap<String, Template>>,
    /// How long the action may take. Default: `30s`.
    pub timeout: Option<HumanDuration>,
}
