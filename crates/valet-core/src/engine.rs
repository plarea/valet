//! The headless launcher (`engine` spec, design §3.5).
//!
//! A [`Session`] is a synchronous state machine: input methods and
//! [`Event`]s change its state and return [`Effect`]s. A [`Driver`] executes
//! effects asynchronously and sends events back. The UI and `valet run` render
//! [`Session::view`].

mod driver;
mod preview;
mod root;
mod session;
mod view;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use serde_json::{Map, Value};

pub use driver::{Driver, run_until_settled, unix_now};
pub use session::Session;
pub use view::{
    Banner, Notice, NoticeKind, PaletteAction, PaletteView, PreviewBody, PreviewHeader,
    PreviewPane, Row, Section, StatusPart, View, ago,
};

use crate::cache::Cached;
use crate::config::ItemMapping;
use crate::item::Item;
use crate::protocol::{ActionResult, Invocation, RunError};

/// Identifies a frame of the navigation stack.
pub type FrameId = u64;

/// Debounce for sources that rerun on every query change.
pub const QUERY_DEBOUNCE: Duration = Duration::from_millis(150);

/// How long the selection must rest on an item before its preview program
/// runs (`preview-pane` spec).
pub const PREVIEW_DELAY: Duration = Duration::from_millis(100);

/// Rows included in a [`View`].
pub const VIEW_ROWS: usize = 100;

/// The frecency namespace for commands chosen from root search.
pub const ROOT_NAMESPACE: &str = "@root";

/// Where a frame's items stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceState {
    /// Nothing to load (root search, pushed action results).
    Idle,
    /// Running, no items yet.
    Loading,
    /// Running, items arriving.
    Streaming,
    /// Done.
    Ready {
        /// When the items were fetched, if they came from the cache.
        cached_at: Option<u64>,
    },
    /// Showing cached items while a run is in progress.
    Refreshing {
        /// When the cached items were fetched.
        cached_at: u64,
    },
    /// The run failed.
    Failed {
        /// What went wrong.
        failure: Failure,
        /// When the items still shown were fetched, if from the cache.
        cached_at: Option<u64>,
    },
}

/// Why a source or action failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Failure {
    /// One line, e.g. `plarea-repos exited with status 1`.
    pub summary: String,
    /// The end of the program's stderr; may be empty.
    pub stderr: String,
}

impl Failure {
    /// A failure without stderr.
    #[must_use]
    pub fn new(summary: impl Into<String>) -> Self {
        Self {
            summary: summary.into(),
            stderr: String::new(),
        }
    }

    /// The last non-empty stderr line.
    #[must_use]
    pub fn last_stderr_line(&self) -> Option<&str> {
        self.stderr
            .lines()
            .map(str::trim)
            .rfind(|line| !line.is_empty())
    }
}

impl From<RunError> for Failure {
    fn from(error: RunError) -> Self {
        match error {
            RunError::Failed {
                program,
                exit,
                stderr,
            } => Self {
                summary: format!("{program} {exit}"),
                stderr,
            },
            other => Self::new(other.to_string()),
        }
    }
}

/// Something the session needs done.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "a few per keystroke")]
pub enum Effect {
    /// Run a frame's source (after `delay`), replacing any earlier run.
    RunSource(SourceRun),
    /// Stop a frame's source run.
    Cancel {
        /// The frame.
        frame: FrameId,
    },
    /// Run an action.
    RunAction(ActionRun),
    /// Close the launcher.
    Close,
    /// Persist [`Session::frecency`].
    SaveFrecency,
    /// Re-resolve the plugin environment (`builtin:reload-environment`).
    ReloadEnvironment,
    /// Send ⌘V to the app that was active before the launcher; follows
    /// [`Effect::Close`] (`builtin:paste`).
    Paste,
    /// Run a preview program (after `delay`), replacing any earlier run.
    RunPreview(PreviewRun),
    /// Stop the preview run.
    CancelPreview,
}

/// A preview program run.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewRun {
    /// The frame whose item it previews.
    pub frame: FrameId,
    /// The item, written to stdin as `[item]`.
    pub item: Item,
    /// What to run.
    pub invocation: Invocation,
    /// Wait this long first (debounce).
    pub delay: Duration,
}

/// A source run.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceRun {
    /// The frame it fills.
    pub frame: FrameId,
    /// The frame's generation; events from older generations are ignored.
    pub generation: u64,
    /// The command id.
    pub command: String,
    /// Wait this long first (debounce).
    pub delay: Duration,
    /// What to run.
    pub kind: SourceRunKind,
    /// Serve from and store into the cache.
    pub cache: Option<CachePolicy>,
}

/// What a source run executes.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "one per run")]
pub enum SourceRunKind {
    /// A program printing items, or raw JSON when `mapping` is set.
    Exec {
        /// The run.
        invocation: Invocation,
        /// Maps raw JSON to items.
        mapping: Option<ItemMapping>,
    },
    /// A built-in source.
    Builtin {
        /// Its name, without `builtin:`.
        name: String,
        /// Request details.
        request: SourceRequest,
    },
}

