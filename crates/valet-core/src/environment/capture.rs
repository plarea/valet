//! Capturing the login shell's environment.

use std::fmt;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::io::AsyncReadExt;
use tokio::process::Command;

use crate::protocol::Env;
use crate::protocol::process::GroupGuard;

/// How long the login shell may take.
pub const CAPTURE_TIMEOUT: Duration = Duration::from_secs(3);

/// How much of the shell's stderr is kept for error messages.
const STDERR_LIMIT: usize = 4 * 1024;

/// Why the login shell environment could not be captured.
#[derive(Debug)]
#[non_exhaustive]
pub enum CaptureError {
    /// The shell could not be started.
    Spawn(std::io::Error),
    /// Reading its output failed.
    Io(std::io::Error),
    /// It did not finish in time; its process group was killed.
    Timeout(Duration),
    /// It exited unsuccessfully.
    Failed {
        /// Exit code, or `None` when killed by a signal.
        code: Option<i32>,
        /// The end of its stderr.
        stderr: String,
    },
    /// Its output had no marker, so the environment could not be found.
    NoMarker,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spawn(err) => write!(f, "could not start the shell: {err}"),
            Self::Io(err) => write!(f, "could not read the shell's output: {err}"),
            Self::Timeout(after) => write!(
                f,
                "the shell did not finish within {}s; check your shell startup files",
                after.as_secs_f32()
            ),
            Self::Failed { code, stderr } => {
                match code {
                    Some(code) => write!(f, "the shell exited with code {code}")?,
                    None => write!(f, "the shell was killed by a signal")?,
                }
                let stderr = stderr.trim();
                if !stderr.is_empty() {
                    write!(f, ": {stderr}")?;
                }
                Ok(())
            }
            Self::NoMarker => write!(f, "the shell did not print its environment"),
        }
    }
}

impl std::error::Error for CaptureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Spawn(err) | Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

/// The login-shell arguments for `script`.
///
/// Only zsh gets `+m`: fish does not support it, and bash does not stop a
/// background process group when stdin is not a terminal.
pub(super) fn shell_args<'a>(shell: &Path, script: &'a str) -> Vec<&'a str> {
    let mut args = vec!["-l", "-i"];
    if shell.file_name().is_some_and(|name| name == "zsh") {
        args.push("+m");
    }
    args.extend(["-c", script]);
    args
}

/// Runs `shell -l -i -c '<print marker>; exec /usr/bin/env -0'` and returns
/// the environment it printed. zsh gets `+m` after `-i`: when Valet itself is
/// running on a terminal, the capture shell is a background process group,
/// and zsh's job control would otherwise stop it with SIGTTIN/SIGTTOU.
///
/// # Errors
///
/// See [`CaptureError`]. On timeout the shell's process group is killed.
///
/// # Panics
///
/// Never: stdout and stderr are always piped.
pub async fn capture_login_shell(shell: &Path, timeout: Duration) -> Result<Env, CaptureError> {
    let marker = new_marker();
    // The marker is alphanumeric, so interpolating it is safe in any shell
    // (fish has no `$1`, so it is not passed as an argument).
    let script = format!("printf '%s' {marker}; exec /usr/bin/env -0");
    let mut command = Command::new(shell);
    command
        .args(shell_args(shell, &script))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command.spawn().map_err(CaptureError::Spawn)?;
    let mut guard = GroupGuard(child.id());
    let mut stdout = child.stdout.take().expect("stdout is piped");
    let mut stderr = child.stderr.take().expect("stderr is piped");

    let work = async {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let (read_out, read_err) =
            tokio::join!(stdout.read_to_end(&mut out), stderr.read_to_end(&mut err));
        let status = child.wait().await;
        (read_out.and(read_err), status, out, err)
    };
    let Ok((read, status, out, err)) = tokio::time::timeout(timeout, work).await else {
        return Err(CaptureError::Timeout(timeout));
    };
    let status = status.map_err(CaptureError::Io)?;
    // The shell exited; anything it left in its group is killed by the guard
    // only on failure paths, so disarm here.
    guard.disarm();
    read.map_err(CaptureError::Io)?;
    if !status.success() {
        let start = err.len().saturating_sub(STDERR_LIMIT);
        return Err(CaptureError::Failed {
            code: status.code(),
            stderr: String::from_utf8_lossy(&err[start..]).into_owned(),
        });
    }
    parse_capture(&out, &marker).ok_or(CaptureError::NoMarker)
}

fn new_marker() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("VALET_ENV_{}_{nanos}_START", std::process::id())
}

/// Parses `env -0` output following the first `marker` in `stdout`.
/// Returns `None` when the marker is missing. Entries without `=` and empty
/// names are skipped.
#[must_use]
pub fn parse_capture(stdout: &[u8], marker: &str) -> Option<Env> {
    let start = find(stdout, marker.as_bytes())? + marker.len();
    let env = stdout[start..]
        .split(|byte| *byte == 0)
        .filter_map(|entry| {
            let entry = String::from_utf8_lossy(entry);
            let (name, value) = entry.split_once('=')?;
            (!name.is_empty() && !name.contains('\n')).then(|| (name.to_owned(), value.to_owned()))
        })
        .collect();
    Some(env)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
