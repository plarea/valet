//! The `valet` command-line interface (`cli` spec).
//!
//! It works on the configuration directly through `valet-core`, without the
//! launcher running, so people, scripts and agents can check and inspect a
//! config.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde_json::json;
use valet_core::config::{self, Config, Problem};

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
    /// Print the JSON Schema of the configuration file.
    Schema,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Validate { json, config } => validate(config, json),
        Command::Schema => {
            println!(
                "{}",
                serde_json::to_string_pretty(&config::schema()).expect("schemas serialize")
            );
            ExitCode::SUCCESS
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

fn validate(flag: Option<PathBuf>, as_json: bool) -> ExitCode {
    let dir = match config_dir(flag) {
        Ok(dir) => dir,
        Err(code) => return code,
    };
    let result = config::load(&dir);
    if as_json {
        let problems = result.as_ref().err().cloned().unwrap_or_default();
        let out = json!({
            "ok": result.is_ok(),
            "config_dir": dir,
            "problems": problems,
        });
        println!("{out}");
    } else {
        match &result {
            Ok(config) => println!("{}", summary(&dir, config)),
            Err(problems) => print_problems(problems),
        }
    }
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn summary(dir: &std::path::Path, config: &Config) -> String {
    let commands = plural(config.commands.len(), "command");
    let sources = plural(config.sources.len(), "source");
    match config.files.first() {
        None => format!(
            "no configuration in {}; using defaults ({commands})",
            dir.display()
        ),
        Some(first) => {
            let extra = config.files.len() - 1;
            let files = if extra == 0 {
                String::new()
            } else {
                format!(" (+{})", plural(extra, "command file"))
            };
            format!("{}{files}: ok, {commands}, {sources}", first.display())
        }
    }
}

fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

fn print_problems(problems: &[Problem]) {
    for problem in problems {
        println!("{problem}");
        if let Some(hint) = &problem.hint {
            println!("  hint: {hint}");
        }
    }
    println!("{}", plural(problems.len(), "problem"));
}
