//! `valet validate`.

use std::path::Path;

use serde_json::json;
use valet_core::config::{self, Config, Problem};

use crate::plural;

/// Validates the config in `dir`; returns whether it is valid.
pub fn run(dir: &Path, as_json: bool) -> bool {
    let result = config::load(dir);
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
            Ok(config) => println!("{}", summary(dir, config)),
            Err(problems) => {
                print_problems(problems);
                println!("{}", plural(problems.len(), "problem"));
            }
        }
    }
    result.is_ok()
}

/// One line describing a valid config.
pub fn summary(dir: &Path, config: &Config) -> String {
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

/// Prints problems as `file:line:column: error: message` and a hint line.
pub fn print_problems(problems: &[Problem]) {
    for problem in problems {
        println!("{problem}");
        if let Some(hint) = &problem.hint {
            println!("  hint: {hint}");
        }
    }
}
