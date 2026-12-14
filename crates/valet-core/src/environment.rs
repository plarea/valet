//! The environment for plugin runs (`environment` spec, ADR-0006).
//!
//! [`resolve`] layers the base environment (the login shell's, captured by
//! [`capture_login_shell`], or the process's), default `PATH` directories and
//! the config's `[env]`, and records where each value came from.

mod capture;
mod expand;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

pub use capture::{CAPTURE_TIMEOUT, CaptureError, capture_login_shell, parse_capture};
pub use expand::expand;

use crate::protocol::Env;

/// Directories always appended to `PATH`; `~` is the user's home. The
/// config directory's `bin/` is appended after these.
pub const DEFAULT_PATH: &[&str] = &[
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "~/.local/bin",
    "~/.cargo/bin",
];

/// Variables that describe the capturing shell, not the user's setup.
pub const SESSION_VARS: &[&str] = &["PWD", "OLDPWD", "SHLVL", "_"];

/// The shell used when `SHELL` is unset.
pub const FALLBACK_SHELL: &str = "/bin/zsh";

/// Where a value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// The captured login shell environment.
    Shell,
    /// Valet's own process environment (when capture failed).
    Process,
    /// Valet's default `PATH` directories.
    Default,
    /// `[env]` in the configuration.
    Config,
}

/// A resolved variable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Var {
    /// Its value.
    pub value: String,
    /// The layer that set it.
    pub origin: Origin,
}

/// One directory of the resolved `PATH`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathEntry {
    /// The directory.
    pub dir: String,
    /// The layer that introduced it.
    pub origin: Origin,
}

/// What [`resolve`] works from.
#[derive(Debug, Clone)]
pub struct Inputs<'a> {
    /// The captured shell environment, or the process environment.
    pub base: Env,
    /// [`Origin::Shell`] or [`Origin::Process`].
    pub base_origin: Origin,
    /// The config directory; its `bin/` is a default `PATH` entry.
    pub config_dir: Option<&'a Path>,
    /// `[env]` from the config, unexpanded.
    pub config_env: &'a BTreeMap<String, String>,
    /// The app bundle directory holding the bundled `valet`, appended after
    /// the config's `bin/` (see [`bundle_bin`]).
    pub bundle_bin: Option<&'a Path>,
}

/// The directory holding the bundled `valet` when `exe` (a resolved
/// executable path) is inside an app bundle: `…/X.app/Contents/MacOS`.
#[must_use]
pub fn bundle_bin(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let contents = dir.parent()?;
    let bundle = contents.parent()?;
    let in_bundle = dir.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    in_bundle.then(|| dir.to_path_buf())
}

/// [`bundle_bin`] for the running executable.
#[must_use]
pub fn current_bundle_bin() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    bundle_bin(&exe)
}

/// The resolved environment with provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resolved {
    /// Every variable.
    pub vars: BTreeMap<String, Var>,
    /// `PATH`, entry by entry.
    pub path: Vec<PathEntry>,
}

impl Resolved {
    /// The plain environment for an [`Invocation`](crate::protocol::Invocation).
    #[must_use]
    pub fn env(&self) -> Env {
        self.vars
            .iter()
            .map(|(name, var)| (name.clone(), var.value.clone()))
            .collect()
    }
}

/// Builds the environment for plugin runs: base, then defaults, then config.
#[must_use]
pub fn resolve(inputs: &Inputs<'_>) -> Resolved {
    let mut vars: BTreeMap<String, Var> = inputs
        .base
        .iter()
        .filter(|(name, _)| !SESSION_VARS.contains(&name.as_str()))
        .map(|(name, value)| {
            (
                name.clone(),
                Var {
                    value: value.clone(),
                    origin: inputs.base_origin,
                },
            )
        })
        .collect();
    let home = vars.get("HOME").map(|var| var.value.clone());

    // Base PATH, then defaults.
    let mut path: Vec<PathEntry> = vars.get("PATH").map_or_else(Vec::new, |var| {
        split_path(&var.value)
            .map(|dir| PathEntry {
                dir,
                origin: inputs.base_origin,
            })
            .collect()
    });
    let defaults = DEFAULT_PATH
        .iter()
        .filter_map(|dir| expand_tilde(dir, home.as_deref()))
        .chain(
            inputs
                .config_dir
                .map(|dir| dir.join("bin").to_string_lossy().into_owned()),
        )
        .chain(
            inputs
                .bundle_bin
                .map(|dir| dir.to_string_lossy().into_owned()),
        );
    for dir in defaults {
        if !path.iter().any(|entry| entry.dir == dir) {
            path.push(PathEntry {
                dir,
                origin: Origin::Default,
            });
        }
    }
    let path_origin = vars.get("PATH").map_or(Origin::Default, |var| var.origin);
    vars.insert(
        "PATH".to_owned(),
        Var {
            value: join_path(&path),
            origin: path_origin,
        },
    );

    // Config, expanded against everything before it.
    let before: Env = vars
        .iter()
        .map(|(name, var)| (name.clone(), var.value.clone()))
        .collect();
    for (name, raw) in inputs.config_env {
        let value = expand(raw, &before);
        if name == "PATH" {
            path = split_path(&value)
                .map(|dir| {
                    let origin = path
                        .iter()
                        .find(|entry| entry.dir == dir)
                        .map_or(Origin::Config, |entry| entry.origin);
                    PathEntry { dir, origin }
                })
                .collect();
        }
        vars.insert(
            name.clone(),
            Var {
                value,
                origin: Origin::Config,
            },
        );
    }
    Resolved { vars, path }
}

fn split_path(value: &str) -> impl Iterator<Item = String> + '_ {
    value
        .split(':')
        .filter(|dir| !dir.is_empty())
        .map(str::to_owned)
}

fn join_path(path: &[PathEntry]) -> String {
    path.iter()
        .map(|entry| entry.dir.as_str())
        .collect::<Vec<_>>()
        .join(":")
}

fn expand_tilde(dir: &str, home: Option<&str>) -> Option<String> {
    match dir.strip_prefix('~') {
        None => Some(dir.to_owned()),
        Some(rest) => home.map(|home| format!("{home}{rest}")),
    }
}

/// The base environment and how the shell capture went.
#[derive(Debug)]
pub struct Base {
    /// The environment.
    pub env: Env,
    /// [`Origin::Shell`] when capture worked, else [`Origin::Process`].
    pub origin: Origin,
    /// The shell that was run.
    pub shell: String,
    /// Why capture failed, if it did.
    pub error: Option<CaptureError>,
}

/// Captures the login shell environment of `process_env`'s `SHELL`, falling
/// back to `process_env` itself.
pub async fn base(process_env: Env) -> Base {
    let shell = process_env
        .get("SHELL")
        .filter(|shell| !shell.is_empty())
        .cloned()
        .unwrap_or_else(|| FALLBACK_SHELL.to_owned());
    match capture_login_shell(Path::new(&shell), CAPTURE_TIMEOUT).await {
        Ok(env) => Base {
            env,
            origin: Origin::Shell,
            shell,
            error: None,
        },
        Err(error) => Base {
            env: process_env,
            origin: Origin::Process,
            shell,
            error: Some(error),
        },
    }
}

#[cfg(test)]
mod tests;
