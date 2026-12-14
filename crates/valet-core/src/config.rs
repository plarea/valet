//! Configuration: where it lives, how it is loaded, and the validated model
//! (`configuration` spec).
//!
//! [`load`] reads `valet.toml` and `commands/*.toml` and returns a [`Config`]
//! or every [`Problem`] found. The file format itself is in [`raw`], which
//! also generates the JSON Schema ([`schema`]).

mod duration;
mod keys;
pub mod raw;
mod resolve;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use serde_json::{Map, Value};

pub use duration::{DurationError, HumanDuration};
pub use keys::{KeyChord, KeyChordError, Modifiers};
pub use resolve::default_actions;

use crate::item::Icon;
use crate::template::Template;

/// The main config file name.
pub const MAIN_FILE: &str = "valet.toml";

/// The directory of extra command files.
pub const COMMANDS_DIR: &str = "commands";

/// The default launcher hotkey.
pub const DEFAULT_HOTKEY: &str = "alt+space";

/// The default `[settings] clipboard_history`.
pub const DEFAULT_CLIPBOARD_HISTORY: u32 = 500;

/// `$<xdg>/valet` when `xdg` is an absolute path, otherwise
/// `$HOME/<fallback>/valet`.
fn xdg_dir(xdg: Option<&OsStr>, home: Option<&OsStr>, fallback: &str) -> Option<PathBuf> {
    if let Some(xdg) = xdg.map(Path::new).filter(|path| path.is_absolute()) {
        return Some(xdg.join("valet"));
    }
    home.filter(|home| !home.is_empty())
        .map(|home| Path::new(home).join(fallback).join("valet"))
}

/// The config directory for the given `XDG_CONFIG_HOME` and `HOME` values:
/// `$XDG_CONFIG_HOME/valet` when it is an absolute path, otherwise
/// `$HOME/.config/valet`. `None` when neither is usable.
#[must_use]
pub fn config_dir_from(xdg_config_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    xdg_dir(xdg_config_home, home, ".config")
}

/// The data directory (frecency, clipboard history): `$XDG_DATA_HOME/valet`
/// or `$HOME/.local/share/valet`.
#[must_use]
pub fn data_dir_from(xdg_data_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    xdg_dir(xdg_data_home, home, ".local/share")
}

/// The cache directory (source results, plugin caches):
/// `$XDG_CACHE_HOME/valet` or `$HOME/.cache/valet`.
#[must_use]
pub fn cache_dir_from(xdg_cache_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    xdg_dir(xdg_cache_home, home, ".cache")
}

fn from_env(
    var: &str,
    resolve: fn(Option<&OsStr>, Option<&OsStr>) -> Option<PathBuf>,
) -> Option<PathBuf> {
    resolve(
        std::env::var_os(var).as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

/// The config directory of the current process's environment.
#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    from_env("XDG_CONFIG_HOME", config_dir_from)
}

/// Where the running app may have written its status: the data directory
/// and, when `XDG_DATA_HOME` moves it, the default `~/.local/share/valet`.
#[must_use]
pub fn status_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME");
    let mut dirs: Vec<PathBuf> = data_dir().into_iter().collect();
    if let Some(default) = data_dir_from(None, home.as_deref())
        && !dirs.contains(&default)
    {
        dirs.push(default);
    }
    dirs
}

/// The data directory of the current process's environment.
#[must_use]
pub fn data_dir() -> Option<PathBuf> {
    from_env("XDG_DATA_HOME", data_dir_from)
}

/// The cache directory of the current process's environment.
#[must_use]
pub fn cache_dir() -> Option<PathBuf> {
    from_env("XDG_CACHE_HOME", cache_dir_from)
}

/// A problem found while loading or validating the configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    /// The file the problem is in.
    pub file: PathBuf,
    /// 1-based line, when known.
    pub line: Option<usize>,
    /// 1-based column, when known.
    pub column: Option<usize>,
    /// What is wrong.
    pub message: String,
    /// A likely fix.
    pub hint: Option<String>,
}

