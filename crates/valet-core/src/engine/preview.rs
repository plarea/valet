//! The details pane: when it shows, running preview programs for the
//! selection, and what it shows (`preview-pane` spec, design D3, D4).

use std::collections::HashSet;
use std::path::Path;

use serde_json::{Map, Value};

use super::session::{FrameKind, Session, render_all};
use super::view::{PreviewBody, PreviewHeader, PreviewPane};
use super::{Effect, Failure, FrameId, PREVIEW_DELAY, PreviewRun, SourceState};
use crate::config::PreviewProgram;
use crate::item::Item;
use crate::preview::{Body, Preview, image_url, markdown_html};
use crate::protocol::Invocation;

/// The details pane's state that outlives a frame.
#[derive(Debug, Clone)]
pub(super) struct PreviewState {
    /// Whether the pane is shown in lists that can preview (⌘Y).
    shown: bool,
    /// The preview run in progress: its frame and item id.
    running: Option<(FrameId, String)>,
    /// Commands whose lists have had items with a `preview`, so they open
    /// with the pane before their items arrive.
    remembered: HashSet<String>,
}

impl PreviewState {
    /// The state at startup; `shown` is the `preview` setting.
    pub(super) fn new(shown: bool) -> Self {
        Self {
            shown,
            running: None,
            remembered: HashSet::new(),
        }
    }

    /// Forgets the run in progress; true if there was one to cancel.
    pub(super) fn stop(&mut self) -> bool {
        self.running.take().is_some()
    }
}

/// A preview program's result for one item.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PreviewEntry {
    /// Running.
    Loading,
    /// The preview object it printed.
    Ready(Map<String, Value>),
    /// Why there is none.
    Failed(Failure),
}

impl Session {
    /// The top frame's command's preview program.
    fn preview_program(&self) -> Option<&PreviewProgram> {
        self.top()
            .kind
            .command()
            .and_then(|id| self.config.command(id))
            .and_then(|command| command.preview.as_ref())
    }

    /// Whether the top frame can show a preview: it is not root search, and
    /// its command has a preview program or one of its items a `preview`.
    /// While it loads, a command whose items had previews before counts,
    /// so a list opened by hotkey appears at its final width.
    #[must_use]
    pub fn can_preview(&self) -> bool {
        let frame = self.top();
        if matches!(frame.kind, FrameKind::Root) {
            return false;
        }
        let loading = matches!(frame.state, SourceState::Loading | SourceState::Streaming);
        self.preview_program().is_some()
            || frame.items.iter().any(|item| item.preview.is_some())
            || (loading
                && frame
                    .kind
                    .command()
                    .is_some_and(|command| self.preview.remembered.contains(command)))
    }

    /// Remembers that `frame`'s command lists items with previews.
    pub(super) fn note_previews(&mut self, frame: FrameId) {
        let Some(target) = self.stack.iter().find(|target| target.id == frame) else {
            return;
        };
        if let Some(command) = target.kind.command()
            && !self.preview.remembered.contains(command)
            && target.items.iter().any(|item| item.preview.is_some())
        {
            self.preview.remembered.insert(command.to_owned());
        }
    }

    /// Whether the details pane is shown.
    #[must_use]
    pub fn preview_shown(&self) -> bool {
        self.preview.shown && self.can_preview()
    }

    /// Shows or hides the details pane (`cmd+y`).
    pub fn toggle_preview(&mut self) -> Vec<Effect> {
        self.preview.shown = !self.preview.shown;
        self.sync_preview()
    }

    /// Starts or stops the preview program for the current selection. The
    /// launcher calls this after every input and event.
    pub fn sync_preview(&mut self) -> Vec<Effect> {
        let wanted = self.wanted_preview();
        let wanted_key = wanted
            .as_ref()
            .map(|(frame, item)| (*frame, item.id.as_str().to_owned()));
        if wanted_key == self.preview.running {
            return Vec::new();
        }
        let mut effects = Vec::new();
        if let Some((frame, id)) = self.preview.running.take() {
            // The cancelled run's item runs again when it is selected again.
            if let Some(target) = self.stack.iter_mut().find(|target| target.id == frame)
                && target.previews.get(&id) == Some(&PreviewEntry::Loading)
            {
                target.previews.remove(&id);
            }
            if wanted.is_none() {
                effects.push(Effect::CancelPreview);
            }
        }
        let Some((frame, item)) = wanted else {
            return effects;
        };
        let id = item.id.as_str().to_owned();
        match self.preview_invocation(&item) {
            Ok(invocation) => {
                self.top_mut()
                    .previews
                    .insert(id.clone(), PreviewEntry::Loading);
                self.preview.running = Some((frame, id));
                effects.push(Effect::RunPreview(PreviewRun {
                    frame,
                    item,
                    invocation,
                    delay: PREVIEW_DELAY,
                }));
            }
            Err(failure) => {
                self.top_mut()
                    .previews
                    .insert(id, PreviewEntry::Failed(failure));
                if !effects.contains(&Effect::CancelPreview) {
                    effects.push(Effect::CancelPreview);
                }
            }
        }
        effects
    }

