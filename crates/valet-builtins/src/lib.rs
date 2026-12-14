//! Built-in sources and actions for Valet (apps, clipboard, open, copy, …),
//! implemented on top of the platform's programs and APIs.

mod apps;
pub mod clipboard;
mod tabs;

use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use valet_core::engine::{ActionOutcome, BoxFuture, Builtins, Failure, SourceRequest, unix_now};
use valet_core::item::Item;

/// The system programs the built-ins run; tests substitute their own.
#[derive(Debug, Clone)]
pub struct Programs {
    /// Opens URLs, files and apps (`/usr/bin/open`); `-R` reveals in Finder.
    pub open: PathBuf,
    /// Copies stdin to the clipboard (`/usr/bin/pbcopy`).
    pub copy: PathBuf,
    /// Runs `AppleScript` (`/usr/bin/osascript`); used to quit apps.
    pub osascript: PathBuf,
    /// Where `builtin:apps` looks for `.app` bundles.
    pub app_dirs: Vec<PathBuf>,
}

impl Programs {
    /// The macOS programs, or `None` on other platforms.
    #[must_use]
    pub fn system() -> Option<Self> {
        cfg!(target_os = "macos").then(|| Self {
            open: PathBuf::from("/usr/bin/open"),
            copy: PathBuf::from("/usr/bin/pbcopy"),
            osascript: PathBuf::from("/usr/bin/osascript"),
            app_dirs: apps::system_dirs(std::env::var_os("HOME").map(PathBuf::from)),
        })
    }
}

/// The built-ins Valet implements.
#[derive(Debug, Clone)]
pub struct Provider {
    programs: Option<Programs>,
    history: Option<PathBuf>,
    /// Whether the host can send ⌘V after closing (the launcher can, the
    /// CLI cannot).
    paste: bool,
}

impl Provider {
    /// Built-ins using the system's programs.
    #[must_use]
    pub fn new() -> Self {
        Self {
            programs: Programs::system(),
            history: valet_core::config::data_dir().map(|dir| dir.join(clipboard::FILE_NAME)),
            paste: false,
        }
    }

    /// Built-ins using `programs` and no clipboard history.
    #[must_use]
    pub fn with_programs(programs: Programs) -> Self {
        Self {
            programs: Some(programs),
            history: None,
            paste: false,
        }
    }

    /// The same built-ins with the clipboard history at `path`.
    #[must_use]
    pub fn with_history(mut self, path: PathBuf) -> Self {
        self.history = Some(path);
        self
    }

    /// The same built-ins in a host that handles [`ActionOutcome::paste`].
    #[must_use]
    pub fn with_paste(mut self) -> Self {
        self.paste = true;
        self
    }

