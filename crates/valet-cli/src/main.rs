//! The `valet` command-line interface (`cli` spec).
//!
//! It works on the configuration directly through `valet-core`, without the
//! launcher running, so people, scripts and agents can check and inspect a
//! config.

mod doctor;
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
    /// Print the JSON Schema of the configuration file.
    Schema,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Validate { json, config } => {
            config_dir(config).map(|dir| validate::run(&dir, json))
        }
        Command::Doctor { json, config } => config_dir(config).map(|dir| doctor::run(&dir, json)),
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
