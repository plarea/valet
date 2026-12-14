//! Built-in sources and actions for Valet (apps, clipboard, open, copy, …),
//! implemented on top of the platform's programs and APIs.

use std::path::PathBuf;
use std::process::Stdio;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use valet_core::engine::{ActionOutcome, BoxFuture, Builtins, Failure, SourceRequest};
use valet_core::item::Item;

/// The system programs the built-ins run; tests substitute their own.
#[derive(Debug, Clone)]
pub struct Programs {
    /// Opens URLs, files and apps (`/usr/bin/open`); `-R` reveals in Finder.
    pub open: PathBuf,
    /// Copies stdin to the clipboard (`/usr/bin/pbcopy`).
    pub copy: PathBuf,
}

impl Programs {
    /// The macOS programs, or `None` on other platforms.
    #[must_use]
    pub fn system() -> Option<Self> {
        cfg!(target_os = "macos").then(|| Self {
            open: PathBuf::from("/usr/bin/open"),
            copy: PathBuf::from("/usr/bin/pbcopy"),
        })
    }
}

/// The built-ins Valet implements.
#[derive(Debug, Clone)]
pub struct Provider {
    programs: Option<Programs>,
}

impl Provider {
    /// Built-ins using the system's programs.
    #[must_use]
    pub fn new() -> Self {
        Self {
            programs: Programs::system(),
        }
    }

    /// Built-ins using `programs`.
    #[must_use]
    pub fn with_programs(programs: Programs) -> Self {
        Self {
            programs: Some(programs),
        }
    }
}

impl Default for Provider {
    fn default() -> Self {
        Self::new()
    }
}

fn not_available(name: &str) -> Failure {
    Failure::new(format!("builtin:{name} is not available yet"))
}

/// The value an action works on: `with`, or a field of the first item.
fn value(
    with: Option<String>,
    items: &[Item],
    field: fn(&Item) -> &str,
) -> Result<String, Failure> {
    with.or_else(|| items.first().map(|item| field(item).to_owned()))
        .ok_or_else(|| Failure::new("no item to act on"))
}

/// Runs `program` with `args`, writing `stdin` if given.
async fn run(program: PathBuf, args: Vec<String>, stdin: Option<String>) -> Result<(), Failure> {
    let name = program.file_name().map_or_else(
        || program.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let mut child = Command::new(&program)
        .args(&args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| Failure::new(format!("cannot run {name}: {err}")))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(text.as_bytes())
            .await
            .map_err(|err| Failure::new(format!("cannot write to {name}: {err}")))?;
    }
    let output = child
        .wait_with_output()
        .await
        .map_err(|err| Failure::new(format!("{name} failed: {err}")))?;
    if output.status.success() {
        return Ok(());
    }
    let status = output
        .status
        .code()
        .map_or_else(|| "a signal".to_owned(), |code| format!("status {code}"));
    Err(Failure {
        summary: format!("{name} exited with {status}"),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

impl Builtins for Provider {
    fn source(&self, name: &str, _: SourceRequest) -> BoxFuture<Result<Vec<Item>, Failure>> {
        let failure = not_available(name);
        Box::pin(async move { Err(failure) })
    }

    fn action(
        &self,
        name: &str,
        with: Option<String>,
        items: Vec<Item>,
    ) -> BoxFuture<Result<ActionOutcome, Failure>> {
        let name = name.to_owned();
        let programs = self.programs.clone();
        Box::pin(async move {
            if !matches!(name.as_str(), "open" | "copy" | "reveal") {
                return Err(not_available(&name));
            }
            let Some(programs) = programs else {
                return Err(Failure::new(format!(
                    "builtin:{name} is not available on this platform"
                )));
            };
            let mut outcome = ActionOutcome::close();
            match name.as_str() {
                "open" => {
                    let target = value(with, &items, |item| item.id.as_str())?;
                    run(programs.open, vec![target], None).await?;
                }
                "reveal" => {
                    let target = value(with, &items, |item| item.id.as_str())?;
                    run(programs.open, vec!["-R".to_owned(), target], None).await?;
                }
                _ => {
                    let text = value(with, &items, |item| item.title.as_str())?;
                    run(programs.copy, Vec::new(), Some(text)).await?;
                    outcome.notifications.push("Copied".to_owned());
                }
            }
            Ok(outcome)
        })
    }
}

#[cfg(test)]
mod tests;
