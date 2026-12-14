//! Semantic validation: turns parsed files into a [`Config`], resolving
//! references and collecting every problem.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::path::PathBuf;

use super::raw::{self, ActionDef, EnvValue, ExecSourceDef, SourceDef, SourceRef};
use super::{
    Action, ActionKind, Command, Config, ExecSource, ItemMapping, KeyChord, Loaded, Problem,
    Quicklink, Source, line_column,
};
use crate::builtins::{self, Kind, PREFIX};
use crate::item::{Icon, SYMBOLS};
use crate::suggest::closest;

/// Collects problems with locations in the loaded files.
struct Checker<'a> {
    files: &'a [Loaded],
    problems: Vec<Problem>,
}

impl Checker<'_> {
    fn report(&mut self, file: usize, span: &Range<usize>, message: String, hint: Option<String>) {
        let loaded = &self.files[file];
        let (line, column) = line_column(&loaded.text, span.start);
        self.problems.push(Problem {
            file: loaded.path.clone(),
            line: Some(line),
            column: Some(column),
            message,
            hint,
        });
    }

    fn location(&self, file: usize, span: &Range<usize>) -> String {
        let loaded = &self.files[file];
        let (line, _) = line_column(&loaded.text, span.start);
        format!("{}:{line}", loaded.path.display())
    }
}

fn valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
}

const ID_RULE: &str = "ids may contain only lowercase letters, digits, `-`, `_` and `.`, and start with a letter or digit";

pub(super) fn resolve(dir: PathBuf, files: &[Loaded]) -> Result<Config, Vec<Problem>> {
    let mut check = Checker {
        files,
        problems: Vec::new(),
    };
    let mut config = Config::empty(dir);
    config.files = files.iter().map(|file| file.path.clone()).collect();
    resolve_main_tables(&mut check, &mut config);
    let source_ids = resolve_sources(&mut check, &mut config);
    let used = resolve_commands(&mut check, &mut config, &source_ids);
    resolve_quicklinks(&mut check, &mut config, used);
    if check.problems.is_empty() {
        Ok(config)
    } else {
        Err(check.problems)
    }
}

/// `[settings]` and `[env]`, which only valet.toml may contain.
fn resolve_main_tables(check: &mut Checker<'_>, config: &mut Config) {
    let files = check.files;
    for (index, loaded) in files.iter().enumerate() {
        if let Some(settings) = &loaded.file.settings {
            if loaded.is_main {
                if let Some(hotkey) = &settings.get_ref().hotkey {
                    config.hotkey = hotkey.clone();
                }
                if let Some(apps_in_root) = settings.get_ref().apps_in_root {
                    config.apps_in_root = apps_in_root;
                }
                if let Some(limit) = settings.get_ref().clipboard_history {
                    config.clipboard_history = limit;
                }
                if let Some(launch) = settings.get_ref().launch_at_login {
                    config.launch_at_login = launch;
                }
                if let Some(escape) = settings.get_ref().escape {
                    config.escape = escape;
                }
                if let Some(order) = settings.get_ref().root_order {
                    config.root_order = order;
                }
                if let Some(preview) = settings.get_ref().preview {
                    config.preview = preview;
                }
            } else {
                check.report(
                    index,
                    &settings.span(),
                    "`[settings]` is only allowed in valet.toml".to_owned(),
                    Some("move it to valet.toml".to_owned()),
                );
            }
        }
        if let Some(env) = &loaded.file.env {
            if loaded.is_main {
                config.env = env
                    .get_ref()
                    .iter()
                    .map(|(name, value)| {
                        let value = match value {
                            EnvValue::One(value) => value.clone(),
                            EnvValue::Many(parts) => parts.join(":"),
                        };
                        (name.clone(), value)
                    })
                    .collect();
            } else {
                check.report(
                    index,
                    &env.span(),
                    "`[env]` is only allowed in valet.toml".to_owned(),
                    Some("move it to valet.toml".to_owned()),
                );
            }
        }
    }
}