impl fmt::Display for Problem {
    /// `file:line:column: error: message`, without the hint.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file.display())?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(column) = self.column {
                write!(f, ":{column}")?;
            }
        }
        write!(f, ": error: {}", self.message)
    }
}

/// A validated configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The directory it was loaded from.
    pub dir: PathBuf,
    /// The files that were read, `valet.toml` first.
    pub files: Vec<PathBuf>,
    /// The launcher hotkey.
    pub hotkey: KeyChord,
    /// Whether installed apps appear in root search (`[settings] apps_in_root`).
    pub apps_in_root: bool,
    /// The most unpinned clipboard entries kept (`[settings] clipboard_history`).
    pub clipboard_history: u32,
    /// Whether Valet.app starts at login (`[settings] launch_at_login`).
    pub launch_at_login: bool,
    /// What Escape does (`[settings] escape`).
    pub escape: EscapeMode,
    /// How root search orders its rows (`[settings] root_order`).
    pub root_order: RootOrder,
    /// Whether the details pane starts shown (`[settings] preview`).
    pub preview: bool,
    /// `[env]`, values unexpanded, arrays joined with `:`.
    pub env: BTreeMap<String, String>,
    /// Commands, in file order.
    pub commands: Vec<Command>,
    /// Reusable sources by id.
    pub sources: BTreeMap<String, ExecSource>,
    /// Quicklinks, in file order.
    pub quicklinks: Vec<Quicklink>,
}

/// What Escape does in the launcher.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum EscapeMode {
    /// Clear the query, then go back a level, then close.
    #[default]
    Back,
    /// Close the launcher.
    Close,
}

/// How root search orders its rows (rank-root-by-use).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum RootOrder {
    /// One list ranked by match, frecency and learned queries; frequently
    /// used entries first when the query is empty.
    #[default]
    Use,
    /// Sections by kind (commands, quick links, apps); only commands when the
    /// query is empty.
    Kind,
}

/// A URL opened from root search (`[[quicklink]]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Quicklink {
    /// Typed before the term, e.g. `npm`.
    pub keyword: String,
    /// Display name.
    pub name: String,
    /// The URL; its only placeholder is `{{query}}`.
    pub url: Template,
    /// Icon.
    pub icon: Option<Icon>,
    /// Global hotkey that opens the launcher with `<keyword> ` typed.
    pub hotkey: Option<KeyChord>,
}

impl Quicklink {
    /// Whether the URL takes a search term.
    #[must_use]
    pub fn takes_query(&self) -> bool {
        self.url.paths().next().is_some()
    }

    /// The URL with `term` percent-encoded into `{{query}}`.
    #[must_use]
    pub fn url_for(&self, term: &str) -> String {
        let context = serde_json::json!({ "query": percent_encode(term) });
        self.url
            .render(&context)
            .unwrap_or_else(|_| self.url.as_str().to_owned())
    }

    /// The frecency id of the quicklink in root search.
    #[must_use]
    pub fn frecency_id(&self) -> String {
        format!("quicklink:{}", self.keyword)
    }
}

/// Percent-encodes `text` for a URL: RFC 3986 unreserved characters are
/// kept, every other byte of its UTF-8 becomes `%XX` (spaces `%20`).
#[must_use]
pub fn percent_encode(text: &str) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

impl Config {
    /// An empty configuration with default settings.
    ///
    /// # Panics
    ///
    /// Never: the default hotkey is a valid key chord.
    #[must_use]
    pub fn empty(dir: PathBuf) -> Self {
        Self {
            dir,
            files: Vec::new(),
            hotkey: DEFAULT_HOTKEY.parse().expect("the default hotkey is valid"),
            apps_in_root: true,
            launch_at_login: true,
            escape: EscapeMode::Back,
            root_order: RootOrder::Use,
            preview: true,
            clipboard_history: DEFAULT_CLIPBOARD_HISTORY,
            env: BTreeMap::new(),
            commands: Vec::new(),
            sources: BTreeMap::new(),
            quicklinks: Vec::new(),
        }
    }

