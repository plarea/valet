//! The `valet` command-line interface (`cli` spec).
//!
//! It works on the configuration directly through `valet-core`, without the
//! launcher running, so people, scripts and agents can check and inspect a
//! config.

mod docs;
mod doctor;
mod list;
mod run;
mod setup;
mod source;
mod validate;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use valet_core::config;

#[derive(Debug, Parser)]
#[command(
    name = "valet",
    version,
    about = "A keyboard launcher configured in plain text",
    after_help = "Docs: docs/reference/ in the Valet repository."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check the configuration and report every problem.
    Validate {
        /// Print one JSON object instead of text.
        #[arg(long)]
        json: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// Show the environment plugins get, where it came from, and what is missing.
    Doctor {
        /// Print one JSON object instead of text.
        #[arg(long)]
        json: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// Run a command's source and print its ranked results, or run an action.
    Run {
        /// The command id.
        command: String,
        /// The query to filter (or pass to a query source).
        #[arg(long, short)]
        query: Option<String>,
        /// Print the engine's view as JSON.
        #[arg(long)]
        json: bool,
        /// Select the item with this id (with --action).
        #[arg(long, value_name = "ID", requires = "action")]
        select: Option<String>,
        /// Run this action: a key chord such as `cmd+c` or an action name.
        #[arg(long, value_name = "KEY_OR_NAME", requires = "select")]
        action: Option<String>,
        /// Print what the action would run instead of running it.
        #[arg(long, requires = "action")]
        dry_run: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// List commands, sources or actions, including built-ins.
    List {
        /// What to list.
        #[arg(value_enum)]
        what: list::What,
        /// Print JSON instead of text.
        #[arg(long)]
        json: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// Print the JSON Schema of the configuration file.
    Schema,
    /// Print reference docs; without a topic, list the topics.
    Docs {
        /// A topic, or `all` for everything on one page.
        topic: Option<String>,
    },
    /// Create the config directory with a starter config, AGENTS.md and schema.json.
    Init {
        /// Rewrite AGENTS.md and schema.json (valet.toml is never overwritten).
        #[arg(long)]
        force: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// Check that Valet is installed, running and has its permissions, step by step.
    Setup {
        /// Accept every offer (start Valet, create the config, open System Settings).
        #[arg(long)]
        yes: bool,
        /// Config directory (default: `$XDG_CONFIG_HOME/valet` or `~/.config/valet`).
        #[arg(long, value_name = "DIR")]
        config: Option<PathBuf>,
    },
    /// Print a built-in source's items as plugin-protocol JSON Lines, for use
    /// in plugins: `source = { exec = ["valet", "source", "builtin:apps"] }`.
    Source {
        /// The built-in source, e.g. `builtin:clipboard` (the prefix is optional).
        name: String,
        /// The query, for built-ins that take one.
        #[arg(long, short)]
        query: Option<String>,
        /// Arguments as a JSON object, like a command's `args`.
        #[arg(long, value_name = "JSON")]
        args: Option<String>,
    },
    /// Manage clipboard history.
    Clipboard {
        #[command(subcommand)]
        action: ClipboardCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ClipboardCommand {
    /// Delete clipboard history: everything (pinned entries too), or with
    /// `--last`, unpinned entries copied that recently.
    Clear {
        /// Only entries copied within this long, e.g. `5m`, `15m`, `1h`.
        #[arg(long, value_name = "DURATION")]
        last: Option<String>,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Validate { json, config } => {
            config_dir(config).map(|dir| validate::run(&dir, json))
        }
        Command::Doctor { json, config } => config_dir(config).map(|dir| doctor::run(&dir, json)),
        Command::Setup { yes, config } => config_dir(config).map(|dir| setup::run(&dir, yes)),
        Command::Run {
            command,
            query,
            json,
            select,
            action,
            dry_run,
            config,
        } => config_dir(config).map(|dir| {
            run::run(
                &dir,
                &run::Options {
                    command: &command,
                    query: query.as_deref(),
                    json,
                    select: select.as_deref(),
                    action: action.as_deref(),
                    dry_run,
                },
            )
        }),
        Command::List { what, json, config } => {
            config_dir(config).map(|dir| list::run(&dir, what, json))
        }
        Command::Docs { topic } => Ok(docs::run(topic.as_deref())),
        Command::Init { force, config } => config_dir(config).map(|dir| init(&dir, force)),
        Command::Clipboard {
            action: ClipboardCommand::Clear { last },
        } => clear_clipboard(last.as_deref()),
        Command::Source { name, query, args } => {
            source::run(&name, query.as_deref(), args.as_deref())
        }
        Command::Schema => {
            println!(
                "{}",
                serde_json::to_string_pretty(&config::schema()).expect("schemas serialize")
            );
            Ok(true)
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(code) => code,
    }
}

/// `valet init`.
fn init(dir: &std::path::Path, force: bool) -> bool {
    match valet_core::init::init(dir, force) {
        Ok(written) => {
            for file in written {
                match file {
                    valet_core::init::Written::Created(path) => {
                        println!("wrote {}", path.display());
                    }
                    valet_core::init::Written::Kept(path) => println!("kept  {}", path.display()),
                }
            }
            println!("Next: edit valet.toml, then run `valet validate` (see AGENTS.md).");
            true
        }
        Err(err) => {
            eprintln!("error: cannot initialise {}: {err}", dir.display());
            false
        }
    }
}

/// `valet clipboard clear [--last <duration>]`.
fn clear_clipboard(last: Option<&str>) -> Result<bool, ExitCode> {
    use valet_builtins::clipboard::{self, ClearScope};

    let scope = match last.map(ClearScope::parse).transpose() {
        Ok(scope) => scope.unwrap_or(ClearScope::All),
        Err(failure) => {
            eprintln!("error: --last: {}", failure.summary);
            return Err(ExitCode::from(2));
        }
    };
    let Some(path) = config::data_dir().map(|dir| dir.join(valet_builtins::clipboard::FILE_NAME))
    else {
        eprintln!("error: cannot find the data directory: set HOME or XDG_DATA_HOME");
        return Err(ExitCode::from(2));
    };
    let cleared = clipboard::History::open(&path)
        .and_then(|history| history.clear_scope(scope, valet_core::engine::unix_now()));
    match cleared {
        Ok(count) => {
            println!(
                "Cleared {} from {} ({})",
                clipboard::entries_text(count),
                scope.describe(),
                path.display()
            );
            Ok(true)
        }
        Err(failure) => {
            eprintln!("error: {}", failure.summary);
            Ok(false)
        }
    }
}

/// The config directory from `--config` or the environment.
fn config_dir(flag: Option<PathBuf>) -> Result<PathBuf, ExitCode> {
    flag.or_else(config::config_dir).ok_or_else(|| {
        eprintln!(
            "error: cannot find the config directory: set HOME or XDG_CONFIG_HOME, or pass --config"
        );
        ExitCode::from(2)
    })
}

/// `1 command`, `2 commands`.
fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}