/// Reusable sources; returns their ids, sorted, for suggestions.
fn resolve_sources<'a>(check: &mut Checker<'a>, config: &mut Config) -> Vec<&'a str> {
    let files = check.files;
    let mut source_defs: HashMap<&str, (usize, &SourceDef)> = HashMap::new();
    for (index, loaded) in files.iter().enumerate() {
        for def in &loaded.file.sources {
            let id = def.id.get_ref().as_str();
            if !valid_id(id) {
                check.report(
                    index,
                    &def.id.span(),
                    format!("invalid source id `{id}`"),
                    Some(ID_RULE.to_owned()),
                );
            }
            if let Some((first_file, first)) = source_defs.get(id) {
                let first = check.location(*first_file, &first.id.span());
                check.report(
                    index,
                    &def.id.span(),
                    format!("duplicate source id `{id}`; first defined at {first}"),
                    None,
                );
                continue;
            }
            source_defs.insert(id, (index, def));
            check_exec(check, index, &def.id.span(), &def.exec);
            config.sources.insert(id.to_owned(), exec_source(def));
        }
    }
    let mut ids: Vec<&str> = source_defs.keys().copied().collect();
    ids.sort_unstable();
    ids
}

/// Where something was first seen: file index and span.
type Seen = (usize, Range<usize>);

/// Ids, keywords and hotkeys already used by earlier commands.
#[derive(Default)]
struct Used<'a> {
    ids: HashMap<&'a str, Seen>,
    keywords: HashMap<&'a str, Seen>,
    hotkeys: HashMap<KeyChord, Seen>,
}

fn resolve_commands<'a>(
    check: &mut Checker<'a>,
    config: &mut Config,
    source_ids: &[&str],
) -> Used<'a> {
    let files = check.files;
    let mut used = Used::default();
    for (index, loaded) in files.iter().enumerate() {
        for def in &loaded.file.commands {
            check_command_names(check, index, def, &config.hotkey, &mut used);
            let resolved = match (&def.source, &def.action) {
                (Some(source), None) => {
                    resolve_command_source(check, index, source, &config.sources, source_ids).map(
                        |source| {
                            let actions =
                                resolve_actions(check, index, def, &config.sources, source_ids);
                            (Some(source), actions)
                        },
                    )
                }
                (None, Some(action)) => {
                    resolve_action_command(check, index, def, action, &config.sources, source_ids)
                        .map(|action| (None, vec![action]))
                }
                _ => {
                    check.report(
                        index,
                        &def.id.span(),
                        format!(
                            "command `{}` needs exactly one of `source` and `action`",
                            def.id.get_ref()
                        ),
                        Some(
                            "`source` lists items to act on; `action` runs one action directly"
                                .to_owned(),
                        ),
                    );
                    None
                }
            };
            let preview = resolve_preview(check, index, def);
            if let Some((source, actions)) = resolved {
                config.commands.push(Command {
                    id: def.id.get_ref().clone(),
                    name: def.name.clone(),
                    keyword: def
                        .keyword
                        .as_ref()
                        .map(|keyword| keyword.get_ref().clone()),
                    hotkey: def.hotkey.as_ref().map(|hotkey| hotkey.get_ref().clone()),
                    icon: resolve_icon(check, index, def.icon.as_ref()),
                    args: def.args.clone().unwrap_or_default(),
                    source,
                    actions,
                    preview,
                });
            }
        }
    }
    used
}

fn resolve_command_source(
    check: &mut Checker<'_>,
    index: usize,
    source: &toml::Spanned<SourceRef>,
    sources: &BTreeMap<String, ExecSource>,
    source_ids: &[&str],
) -> Option<Source> {
    match source.get_ref() {
        SourceRef::Name(name) => {
            resolve_source_name(check, index, &source.span(), name, sources, source_ids)
        }
        SourceRef::Inline(inline) => {
            check_exec(check, index, &source.span(), &inline.exec);
            Some(Source::Exec(inline_source(inline)))
        }
    }
}