    /// Every literal program (first `exec` element without placeholders) the
    /// configuration runs, with what uses it (`command <id>` or
    /// `source <id>`), in config order without duplicates.
    #[must_use]
    pub fn programs(&self) -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = Vec::new();
        let mut add = |argv: &[Template], used_by: String| {
            if let Some(program) = argv.first()
                && program.paths().next().is_none()
            {
                let entry = (program.as_str().to_owned(), used_by);
                if !found.contains(&entry) {
                    found.push(entry);
                }
            }
        };
        for (id, source) in &self.sources {
            add(&source.argv, format!("source {id}"));
        }
        for command in &self.commands {
            if let Some(Source::Exec(source)) = &command.source
                && source.id.is_none()
            {
                add(&source.argv, format!("command {}", command.id));
            }
            for action in &command.actions {
                if let ActionKind::Exec { argv, .. } = &action.kind {
                    add(argv, format!("command {}", command.id));
                }
            }
            if let Some(preview) = &command.preview {
                add(&preview.argv, format!("command {}", command.id));
            }
        }
        found
    }

    /// The command with this id.
    #[must_use]
    pub fn command(&self, id: &str) -> Option<&Command> {
        self.commands.iter().find(|command| command.id == id)
    }
}

/// A command shown in root search.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Unique id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Keyword that opens the command directly.
    pub keyword: Option<String>,
    /// Global hotkey that opens the command directly.
    pub hotkey: Option<KeyChord>,
    /// Icon.
    pub icon: Option<Icon>,
    /// Arguments passed to plugins in `VALET_ARGS`.
    pub args: Map<String, Value>,
    /// Where its items come from; `None` for an action command, whose one
    /// action is in `actions`.
    pub source: Option<Source>,
    /// What can be done with them; at least one, and one bound to `enter`.
    pub actions: Vec<Action>,
    /// The program that previews a selected item (`preview = { exec }`).
    pub preview: Option<PreviewProgram>,
}

/// A command's preview program (`preview-pane` spec).
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewProgram {
    /// Program and arguments, rendered against the selected item.
    pub argv: Vec<Template>,
    /// Run timeout; [`crate::protocol::PREVIEW_TIMEOUT`] when `None`.
    pub timeout: Option<Duration>,
}

impl Command {
    /// The action an action command runs (`action = { … }`).
    #[must_use]
    pub fn direct_action(&self) -> Option<&Action> {
        if self.source.is_some() {
            None
        } else {
            self.actions.first()
        }
    }
}

/// Where items come from.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "built once per config load; boxing would only add indirection"
)]
pub enum Source {
    /// A built-in source, by name without the `builtin:` prefix.
    Builtin(String),
    /// An executable.
    Exec(ExecSource),
}

/// A source that runs an executable.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecSource {
    /// Id, for reusable sources.
    pub id: Option<String>,
    /// Display name, for reusable sources.
    pub name: Option<String>,
    /// Program and arguments.
    pub argv: Vec<Template>,
    /// Mapping from raw JSON objects to items.
    pub item: Option<ItemMapping>,
    /// How long results stay fresh.
    pub cache: Option<Duration>,
    /// Run timeout; the protocol default when `None`.
    pub timeout: Option<Duration>,
    /// Rerun with each query instead of filtering.
    pub query: bool,
}

/// How to build items from raw JSON objects.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemMapping {
    /// Item id template.
    pub id: Template,
    /// Title template.
    pub title: Template,
    /// Subtitle template.
    pub subtitle: Option<Template>,
    /// Keyword templates.
    pub keywords: Vec<Template>,
}

/// An action on selected items.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    /// Name shown in the action palette.
    pub name: String,
    /// Key chords that run it (may be empty: palette only).
    pub keys: Vec<KeyChord>,
    /// What it does.
    pub kind: ActionKind,
    /// Run timeout; the protocol default when `None`.
    pub timeout: Option<Duration>,
}

