//! Running plugin executables: sources and actions (`plugin-protocol` spec).
//!
//! A run is an [`Invocation`]: an argument array, a complete environment, a
//! timeout and the [`Context`] passed in `VALET_*` variables. Runs are
//! cancelled by dropping their future, which terminates the plugin's whole
//! process group.

mod directive;
pub(crate) mod process;
mod resolve;

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Map, Value};

use crate::item::Item;
use crate::jsonl::{Line, LineError, Outcome, Warning, WarningKind};

pub use directive::{ParsedDirective, Problem as DirectiveProblem, RunKind, parse_directive};
pub use resolve::resolve_program;

/// The protocol version passed to plugins in `VALET_PROTOCOL`.
pub const PROTOCOL_VERSION: u32 = 1;

/// Default timeout for sources.
pub const SOURCE_TIMEOUT: Duration = Duration::from_secs(10);

/// Default timeout for actions.
pub const ACTION_TIMEOUT: Duration = Duration::from_secs(30);

/// Default timeout for preview programs.
pub const PREVIEW_TIMEOUT: Duration = Duration::from_secs(10);

/// How much of a plugin's stderr is kept for error reports.
pub const STDERR_LIMIT: usize = 16 * 1024;

/// A complete environment for a plugin run. Nothing is inherited from Valet's
/// own environment.
pub type Env = BTreeMap<String, String>;

/// What a plugin is told about the run, through `VALET_*` variables.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Context {
    /// The id of the command being run (`VALET_COMMAND`).
    pub command: String,
    /// The current query, if any (`VALET_QUERY`).
    pub query: Option<String>,
    /// The command's configured arguments (`VALET_ARGS`, a JSON object).
    pub args: Map<String, Value>,
    /// A per-command directory the plugin may use for caching
    /// (`VALET_CACHE_DIR`); created if missing.
    pub cache_dir: Option<PathBuf>,
}

/// One run of a plugin.
#[derive(Debug, Clone, PartialEq)]
pub struct Invocation {
    /// Program and arguments. Never interpreted by a shell.
    pub argv: Vec<String>,
    /// The complete environment, including `PATH` and `HOME`.
    pub env: Env,
    /// Working directory; Valet's own when `None`.
    pub cwd: Option<PathBuf>,
    /// How long the run may take before its process group is terminated.
    pub timeout: Duration,
    /// Context passed in `VALET_*` variables.
    pub context: Context,
}

impl Invocation {
    /// A source run with the default source timeout.
    #[must_use]
    pub fn source(argv: Vec<String>, env: Env, context: Context) -> Self {
        Self {
            argv,
            env,
            cwd: None,
            timeout: SOURCE_TIMEOUT,
            context,
        }
    }

    /// An action run with the default action timeout.
    #[must_use]
    pub fn action(argv: Vec<String>, env: Env, context: Context) -> Self {
        Self {
            timeout: ACTION_TIMEOUT,
            ..Self::source(argv, env, context)
        }
    }

    /// A preview run with the default preview timeout.
    #[must_use]
    pub fn preview(argv: Vec<String>, env: Env, context: Context) -> Self {
        Self {
            timeout: PREVIEW_TIMEOUT,
            ..Self::source(argv, env, context)
        }
    }

    fn program(&self) -> &str {
        self.argv.first().map_or("", String::as_str)
    }
}

/// How a plugin process ended, when it did not succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// It exited with this non-zero status.
    Code(i32),
    /// It was terminated by this signal.
    Signal(i32),
}

impl fmt::Display for Exit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code(code) => write!(f, "exited with status {code}"),
            Self::Signal(signal) => write!(f, "was terminated by signal {signal}"),
        }
    }
}

/// Why a run failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum RunError {
    /// The argument array is empty.
    EmptyCommand,
    /// The program was not found. `searched` lists the `PATH` directories
    /// tried; it is empty when the program was given as a path.
    NotFound {
        /// The program as written.
        program: String,
        /// Directories searched, in order.
        searched: Vec<PathBuf>,
    },
    /// The process could not be started.
    Spawn {
        /// The program as written.
        program: String,
        /// The operating system error.
        source: io::Error,
    },
    /// The run took longer than its timeout and was stopped.
    Timeout {
        /// The program as written.
        program: String,
        /// The timeout that expired.
        after: Duration,
    },
    /// The plugin did not exit with status 0.
    Failed {
        /// The program as written.
        program: String,
        /// How it ended.
        exit: Exit,
        /// The end of its stderr.
        stderr: String,
    },
    /// Reading from or writing to the plugin failed.
    Io {
        /// The program as written.
        program: String,
        /// The I/O error.
        source: io::Error,
    },
}

