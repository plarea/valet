//! `valet run`: a command's results and actions, headless.

use std::path::Path;
use std::sync::Arc;

use serde_json::json;
use tokio::sync::mpsc;
use valet_core::cache::Cache;
use valet_core::config::{self, Config, KeyChord};
use valet_core::engine::{
    ActionRunKind, Driver, Effect, Session, SourceRunKind, SourceState, View, run_until_settled,
    unix_now,
};
use valet_core::environment::{self, Inputs};
use valet_core::frecency::{self, Frecency};
use valet_core::protocol::Env;

use crate::validate::print_problems;

/// What to run.
pub struct Options<'a> {
    pub command: &'a str,
    pub query: Option<&'a str>,
    pub json: bool,
    pub select: Option<&'a str>,
    pub action: Option<&'a str>,
    pub dry_run: bool,
}

/// Runs `options` against the config in `dir`; returns whether it succeeded.
pub fn run(dir: &Path, options: &Options<'_>) -> bool {
    let config = match config::load(dir) {
        Ok(config) => Arc::new(config),
        Err(problems) => {
            print_problems(&problems);
            return false;
        }
    };
    if config.command(options.command).is_none() {
        eprintln!("error: unknown command `{}`", options.command);
        let ids: Vec<&str> = config.commands.iter().map(|c| c.id.as_str()).collect();
        if !ids.is_empty() {
            eprintln!("  commands: {}", ids.join(", "));
        }
        return false;
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("a tokio runtime starts");
    runtime.block_on(run_async(&config, options))
}

async fn run_async(config: &Arc<Config>, options: &Options<'_>) -> bool {
    let env = plugin_env(config).await;
    let data_dir = config::data_dir();
    let cache_dir = config::cache_dir();
    let frecency_path = data_dir.as_ref().map(|dir| dir.join(frecency::FILE_NAME));
    let frecency = frecency_path
        .as_deref()
        .map_or_else(Frecency::new, Frecency::load);
    let mut session = Session::new(
        Arc::clone(config),
        env,
        frecency,
        cache_dir.as_ref().map(|dir| dir.join("plugins")),
        unix_now(),
    );
    let (tx, mut rx) = mpsc::unbounded_channel();
    let mut driver = Driver::new(
        Arc::new(valet_builtins::Provider::new()),
        cache_dir.map(Cache::new),
        tx,
    );

    let effects = session.open_command(
        options.command,
        options.query.unwrap_or_default(),
        unix_now(),
    );
    let mut app = run_until_settled(&mut session, &mut driver, &mut rx, effects, unix_now).await;

    let ok = if let Some(id) = options.select {
        let Some(action) = options.action else {
            eprintln!("error: --select needs --action");
            return false;
        };
        match run_action(&mut session, &mut driver, &mut rx, id, action, options).await {
            Some(more) => {
                app.extend(more);
                true
            }
            None => false,
        }
    } else {
        print_results(
            &session.view_with_limit(unix_now(), usize::MAX),
            options.json,
        )
    };
    if !options.dry_run
        && app.contains(&Effect::SaveFrecency)
        && let Some(path) = frecency_path
        && let Err(err) = session.frecency().save(&path, unix_now())
    {
        eprintln!("warning: could not save {}: {err}", path.display());
    }
    ok
}

async fn plugin_env(config: &Config) -> Env {
    let process_env: Env = std::env::vars().collect();
    let base = environment::base(process_env).await;
    let bundle_bin = environment::current_bundle_bin();
    environment::resolve(&Inputs {
        base: base.env,
        base_origin: base.origin,
        config_dir: Some(&config.dir),
        config_env: &config.env,
        bundle_bin: bundle_bin.as_deref(),
    })
    .env()
}

/// Prints the view; false when the source failed.
fn print_results(view: &View, as_json: bool) -> bool {
    let failed = matches!(view.state, SourceState::Failed { .. });
    if as_json {
        println!("{}", serde_json::to_string(view).expect("views serialize"));
        return !failed;
    }
    if let Some(banner) = &view.banner {
        eprintln!("error: {}: {}", banner.title, banner.message);
        if let Some(detail) = &banner.detail {
            eprintln!("  {detail}");
        }
    }
    for row in view.sections.iter().flat_map(|section| &section.rows) {
        match &row.subtitle {
            Some(subtitle) => println!("{} — {subtitle}", row.title),
            None => println!("{}", row.title),
        }
    }
    if let Some(notice) = &view.notice {
        eprintln!("{}", notice.message);
    }
    !failed
}

/// Selects `id`, runs `action` (or describes it with `--dry-run`); returns
/// the application effects, or `None` on failure.
async fn run_action(
    session: &mut Session,
    driver: &mut Driver,
    events: &mut mpsc::UnboundedReceiver<valet_core::engine::Event>,
    id: &str,
    action: &str,
    options: &Options<'_>,
) -> Option<Vec<Effect>> {
    if !session.select_id(id) {
        eprintln!("error: no item with id `{id}` in the results");
        return None;
    }
    let index = find_action(session, action)?;
    let effects = session.run_action(index, unix_now());
    if options.dry_run {
        print_dry_run(&effects, options.json);
        return Some(Vec::new());
    }
    let app = run_until_settled(session, driver, events, effects, unix_now).await;
    let view = session.view_with_limit(unix_now(), usize::MAX);
    if let Some(notice) = &view.notice
        && notice.kind == valet_core::engine::NoticeKind::Error
    {
        eprintln!("error: {}", notice.message);
        return None;
    }
    if app.contains(&Effect::Close) {
        if let Some(notice) = &view.notice {
            println!("{}", notice.message);
        }
    } else {
        print_results(&view, options.json);
    }
    Some(app)
}

fn find_action(session: &Session, action: &str) -> Option<usize> {
    let actions = session.actions();
    let by_key = action
        .parse::<KeyChord>()
        .ok()
        .and_then(|key| actions.iter().position(|a| a.keys.contains(&key)));
    let found = by_key.or_else(|| {
        actions
            .iter()
            .position(|a| a.name.eq_ignore_ascii_case(action))
    });
    if found.is_none() {
        eprintln!("error: no action `{action}` in this command");
        for a in actions {
            let keys: Vec<String> = a.keys.iter().map(ToString::to_string).collect();
            eprintln!("  {} [{}]", a.name, keys.join(", "));
        }
    }
    found
}

fn print_dry_run(effects: &[Effect], as_json: bool) {
    for effect in effects {
        let description = match effect {
            Effect::RunAction(run) => match &run.kind {
                ActionRunKind::Exec { invocation } => json!({
                    "action": run.name,
                    "exec": invocation.argv,
                    "args": invocation.context.args,
                    "stdin": run.items,
                }),
                ActionRunKind::Builtin { name, with } => json!({
                    "action": run.name,
                    "builtin": name,
                    "with": with,
                }),
            },
            Effect::RunSource(run) => match &run.kind {
                SourceRunKind::Exec { invocation, .. } => json!({
                    "push": invocation.argv,
                    "args": invocation.context.args,
                }),
                SourceRunKind::Builtin { name, request } => json!({
                    "push": format!("builtin:{name}"),
                    "args": request.args,
                }),
            },
            Effect::ReloadEnvironment => json!({"builtin": "reload-environment"}),
            _ => continue,
        };
        if as_json {
            println!("{description}");
        } else {
            println!(
                "{}",
                serde_json::to_string_pretty(&description).expect("JSON serializes")
            );
        }
    }
}