/// An action command's action, bound to Enter (action-commands D1, D2).
fn resolve_action_command(
    check: &mut Checker<'_>,
    index: usize,
    def: &raw::CommandDef,
    action: &toml::Spanned<ActionDef>,
    sources: &BTreeMap<String, ExecSource>,
    source_ids: &[&str],
) -> Option<Action> {
    let id = def.id.get_ref();
    let mut ok = true;
    if let Some(keyword) = &def.keyword {
        check.report(
            index,
            &keyword.span(),
            format!("action command `{id}` cannot have a keyword"),
            Some("find it by name in root search, or give it a hotkey".to_owned()),
        );
        ok = false;
    }
    if let Some(first) = def.actions.first() {
        check.report(
            index,
            &first.span(),
            format!("action command `{id}` cannot also have `actions`"),
            Some("use `source` for a list with actions".to_owned()),
        );
        ok = false;
    }
    if action.get_ref().push.is_some() {
        check.report(
            index,
            &action.span(),
            format!("action command `{id}` cannot push a list"),
            Some("use `source` to open a list".to_owned()),
        );
        ok = false;
    }
    let mut resolved = resolve_action(
        check,
        index,
        &action.span(),
        action.get_ref(),
        sources,
        source_ids,
    )?;
    if action.get_ref().name.is_none() {
        def.name.clone_into(&mut resolved.name);
    }
    resolved.keys = vec![KeyChord::enter()];
    ok.then_some(resolved)
}

/// Checks and resolves `[[quicklink]]` tables against the commands' keywords
/// and hotkeys.
fn resolve_quicklinks<'a>(check: &mut Checker<'a>, config: &mut Config, mut used: Used<'a>) {
    let files = check.files;
    for (index, loaded) in files.iter().enumerate() {
        for def in &loaded.file.quicklinks {
            let keyword = def.keyword.get_ref().as_str();
            if keyword.is_empty() || keyword.chars().any(char::is_whitespace) {
                check.report(
                    index,
                    &def.keyword.span(),
                    format!("quicklink keyword `{keyword}` must be one word"),
                    Some("e.g. `npm`; the search term follows after a space".to_owned()),
                );
            } else if let Some((first_file, first_span)) = used.keywords.get(keyword) {
                let first = check.location(*first_file, first_span);
                check.report(
                    index,
                    &def.keyword.span(),
                    format!("keyword `{keyword}` is already used at {first}"),
                    None,
                );
            } else {
                used.keywords.insert(keyword, (index, def.keyword.span()));
            }
            if let Some(other) = def.url.get_ref().paths().find(|path| *path != "query") {
                check.report(
                    index,
                    &def.url.span(),
                    format!("quicklink url may only use {{{{query}}}}, not {{{{{other}}}}}"),
                    None,
                );
            }
            if let Some(hotkey) = &def.hotkey {
                if hotkey.get_ref() == &config.hotkey {
                    check.report(
                        index,
                        &hotkey.span(),
                        format!("hotkey `{}` is the launcher hotkey", hotkey.get_ref()),
                        None,
                    );
                } else if let Some((first_file, first_span)) = used.hotkeys.get(hotkey.get_ref()) {
                    let first = check.location(*first_file, first_span);
                    check.report(
                        index,
                        &hotkey.span(),
                        format!("hotkey `{}` is already used at {first}", hotkey.get_ref()),
                        None,
                    );
                } else {
                    used.hotkeys
                        .insert(hotkey.get_ref().clone(), (index, hotkey.span()));
                }
            }
            config.quicklinks.push(Quicklink {
                keyword: keyword.to_owned(),
                name: def.name.clone(),
                url: def.url.get_ref().clone(),
                icon: resolve_icon(check, index, def.icon.as_ref()),
                hotkey: def.hotkey.as_ref().map(|hotkey| hotkey.get_ref().clone()),
            });
        }
    }
}