impl RunError {
    /// The end of the plugin's stderr, when the error carries it.
    #[must_use]
    pub fn stderr(&self) -> Option<&str> {
        match self {
            Self::Failed { stderr, .. } => Some(stderr),
            _ => None,
        }
    }
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCommand => f.write_str("the command has no program to run"),
            Self::NotFound { program, searched } if searched.is_empty() => {
                write!(f, "`{program}` is not an executable file")
            }
            Self::NotFound { program, searched } => {
                let dirs: Vec<_> = searched
                    .iter()
                    .map(|dir| dir.display().to_string())
                    .collect();
                write!(
                    f,
                    "`{program}` was not found on PATH (searched: {}); run `valet doctor` to see where PATH comes from",
                    dirs.join(", ")
                )
            }
            Self::Spawn { program, source } => write!(f, "could not start `{program}`: {source}"),
            Self::Timeout { program, after } => {
                write!(
                    f,
                    "`{program}` did not finish within {after:?} and was stopped"
                )
            }
            Self::Failed { program, exit, .. } => write!(f, "`{program}` {exit}"),
            Self::Io { program, source } => {
                write!(f, "communicating with `{program}` failed: {source}")
            }
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Spawn { source, .. } | Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// A successful source run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceReport {
    /// Lines read, including blank ones.
    pub lines: usize,
    /// Items delivered.
    pub items: usize,
    /// Lines rejected with an error.
    pub invalid: usize,
    /// The end of stderr.
    pub stderr: String,
}

/// What the launcher should do after an action.
#[derive(Debug, Clone, PartialEq)]
pub enum ActionResult {
    /// Close the launcher (the action printed no items).
    Close,
    /// Stay open with the current list (`stay` directive).
    Stay,
    /// Push these items as a new list (drill-down).
    Push(Vec<Item>),
}

/// A successful action run.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionReport {
    /// What to do next.
    pub result: ActionResult,
    /// Messages from `notify` directives, in order.
    pub notifications: Vec<String>,
    /// The query from the last `set-query` directive, if any.
    pub set_query: Option<String>,
    /// Re-run the current list's source (`reload` directive, and no items).
    pub reload: bool,
    /// Rejected lines.
    pub errors: Vec<LineError>,
    /// Warnings about lines.
    pub warnings: Vec<Warning>,
    /// The end of stderr.
    pub stderr: String,
}

/// Runs a source, calling `on_line` for each line of output as soon as it is
/// complete.
///
/// Directive lines are checked with [`parse_directive`]: a valid one is
/// delivered as [`Outcome::Directive`], an invalid one as
/// [`Outcome::Invalid`], and an unknown or disallowed one as
/// [`Outcome::Skipped`].
///
/// Dropping the returned future cancels the run and terminates the plugin's
/// process group.
///
/// # Errors
///
/// Fails if the program cannot be found or started, does not finish within
/// the timeout, exits unsuccessfully, or its output cannot be read. Lines
/// delivered before a failure stay delivered.
pub async fn run_source(
    invocation: &Invocation,
    mut on_line: impl FnMut(Line) + Send,
) -> Result<SourceReport, RunError> {
    let mut report = SourceReport::default();
    let stderr = process::run(
        invocation,
        None,
        process::Stdout::Lines(&mut |line| {
            let line = check_directive(line, RunKind::Source);
            report.lines += 1;
            match line.outcome {
                Outcome::Item { .. } => report.items += 1,
                Outcome::Invalid(_) => report.invalid += 1,
                _ => {}
            }
            on_line(line);
        }),
    )
    .await?;
    report.stderr = stderr;
    Ok(report)
}

/// The most stdout [`run_source_raw`] accepts: 16 MiB.
pub const RAW_OUTPUT_LIMIT: usize = 16 * 1024 * 1024;