/// What an action does.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "built once per config load; boxing would only add indirection"
)]
pub enum ActionKind {
    /// Run a built-in action.
    Builtin {
        /// Name without the `builtin:` prefix.
        name: String,
        /// The value passed to it.
        with: Option<Template>,
    },
    /// Run an executable with the items on stdin.
    Exec {
        /// Program and arguments.
        argv: Vec<Template>,
        /// Arguments passed in `VALET_ARGS`.
        args: BTreeMap<String, Template>,
    },
    /// Push the items of a source as a new list.
    Push {
        /// The source.
        source: Source,
        /// Arguments for the source, rendered from the selected item.
        args: BTreeMap<String, Template>,
    },
}

/// One file that was read.
struct Loaded {
    path: PathBuf,
    text: String,
    file: raw::ConfigFile,
    is_main: bool,
}

/// Loads and validates the configuration in `dir`.
///
/// A missing directory or `valet.toml` is an empty configuration.
///
/// # Errors
///
/// Returns every problem found: unreadable files, TOML or format errors (one
/// per file) and validation errors (all of them).
pub fn load(dir: &Path) -> Result<Config, Vec<Problem>> {
    let mut paths = Vec::new();
    let main = dir.join(MAIN_FILE);
    if main.is_file() {
        paths.push((main, true));
    }
    let mut problems = Vec::new();
    let commands_dir = dir.join(COMMANDS_DIR);
    if commands_dir.is_dir() {
        match fs::read_dir(&commands_dir) {
            Ok(entries) => {
                let mut extra: Vec<PathBuf> = entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|path| path.extension() == Some(OsStr::new("toml")) && path.is_file())
                    .collect();
                extra.sort();
                paths.extend(extra.into_iter().map(|path| (path, false)));
            }
            Err(err) => problems.push(io_problem(&commands_dir, &err)),
        }
    }

    let mut loaded = Vec::new();
    for (path, is_main) in paths {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                problems.push(io_problem(&path, &err));
                continue;
            }
        };
        match toml::from_str::<raw::ConfigFile>(&text) {
            Ok(file) => loaded.push(Loaded {
                path,
                text,
                file,
                is_main,
            }),
            Err(err) => problems.push(toml_problem(&path, &text, &err)),
        }
    }

    match resolve::resolve(dir.to_path_buf(), &loaded) {
        Ok(config) if problems.is_empty() => Ok(config),
        Ok(_) => Err(problems),
        Err(more) => {
            problems.extend(more);
            Err(problems)
        }
    }
}

/// The JSON Schema of a config file.
///
/// # Panics
///
/// Never: generated schemas always serialize.
#[must_use]
pub fn schema() -> Value {
    serde_json::to_value(schemars::schema_for!(raw::ConfigFile)).expect("schemas serialize")
}

fn io_problem(path: &Path, err: &std::io::Error) -> Problem {
    Problem {
        file: path.to_path_buf(),
        line: None,
        column: None,
        message: format!("could not read: {err}"),
        hint: None,
    }
}

fn toml_problem(path: &Path, text: &str, err: &toml::de::Error) -> Problem {
    let (line, column) = err.span().map_or((None, None), |span| {
        let (line, column) = line_column(text, span.start);
        (Some(line), Some(column))
    });
    let message = err.message().trim().to_owned();
    Problem {
        file: path.to_path_buf(),
        line,
        column,
        hint: unknown_field_hint(&message),
        message,
    }
}

/// For serde's "unknown field `x`, expected one of `a`, `b`" messages,
/// suggests the closest expected field.
fn unknown_field_hint(message: &str) -> Option<String> {
    let rest = message.strip_prefix("unknown field `")?;
    let (field, rest) = rest.split_once('`')?;
    let expected: Vec<&str> = rest.split('`').skip(1).step_by(2).collect();
    crate::suggest::closest(field, expected).map(|known| format!("did you mean `{known}`?"))
}

/// 1-based line and column (in characters) of byte `offset` in `text`.
fn line_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |index| index + 1);
    (line, before[line_start..].chars().count() + 1)
}

#[cfg(test)]
mod tests;