    /// The clipboard history file, if there is a data directory.
    #[must_use]
    pub fn history_path(&self) -> Option<&std::path::Path> {
        self.history.as_deref()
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

fn unsupported(name: &str) -> Failure {
    Failure::new(format!("builtin:{name} is not available on this platform"))
}

fn open_history(path: Option<PathBuf>) -> Result<clipboard::History, Failure> {
    let path =
        path.ok_or_else(|| Failure::new("clipboard history needs a data directory (set HOME)"))?;
    clipboard::History::open(&path)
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
    output(program, args, stdin).await.map(drop)
}

/// Runs `program` with `args`, writing `stdin` if given; returns its stdout.
async fn output(
    program: PathBuf,
    args: Vec<String>,
    stdin: Option<String>,
) -> Result<String, Failure> {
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
        .stdout(Stdio::piped())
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
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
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
    fn source(&self, name: &str, request: SourceRequest) -> BoxFuture<Result<Vec<Item>, Failure>> {
        let name = name.to_owned();
        let programs = self.programs.clone();
        let history = self.history.clone();
        Box::pin(async move {
            match name.as_str() {
                "apps" => {
                    let programs = programs.ok_or_else(|| unsupported(&name))?;
                    Ok(apps::list(&programs.app_dirs))
                }
                "clipboard" => {
                    let entries = open_history(history)?.entries()?;
                    Ok(clipboard::items(&entries, unix_now()))
                }
                "browser-tabs" => {
                    let programs = programs.ok_or_else(|| unsupported(&name))?;
                    let browser = tabs::browser(&request.args);
                    let listed = output(programs.osascript, tabs::list_args(&browser), None)
                        .await
                        .map_err(|failure| tabs::explain(failure, &browser))?;
                    tabs::parse(&listed, &browser)
                }
                _ => Err(not_available(&name)),
            }
        })
    }

    fn action(
        &self,
        name: &str,
        with: Option<String>,
        items: Vec<Item>,
    ) -> BoxFuture<Result<ActionOutcome, Failure>> {
        let name = name.to_owned();
        let programs = self.programs.clone();
        let history = self.history.clone();
        let can_paste = self.paste;
        Box::pin(async move {
            match name.as_str() {
                "paste" | "clipboard.paste" => {
                    if !can_paste {
                        return Err(Failure::new(format!(
                            "builtin:{name} works only in the launcher"
                        )));
                    }
                    let programs = programs.ok_or_else(|| unsupported(&name))?;
                    let text = if name == "paste" {
                        value(with, &items, |item| item.title.as_str())?
                    } else {
                        with.or_else(|| clipboard::text(&items))
                            .ok_or_else(|| Failure::new("no item to act on"))?
                    };
                    run(programs.copy, Vec::new(), Some(text)).await?;
                    return Ok(ActionOutcome::paste());
                }
                "clipboard.pin" | "clipboard.delete" => {
                    let history = open_history(history)?;
                    for id in clipboard::ids(&items)? {
                        if name == "clipboard.pin" {
                            history.toggle_pin(id)?;
                        } else {
                            history.delete(id)?;
                        }
                    }
                    return Ok(ActionOutcome::reload());
                }
                "clipboard.clear" => return clear_history(history.as_deref(), with.as_deref()),
                "clipboard.set" => {
                    let programs = programs.ok_or_else(|| unsupported(&name))?;
                    let text = with
                        .or_else(|| clipboard::text(&items))
                        .ok_or_else(|| Failure::new("no item to act on"))?;
                    run(programs.copy, Vec::new(), Some(text)).await?;
                    let mut outcome = ActionOutcome::close();
                    outcome.notifications.push("Copied".to_owned());
                    return Ok(outcome);
                }
                "tab.focus" | "tab.close" => {
                    let programs = programs.ok_or_else(|| unsupported(&name))?;
                    let first = items
                        .first()
                        .ok_or_else(|| Failure::new("no item to act on"))?;
                    let (browser, tab) = tabs::target(first)?;
                    if name == "tab.focus" {
                        run(programs.osascript, tabs::focus_args(&browser, &tab), None)
                            .await
                            .map_err(|failure| tabs::explain(failure, &browser))?;
                        return Ok(ActionOutcome::close());
                    }
                    let ids = items
                        .iter()
                        .map(|item| tabs::target(item).map(|(_, tab)| tab))
                        .collect::<Result<Vec<_>, _>>()?;
                    run(programs.osascript, tabs::close_args(&browser, ids), None)
                        .await
                        .map_err(|failure| tabs::explain(failure, &browser))?;
                    return Ok(ActionOutcome::reload());
                }
                "open" | "copy" | "reveal" | "app.open" | "app.reveal" | "app.quit" => {}
                _ => return Err(not_available(&name)),
            }
            let programs = programs.ok_or_else(|| unsupported(&name))?;
            let mut outcome = ActionOutcome::close();
            match name.as_str() {
                "open" | "app.open" => {
                    let target = value(with, &items, |item| item.id.as_str())?;
                    run(programs.open, vec![target], None).await?;
                }
                "reveal" | "app.reveal" => {
                    let target = value(with, &items, |item| item.id.as_str())?;
                    run(programs.open, vec!["-R".to_owned(), target], None).await?;
                }
                "app.quit" => {
                    let target = value(with, &items, |item| item.id.as_str())?;
                    run(programs.osascript, apps::quit_args(target), None).await?;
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

/// `clipboard.clear`: deletes the history `with` names (`all`, `5m`, …).
fn clear_history(history: Option<&Path>, with: Option<&str>) -> Result<ActionOutcome, Failure> {
    let scope = clipboard::ClearScope::parse(
        with.ok_or_else(|| Failure::new("clipboard.clear needs `with`: all, 5m, 15m, …"))?,
    )?;
    let history = open_history(history.map(Path::to_path_buf))?;
    let count = history.clear_scope(scope, valet_core::engine::unix_now())?;
    let mut outcome = ActionOutcome::reload();
    outcome.notifications.push(format!(
        "Cleared {} from {}",
        clipboard::entries_text(count),
        scope.describe()
    ));
    Ok(outcome)
}