/// Checks a command's id, keyword and hotkey against the rules and earlier commands.
fn check_command_names<'a>(
    check: &mut Checker<'_>,
    index: usize,
    def: &'a raw::CommandDef,
    launcher_hotkey: &KeyChord,
    used: &mut Used<'a>,
) {
    let id = def.id.get_ref().as_str();
    if !valid_id(id) {
        check.report(
            index,
            &def.id.span(),
            format!("invalid command id `{id}`"),
            Some(ID_RULE.to_owned()),
        );
    }
    if let Some((first_file, first_span)) = used.ids.get(id) {
        let first = check.location(*first_file, first_span);
        check.report(
            index,
            &def.id.span(),
            format!("duplicate command id `{id}`; first defined at {first}"),
            None,
        );
    } else {
        used.ids.insert(id, (index, def.id.span()));
    }
    if let Some(keyword) = &def.keyword {
        if let Some((first_file, first_span)) = used.keywords.get(keyword.get_ref().as_str()) {
            let first = check.location(*first_file, first_span);
            check.report(
                index,
                &keyword.span(),
                format!("keyword `{}` is already used at {first}", keyword.get_ref()),
                None,
            );
        } else {
            used.keywords
                .insert(keyword.get_ref(), (index, keyword.span()));
        }
    }
    if let Some(hotkey) = &def.hotkey {
        if hotkey.get_ref() == launcher_hotkey {
            check.report(
                index,
                &hotkey.span(),
                format!("hotkey `{}` is the launcher hotkey", hotkey.get_ref()),
                None,
            );
        } else if let Some((first_file, first_span)) = used.hotkeys.get(hotkey.get_ref()) {
            let first = check.location(*first_file, first_span);
            check.report(
                index,
                &hotkey.span(),
                format!("hotkey `{}` is already used at {first}", hotkey.get_ref()),
                None,
            );
        } else {
            used.hotkeys
                .insert(hotkey.get_ref().clone(), (index, hotkey.span()));
        }
    }
}

fn resolve_preview(
    check: &mut Checker<'_>,
    file: usize,
    def: &raw::CommandDef,
) -> Option<crate::config::PreviewProgram> {
    let preview = def.preview.as_ref()?;
    if def.source.is_none() {
        check.report(
            file,
            &preview.span(),
            format!(
                "command `{}` has `preview` but no `source`",
                def.id.get_ref()
            ),
            Some("previews show the items of a source".to_owned()),
        );
        return None;
    }
    check_exec(check, file, &preview.span(), &preview.get_ref().exec);
    Some(crate::config::PreviewProgram {
        argv: preview.get_ref().exec.clone(),
        timeout: preview.get_ref().timeout.map(|d| d.0),
    })
}

/// The icon, reporting a `symbol` that names none of Valet's icons.
fn resolve_icon(
    check: &mut Checker<'_>,
    file: usize,
    icon: Option<&toml::Spanned<Icon>>,
) -> Option<Icon> {
    let icon = icon?;
    if let Icon::Symbol(name) = icon.get_ref()
        && !SYMBOLS.contains(&name.as_str())
    {
        let hint = closest(name.as_str(), SYMBOLS).map_or_else(
            || format!("icons are {}", SYMBOLS.join(", ")),
            |known| format!("did you mean `{known}`?"),
        );
        check.report(
            file,
            &icon.span(),
            format!("unknown icon `{name}`"),
            Some(hint),
        );
    }
    Some(icon.get_ref().clone())
}