/// Runs a source and returns all of its stdout and the end of its stderr,
/// for sources whose output is mapped from raw JSON rather than read as
/// items.
///
/// # Errors
///
/// As for [`run_source`]; output beyond [`RAW_OUTPUT_LIMIT`] is an
/// [`RunError::Io`] error.
pub async fn run_source_raw(invocation: &Invocation) -> Result<(Vec<u8>, String), RunError> {
    let mut buf = Vec::new();
    let stderr = process::run(
        invocation,
        None,
        process::Stdout::Raw {
            buf: &mut buf,
            limit: RAW_OUTPUT_LIMIT,
        },
    )
    .await?;
    Ok((buf, stderr))
}

/// Runs a preview program with `[item]` as its input and returns all of its
/// stdout and the end of its stderr (`preview-pane` spec).
///
/// Dropping the returned future cancels the run.
///
/// # Errors
///
/// As for [`run_source_raw`].
pub async fn run_preview(
    invocation: &Invocation,
    item: &Item,
) -> Result<(Vec<u8>, String), RunError> {
    let input = serde_json::to_vec(&[item]).map_err(|err| RunError::Io {
        program: invocation.program().to_owned(),
        source: err.into(),
    })?;
    let mut buf = Vec::new();
    let stderr = process::run(
        invocation,
        Some(input),
        process::Stdout::Raw {
            buf: &mut buf,
            limit: RAW_OUTPUT_LIMIT,
        },
    )
    .await?;
    Ok((buf, stderr))
}

/// Runs an action with `items` as its input.
///
/// Dropping the returned future cancels the run and terminates the plugin's
/// process group.
///
/// # Errors
///
/// As for [`run_source`].
pub async fn run_action(invocation: &Invocation, items: &[Item]) -> Result<ActionReport, RunError> {
    let input = serde_json::to_vec(items).map_err(|err| RunError::Io {
        program: invocation.program().to_owned(),
        source: err.into(),
    })?;
    let mut pushed = Vec::new();
    let mut stay = false;
    let mut reload_line = None;
    let mut report = ActionReport {
        result: ActionResult::Close,
        notifications: Vec::new(),
        set_query: None,
        reload: false,
        errors: Vec::new(),
        warnings: Vec::new(),
        stderr: String::new(),
    };
    let stderr = process::run(
        invocation,
        Some(input),
        process::Stdout::Lines(&mut |line| {
            let line = check_directive(line, RunKind::Action);
            let number = line.number;
            match line.outcome {
                Outcome::Item { item, warnings } => {
                    pushed.push(item);
                    report.warnings.extend(warnings);
                }
                Outcome::Directive(directive) => {
                    match parse_directive(0, &directive, RunKind::Action) {
                        Ok(ParsedDirective::Notify { message }) => {
                            report.notifications.push(message);
                        }
                        Ok(ParsedDirective::SetQuery { query }) => report.set_query = Some(query),
                        Ok(ParsedDirective::Stay) => stay = true,
                        Ok(ParsedDirective::Reload) => reload_line = Some(number),
                        // Already checked by `check_directive`.
                        Err(_) => {}
                    }
                }
                Outcome::Invalid(error) => report.errors.push(error),
                Outcome::Skipped(warning) => report.warnings.push(warning),
                Outcome::Blank => {}
            }
        }),
    )
    .await?;
    report.stderr = stderr;
    report.result = if !pushed.is_empty() {
        if let Some(line) = reload_line {
            report.warnings.push(Warning {
                line,
                kind: WarningKind::DirectiveNotAllowed,
                field: Some("$valet".to_owned()),
                message: "`reload` is ignored because the action printed items".to_owned(),
                hint: Some("print either items to show a new list, or `reload`".to_owned()),
            });
        }
        ActionResult::Push(pushed)
    } else if reload_line.is_some() {
        report.reload = true;
        ActionResult::Stay
    } else if stay {
        ActionResult::Stay
    } else {
        ActionResult::Close
    };
    Ok(report)
}

/// Replaces an invalid, unknown or disallowed directive with an error or a
/// skipped-line warning.
fn check_directive(line: Line, kind: RunKind) -> Line {
    let Outcome::Directive(directive) = &line.outcome else {
        return line;
    };
    let outcome = match parse_directive(line.number, directive, kind) {
        Ok(_) => return line,
        Err(directive::Problem::Error(error)) => Outcome::Invalid(error),
        Err(directive::Problem::Warning(warning)) => Outcome::Skipped(warning),
    };
    Line {
        number: line.number,
        outcome,
    }
}

#[cfg(all(test, unix))]
mod tests;