    /// The selected item when its preview program should be running.
    fn wanted_preview(&self) -> Option<(FrameId, Item)> {
        if !self.preview_shown() {
            return None;
        }
        self.preview_program()?;
        let item = self.selected_item()?;
        if inline(item).is_some_and(|preview| !preview.is_empty()) {
            return None;
        }
        let frame = self.top();
        match frame.previews.get(item.id.as_str()) {
            None | Some(PreviewEntry::Loading) => Some((frame.id, item.clone())),
            Some(_) => None,
        }
    }

    fn preview_invocation(&self, item: &Item) -> Result<Invocation, Failure> {
        let program = self
            .preview_program()
            .ok_or_else(|| Failure::new("no preview program"))?;
        let context = serde_json::to_value(item).unwrap_or(Value::Null);
        let rendered = render_all(&program.argv, &context, "preview.exec")?;
        let command = self.top().kind.command().unwrap_or_default().to_owned();
        let args = match &self.top().kind {
            FrameKind::Source { args, .. } => args.clone(),
            _ => self
                .config
                .command(&command)
                .map_or_default(|command| command.args.clone()),
        };
        let (env, context) = self.plugin_context(&command, args);
        let mut invocation = Invocation::preview(rendered, env, context);
        if let Some(timeout) = program.timeout {
            invocation.timeout = timeout;
        }
        Ok(invocation)
    }

    /// Applies a finished preview run.
    pub(super) fn preview_done(
        &mut self,
        frame: FrameId,
        item: String,
        result: Result<Map<String, Value>, Failure>,
    ) {
        if self.preview.running.as_ref() == Some(&(frame, item.clone())) {
            self.preview.running = None;
        }
        if let Some(target) = self.stack.iter_mut().find(|target| target.id == frame) {
            let entry = match result {
                Ok(object) => PreviewEntry::Ready(object),
                Err(failure) => PreviewEntry::Failed(failure),
            };
            target.previews.insert(item, entry);
        }
    }

    /// Forgets the selected item's failed preview so it runs again; false if
    /// it did not fail.
    pub(super) fn forget_failed_preview(&mut self) -> bool {
        if !self.preview_shown() {
            return false;
        }
        let Some(id) = self.selected_item().map(|item| item.id.as_str().to_owned()) else {
            return false;
        };
        let frame = self.top_mut();
        if matches!(frame.previews.get(&id), Some(PreviewEntry::Failed(_))) {
            frame.previews.remove(&id);
            true
        } else {
            false
        }
    }

    /// The selected item's failed preview's stderr, for "Open log".
    #[must_use]
    pub fn preview_log(&self) -> Option<String> {
        match self.preview_pane()? {
            PreviewPane::Failed { log, .. } => Some(log),
            _ => None,
        }
    }

    /// What the details pane shows, or `None` when it is hidden.
    pub(super) fn preview_pane(&self) -> Option<PreviewPane> {
        if !self.preview_shown() {
            return None;
        }
        let Some(item) = self.selected_item() else {
            return Some(PreviewPane::Empty {
                message: None,
                meta: Vec::new(),
            });
        };
        let own = inline(item).unwrap_or_default();
        let Some(program) = self.preview_program().filter(|_| own.is_empty()) else {
            return Some(ready(item, &own));
        };
        Some(match self.top().previews.get(item.id.as_str()) {
            None | Some(PreviewEntry::Loading) => PreviewPane::Loading {
                program: program_name(program),
            },
            Some(PreviewEntry::Ready(object)) => {
                let mut preview = Preview::parse(object);
                if preview.meta.is_empty() {
                    preview.meta = own.meta;
                }
                ready(item, &preview)
            }
            Some(PreviewEntry::Failed(failure)) => PreviewPane::Failed {
                title: "Preview failed".to_owned(),
                message: format!("{}.", failure.summary),
                detail: failure.last_stderr_line().map(str::to_owned),
                log: failure.stderr.clone(),
                meta: own.meta,
            },
        })
    }
}

/// The item's own `preview`, parsed.
fn inline(item: &Item) -> Option<Preview> {
    item.preview.as_ref().map(Preview::parse)
}

/// The pane for a parsed preview: its content, or "No preview".
fn ready(item: &Item, preview: &Preview) -> PreviewPane {
    let body = preview.body.as_ref().and_then(|body| match body {
        Body::Image(path) => image_url(path).map(|url| PreviewBody::Image { url }),
        Body::Markdown(markdown) => Some(PreviewBody::Markdown {
            html: markdown_html(markdown),
        }),
        Body::Text(text) => Some(PreviewBody::Text { text: text.clone() }),
    });
    let header = preview.url.as_ref().map(|url| PreviewHeader {
        title: item.title.clone(),
        url: url.clone(),
        icon: item.icon.clone(),
    });
    if body.is_none() && header.is_none() {
        return PreviewPane::Empty {
            message: preview.message.clone(),
            meta: preview.meta.clone(),
        };
    }
    PreviewPane::Ready {
        header,
        body,
        meta: preview.meta.clone(),
    }
}

/// The program's file name, e.g. `readme-preview`.
fn program_name(program: &PreviewProgram) -> String {
    program.argv.first().map_or_else(String::new, |first| {
        let text = first.as_str();
        Path::new(text).file_name().map_or_else(
            || text.to_owned(),
            |name| name.to_string_lossy().into_owned(),
        )
    })
}