fn check_exec(
    check: &mut Checker<'_>,
    file: usize,
    span: &Range<usize>,
    exec: &[crate::template::Template],
) {
    if exec.is_empty() {
        check.report(
            file,
            span,
            "`exec` must contain at least the program to run".to_owned(),
            Some(r#"for example exec = ["my-source", "--json"]"#.to_owned()),
        );
    }
}

fn exec_source(def: &SourceDef) -> ExecSource {
    ExecSource {
        id: Some(def.id.get_ref().clone()),
        name: def.name.clone(),
        argv: def.exec.clone(),
        item: def.item.as_ref().map(item_mapping),
        cache: def.cache.map(|d| d.0),
        timeout: def.timeout.map(|d| d.0),
        query: def.query,
    }
}

fn inline_source(def: &ExecSourceDef) -> ExecSource {
    ExecSource {
        id: None,
        name: None,
        argv: def.exec.clone(),
        item: def.item.as_ref().map(item_mapping),
        cache: def.cache.map(|d| d.0),
        timeout: def.timeout.map(|d| d.0),
        query: def.query,
    }
}

fn item_mapping(def: &raw::ItemMappingDef) -> ItemMapping {
    ItemMapping {
        id: def.id.clone(),
        title: def.title.clone(),
        subtitle: def.subtitle.clone(),
        keywords: def.keywords.clone(),
    }
}

fn resolve_source_name(
    check: &mut Checker<'_>,
    file: usize,
    span: &Range<usize>,
    name: &str,
    sources: &BTreeMap<String, ExecSource>,
    source_ids: &[&str],
) -> Option<Source> {
    if let Some(builtin) = name.strip_prefix(PREFIX) {
        if builtins::find(builtin, Kind::Source).is_some() {
            return Some(Source::Builtin(builtin.to_owned()));
        }
        if let Some(replacement) = builtins::retired(builtin, Kind::Source) {
            check.report(
                file,
                span,
                format!("built-in source `{name}` was removed"),
                Some(format!("it was replaced by {replacement}")),
            );
            return None;
        }
        let hint = closest(builtin, builtins::names(Kind::Source))
            .map(|known| format!("did you mean `{PREFIX}{known}`?"))
            .or_else(|| Some(format!("built-in sources: {}", prefixed(Kind::Source))));
        check.report(
            file,
            span,
            format!("unknown built-in source `{name}`"),
            hint,
        );
        return None;
    }
    if let Some(source) = sources.get(name) {
        return Some(Source::Exec(source.clone()));
    }
    let hint = if builtins::find(name, Kind::Source).is_some() {
        Some(format!("did you mean `{PREFIX}{name}`?"))
    } else {
        closest(name, source_ids.iter().copied()).map(|known| format!("did you mean `{known}`?"))
    };
    check.report(
        file,
        span,
        format!("unknown source `{name}`; it is neither a built-in (`{PREFIX}…`) nor the id of a [[source]]"),
        hint,
    );
    None
}

fn prefixed(kind: Kind) -> String {
    builtins::names(kind)
        .map(|name| format!("`{PREFIX}{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn resolve_actions(
    check: &mut Checker<'_>,
    file: usize,
    command: &raw::CommandDef,
    sources: &BTreeMap<String, ExecSource>,
    source_ids: &[&str],
) -> Vec<Action> {
    if command.actions.is_empty() {
        if let Some(source) = &command.source
            && let SourceRef::Name(name) = source.get_ref()
            && let Some(builtin) = name.strip_prefix(PREFIX)
            && !builtins::default_actions(builtin).is_empty()
        {
            return default_actions(builtin);
        }
        check.report(
            file,
            &command.id.span(),
            format!("command `{}` has no actions", command.id.get_ref()),
            Some(r#"add one, e.g. actions = [{ run = "builtin:open" }]"#.to_owned()),
        );
        return Vec::new();
    }
    let mut actions = Vec::new();
    let mut keys: HashMap<KeyChord, Range<usize>> = HashMap::new();
    for spanned in &command.actions {
        let span = spanned.span();
        let def: &ActionDef = spanned.get_ref();
        if let Some(key) = &def.key {
            if keys.contains_key(key.get_ref()) {
                check.report(
                    file,
                    &key.span(),
                    format!(
                        "key `{}` is used by another action of this command",
                        key.get_ref()
                    ),
                    None,
                );
            } else {
                keys.insert(key.get_ref().clone(), key.span());
            }
        }
        if let Some(action) = resolve_action(check, file, &span, def, sources, source_ids) {
            actions.push(action);
        }
    }
    let enter = KeyChord::enter();
    if !keys.contains_key(&enter)
        && let Some(first) = actions.first_mut()
    {
        first.keys.push(enter);
    }
    actions
}

/// The actions a command with built-in source `source` (without the
/// `builtin:` prefix) gets when it has no `actions`; empty when it has none.
#[must_use]
pub fn default_actions(source: &str) -> Vec<Action> {
    builtins::default_actions(source)
        .iter()
        .filter_map(|default| {
            let builtin = builtins::find(default.action, Kind::Action)?;
            let name = if default.name.is_empty() {
                builtin.title
            } else {
                default.name
            };
            Some(Action {
                name: name.to_owned(),
                keys: default.key.parse().ok().into_iter().collect(),
                kind: ActionKind::Builtin {
                    name: builtin.name.to_owned(),
                    with: (!default.with.is_empty())
                        .then(|| default.with.parse().ok())
                        .flatten(),
                },
                timeout: None,
            })
        })
        .collect()
}

fn resolve_action(
    check: &mut Checker<'_>,
    file: usize,
    span: &Range<usize>,
    def: &ActionDef,
    sources: &BTreeMap<String, ExecSource>,
    source_ids: &[&str],
) -> Option<Action> {
    let kinds = [def.run.is_some(), def.exec.is_some(), def.push.is_some()];
    if kinds.iter().filter(|set| **set).count() != 1 {
        check.report(
            file,
            span,
            "an action must have exactly one of `run`, `exec` or `push`".to_owned(),
            Some(
                "`run` a built-in, `exec` a program, or `push` a source's items as a new list"
                    .to_owned(),
            ),
        );
        return None;
    }
    if def.with.is_some() && def.run.is_none() {
        check.report(
            file,
            span,
            "`with` is only allowed with `run`".to_owned(),
            Some("use `args` for `exec` and `push`".to_owned()),
        );
    }
    if def.args.is_some() && def.run.is_some() {
        check.report(
            file,
            span,
            "`args` is only allowed with `exec` or `push`".to_owned(),
            Some("use `with` to pass a value to a built-in".to_owned()),
        );
    }
    let args = def.args.clone().unwrap_or_default();
    let (kind, default_name) = if let Some(run) = &def.run {
        let builtin = resolve_builtin_action(check, file, run)?;
        (
            ActionKind::Builtin {
                name: builtin.name.to_owned(),
                with: def.with.clone(),
            },
            builtin.title.to_owned(),
        )
    } else if let Some(argv) = &def.exec {
        check_exec(check, file, span, argv);
        let program = argv
            .first()
            .map_or_else(String::new, |program| program.as_str().to_owned());
        (
            ActionKind::Exec {
                argv: argv.clone(),
                args,
            },
            format!("Run {program}"),
        )
    } else {
        let push = def.push.as_ref()?;
        let source = resolve_source_name(
            check,
            file,
            &push.span(),
            push.get_ref(),
            sources,
            source_ids,
        )?;
        let name = match &source {
            Source::Builtin(name) => builtins::find(name, Kind::Source)
                .map_or_else(|| name.clone(), |b| b.title.to_owned()),
            Source::Exec(exec) => exec
                .name
                .clone()
                .or_else(|| exec.id.clone())
                .unwrap_or_default(),
        };
        (ActionKind::Push { source, args }, name)
    };
    Some(Action {
        name: def.name.clone().unwrap_or(default_name),
        keys: def.key.iter().map(|key| key.get_ref().clone()).collect(),
        kind,
        timeout: def.timeout.map(|d| d.0),
    })
}

fn resolve_builtin_action(
    check: &mut Checker<'_>,
    file: usize,
    run: &toml::Spanned<String>,
) -> Option<&'static builtins::Builtin> {
    let name = run.get_ref();
    let found = name
        .strip_prefix(PREFIX)
        .and_then(|builtin| builtins::find(builtin, Kind::Action));
    if found.is_none()
        && let Some(replacement) =
            builtins::retired(name.strip_prefix(PREFIX).unwrap_or(name), Kind::Action)
    {
        check.report(
            file,
            &run.span(),
            format!("built-in action `{name}` was removed"),
            Some(format!("it was replaced by {replacement}")),
        );
    } else if found.is_none() {
        let hint = closest(
            name.strip_prefix(PREFIX).unwrap_or(name),
            builtins::names(Kind::Action),
        )
        .map(|known| format!("did you mean `{PREFIX}{known}`?"))
        .or_else(|| {
            Some(format!(
                "built-in actions: {}; to run a program use `exec`",
                prefixed(Kind::Action)
            ))
        });
        check.report(
            file,
            &run.span(),
            format!("unknown built-in action `{name}`"),
            hint,
        );
    }
    found
}