/// How a source run uses the cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachePolicy {
    /// The cache key (see [`crate::cache::key`]).
    pub key: String,
    /// Cached items younger than this are fresh and the source is not run.
    pub ttl: Duration,
    /// Run even if the cache is fresh (retry).
    pub force: bool,
}

/// What a built-in source is asked for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SourceRequest {
    /// The command id.
    pub command: String,
    /// The query, for query sources.
    pub query: Option<String>,
    /// Arguments.
    pub args: Map<String, Value>,
}

/// An action run.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionRun {
    /// The frame it was started from.
    pub frame: FrameId,
    /// The action's name.
    pub name: String,
    /// What to run.
    pub kind: ActionRunKind,
    /// The selected items.
    pub items: Vec<Item>,
}

/// What an action run executes.
#[derive(Debug, Clone, PartialEq)]
pub enum ActionRunKind {
    /// A program with the items on stdin.
    Exec {
        /// The run.
        invocation: Invocation,
    },
    /// A built-in action.
    Builtin {
        /// Its name, without `builtin:`.
        name: String,
        /// The rendered `with` value.
        with: Option<String>,
    },
}

/// What came of an action.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionOutcome {
    /// Close, stay, or push items.
    pub result: ActionResult,
    /// Messages to show.
    pub notifications: Vec<String>,
    /// A new query for the current frame.
    pub set_query: Option<String>,
    /// Rerun the frame's source (built-in actions that change it, e.g.
    /// deleting a clipboard entry).
    pub reload: bool,
    /// Close, then paste the clipboard into the previous app.
    pub paste: bool,
}

impl ActionOutcome {
    /// Close the launcher.
    #[must_use]
    pub fn close() -> Self {
        Self {
            result: ActionResult::Close,
            notifications: Vec::new(),
            set_query: None,
            reload: false,
            paste: false,
        }
    }

    /// Close the launcher and paste.
    #[must_use]
    pub fn paste() -> Self {
        Self {
            paste: true,
            ..Self::close()
        }
    }

    /// Stay open and reload the list.
    #[must_use]
    pub fn reload() -> Self {
        Self {
            result: ActionResult::Stay,
            reload: true,
            ..Self::close()
        }
    }
}

/// Something that happened to a run.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Cached items were found.
    Cached {
        /// The frame.
        frame: FrameId,
        /// Its generation.
        generation: u64,
        /// The items and their age.
        cached: Cached,
        /// Whether they are fresh, so no run follows.
        fresh: bool,
    },
    /// Items were read.
    Items {
        /// The frame.
        frame: FrameId,
        /// Its generation.
        generation: u64,
        /// The new items, in order.
        items: Vec<Item>,
    },
    /// The source run ended.
    SourceDone {
        /// The frame.
        frame: FrameId,
        /// Its generation.
        generation: u64,
        /// When it finished (Unix seconds), or why it failed.
        result: Result<u64, Failure>,
    },
    /// A preview program ended.
    PreviewDone {
        /// The frame whose item it previewed.
        frame: FrameId,
        /// The item's id.
        item: String,
        /// The preview object, or why there is none.
        result: Result<Map<String, Value>, Failure>,
    },
    /// An action ended.
    ActionDone {
        /// The frame it was started from.
        frame: FrameId,
        /// The action's name.
        name: String,
        /// What came of it.
        result: Result<ActionOutcome, Failure>,
    },
}

/// A boxed, sendable future.
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

/// Implements built-in sources and actions (`valet-builtins`).
pub trait Builtins: Send + Sync {
    /// Runs built-in source `name`.
    fn source(&self, name: &str, request: SourceRequest) -> BoxFuture<Result<Vec<Item>, Failure>>;

    /// Runs built-in action `name` on `items`.
    fn action(
        &self,
        name: &str,
        with: Option<String>,
        items: Vec<Item>,
    ) -> BoxFuture<Result<ActionOutcome, Failure>>;
}

/// No built-ins: every one fails with "not available yet".
#[derive(Debug, Clone, Copy, Default)]
pub struct NoBuiltins;

fn not_available(name: &str) -> Failure {
    Failure::new(format!("builtin:{name} is not available yet"))
}

impl Builtins for NoBuiltins {
    fn source(&self, name: &str, _: SourceRequest) -> BoxFuture<Result<Vec<Item>, Failure>> {
        let failure = not_available(name);
        Box::pin(async move { Err(failure) })
    }

    fn action(
        &self,
        name: &str,
        _: Option<String>,
        _: Vec<Item>,
    ) -> BoxFuture<Result<ActionOutcome, Failure>> {
        let failure = not_available(name);
        Box::pin(async move { Err(failure) })
    }
}

/// Shared built-ins.
pub type SharedBuiltins = Arc<dyn Builtins>;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;
