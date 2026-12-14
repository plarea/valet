//! Spawning a plugin, streaming its output, and terminating its process group.

use std::collections::VecDeque;
use std::io;
use std::process::{ExitStatus, Stdio};

use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};

use super::{Exit, Invocation, PROTOCOL_VERSION, RunError, STDERR_LIMIT, resolve_program};
use crate::jsonl::{Line, LineAccumulator, LineParser};

/// Where a run's stdout goes.
pub(super) enum Stdout<'a> {
    /// Parsed line by line as it arrives.
    Lines(&'a mut (dyn FnMut(Line) + Send)),
    /// Collected whole, failing beyond `limit` bytes.
    Raw {
        /// The output.
        buf: &'a mut Vec<u8>,
        /// The most bytes accepted.
        limit: usize,
    },
}

/// Runs `invocation`, writing `stdin` to it if given, and sends stdout to
/// `out`. Returns the end of stderr on success.
pub(super) async fn run(
    invocation: &Invocation,
    stdin: Option<Vec<u8>>,
    out: Stdout<'_>,
) -> Result<String, RunError> {
    let program_name = invocation.argv.first().cloned().unwrap_or_default();
    let program = resolve_program(&program_name, &invocation.env)?;
    let context = &invocation.context;

    let mut command = Command::new(&program);
    command
        .args(&invocation.argv[1..])
        .env_clear()
        .envs(&invocation.env)
        .env("VALET_PROTOCOL", PROTOCOL_VERSION.to_string())
        .env("VALET_COMMAND", &context.command)
        .env(
            "VALET_ARGS",
            serde_json::Value::Object(context.args.clone()).to_string(),
        )
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(query) = &context.query {
        command.env("VALET_QUERY", query);
    }
    if let Some(dir) = &context.cache_dir {
        std::fs::create_dir_all(dir).map_err(|source| RunError::Io {
            program: program_name.clone(),
            source,
        })?;
        command.env("VALET_CACHE_DIR", dir);
    }
    if let Some(cwd) = &invocation.cwd {
        command.current_dir(cwd);
    }
    #[cfg(unix)]
    command.process_group(0);

    let mut child = command.spawn().map_err(|source| RunError::Spawn {
        program: program_name.clone(),
        source,
    })?;
    // From here on, leaving early (timeout, cancellation, error) kills the group.
    let mut guard = GroupGuard(child.id());
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    let stdin_pipe = child.stdin.take();

    let work = async {
        let (read, stderr, ()) = tokio::join!(
            read_stdout(stdout, out),
            drain(stderr),
            write_input(stdin_pipe, stdin)
        );
        let status = child.wait().await;
        (read, stderr, status)
    };
    let Ok((read, stderr, status)) = tokio::time::timeout(invocation.timeout, work).await else {
        return Err(RunError::Timeout {
            program: program_name,
            after: invocation.timeout,
        });
    };
    let io_error = |source| RunError::Io {
        program: program_name.clone(),
        source,
    };
    let status = status.map_err(io_error)?;
    guard.disarm();
    read.map_err(io_error)?;
    let stderr = String::from_utf8_lossy(&stderr.map_err(io_error)?).into_owned();
    match exit(status) {
        None => Ok(stderr),
        Some(exit) => Err(RunError::Failed {
            program: program_name,
            exit,
            stderr,
        }),
    }
}

async fn read_stdout(stdout: impl AsyncRead + Unpin, out: Stdout<'_>) -> io::Result<()> {
    match out {
        Stdout::Lines(on_line) => read_lines(stdout, on_line).await,
        Stdout::Raw { buf, limit } => {
            let limit_u64 = u64::try_from(limit).unwrap_or(u64::MAX);
            stdout
                .take(limit_u64.saturating_add(1))
                .read_to_end(buf)
                .await?;
            if buf.len() > limit {
                return Err(io::Error::other(format!(
                    "output is larger than {} MiB",
                    limit / (1024 * 1024)
                )));
            }
            Ok(())
        }
    }
}

async fn read_lines(
    stdout: impl AsyncRead + Unpin,
    on_line: &mut (dyn FnMut(Line) + Send),
) -> io::Result<()> {
    let mut reader = BufReader::new(stdout);
    let mut parser = LineParser::new();
    let mut lines = LineAccumulator::new();
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if let Some(line) = lines.finish(&mut parser) {
                on_line(line);
            }
            return Ok(());
        }
        let (len, complete) = lines.feed(available);
        reader.consume(len);
        if complete {
            on_line(lines.take_line(&mut parser));
        }
    }
}

/// Reads all of `stderr`, keeping only the last [`STDERR_LIMIT`] bytes.
async fn drain(mut stderr: impl AsyncRead + Unpin) -> io::Result<Vec<u8>> {
    let mut kept = VecDeque::with_capacity(STDERR_LIMIT);
    let mut chunk = vec![0; 8192];
    loop {
        let read = stderr.read(&mut chunk).await?;
        if read == 0 {
            return Ok(kept.into());
        }
        kept.extend(&chunk[..read]);
        let excess = kept.len().saturating_sub(STDERR_LIMIT);
        kept.drain(..excess);
    }
}

/// Writes the action input and closes stdin. A plugin that exits without
/// reading its input is not an error.
async fn write_input(pipe: Option<ChildStdin>, input: Option<Vec<u8>>) {
    if let (Some(mut pipe), Some(input)) = (pipe, input) {
        // Errors (typically a broken pipe) mean the plugin stopped reading.
        let _ = pipe.write_all(&input).await;
        let _ = pipe.shutdown().await;
    }
}

fn exit(status: ExitStatus) -> Option<Exit> {
    if status.success() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return Some(Exit::Signal(signal));
        }
    }
    Some(Exit::Code(status.code().unwrap_or(-1)))
}

/// Kills the plugin's process group when dropped, unless disarmed after the
/// plugin exited normally.
pub(crate) struct GroupGuard(pub(crate) Option<u32>);

impl GroupGuard {
    pub(crate) fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for GroupGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.0.take() {
            kill_group(pid);
        }
    }
}

#[cfg(unix)]
fn kill_group(pid: u32) {
    use nix::sys::signal::{Signal, killpg};
    use nix::unistd::Pid;
    if let Ok(pid) = i32::try_from(pid) {
        // The group may already be gone; nothing to do then.
        let _ = killpg(Pid::from_raw(pid), Signal::SIGKILL);
    }
}

#[cfg(not(unix))]
fn kill_group(_pid: u32) {}
