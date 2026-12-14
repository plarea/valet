//! The launcher's state: navigation stack, queries, selection, actions.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::preview::PreviewEntry;
use super::view::{Notice, NoticeKind};
use super::{
    ActionOutcome, ActionRun, ActionRunKind, CachePolicy, Effect, Event, Failure, FrameId,
    QUERY_DEBOUNCE, ROOT_NAMESPACE, SourceRequest, SourceRun, SourceRunKind, SourceState,
};
use crate::builtins::{self, Kind};
use crate::cache;
use crate::config::{
    Action, ActionKind, Command, Config, EscapeMode, KeyChord, Quicklink, RootOrder, Source,
};
use crate::frecency::Frecency;
use crate::item::{Item, ItemId};
use crate::matcher::fuzzy;
use crate::protocol::{ActionResult, Context, Env, Invocation};
use crate::ranking::{Candidate, Ranked, rank};
use crate::template::Template;

/// One level of the navigation stack.
#[derive(Debug, Clone)]
pub(super) struct Frame {
    pub(super) id: FrameId,
    pub(super) generation: u64,
    pub(super) kind: FrameKind,
    /// Breadcrumbs up to and including this frame.
    pub(super) crumbs: Vec<String>,
    pub(super) query: String,
    pub(super) selected: usize,
    pub(super) items: Vec<Item>,
    /// Items of a run that will replace `items` when it succeeds.
    pub(super) pending: Option<Vec<Item>>,
    pub(super) ranked: Vec<Ranked>,
    pub(super) state: SourceState,
    /// Preview program results by item id, kept while the frame is open.
    pub(super) previews: HashMap<String, PreviewEntry>,
}

/// What a frame lists.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant, reason = "a handful of frames per session")]
pub(super) enum FrameKind {
    /// The configured commands.
    Root,
    /// A source's items.
    Source {
        command: String,
        label: String,
        source: Source,
        args: Map<String, Value>,
    },
    /// Items an action printed.
    Items { command: String, label: String },
}

impl FrameKind {
    pub(super) fn command(&self) -> Option<&str> {
        match self {
            Self::Root => None,
            Self::Source { command, .. } | Self::Items { command, .. } => Some(command),
        }
    }

    pub(super) fn label(&self) -> Option<&str> {
        match self {
            Self::Root => None,
            Self::Source { label, .. } | Self::Items { label, .. } => Some(label),
        }
    }

    fn is_query_source(&self) -> bool {
        matches!(self, Self::Source { source: Source::Exec(exec), .. } if exec.query)
    }
}

/// The action palette (`cmd+k`).
#[derive(Debug, Clone, Default)]
pub(super) struct Palette {
    pub(super) query: String,
    pub(super) selected: usize,
}

/// A launcher session.
#[derive(Debug, Clone)]
pub struct Session {
    pub(super) config: Arc<Config>,
    pub(super) env: Env,
    pub(super) plugin_cache: Option<PathBuf>,
    pub(super) frecency: Frecency,
    pub(super) stack: Vec<Frame>,
    next_id: FrameId,
    pub(super) palette: Option<Palette>,
    pub(super) notice: Option<Notice>,
    actions_in_flight: usize,
    /// The actions of an app selected in root search.
    root_actions: Vec<Action>,
    /// Whether the details pane is shown in lists that can preview (⌘Y).
    pub(super) preview_on: bool,
    /// The preview run in progress: its frame and item id.
    pub(super) preview_run: Option<(FrameId, String)>,
    /// Commands whose lists have had items with a `preview`, so they open
    /// with the pane before their items arrive.
    pub(super) previewing: std::collections::HashSet<String>,
}

/// A row in root search.
#[derive(Debug, Clone, Copy)]
pub(super) enum RootEntry<'a> {
    /// A command.
    Command(&'a Command),
    /// A quicklink and its index in the config.
    Quicklink(usize, &'a Quicklink),
    /// An installed app.
    App(&'a Item),
}

impl Session {
    /// A session in root search. `plugin_cache` is the directory under
    /// which each command gets its `VALET_CACHE_DIR`.
    #[must_use]
    pub fn new(
        config: Arc<Config>,
        env: Env,
        frecency: Frecency,
        plugin_cache: Option<PathBuf>,
        now: u64,
    ) -> Self {
        let config_preview = config.preview;
        let mut session = Self {
            config,
            env,
            plugin_cache,
            frecency,
            stack: Vec::new(),
            next_id: 0,
            palette: None,
            notice: None,
            actions_in_flight: 0,
            root_actions: crate::config::default_actions("apps"),
            preview_on: config_preview,
            preview_run: None,
            previewing: std::collections::HashSet::new(),
        };
        let root = session.new_frame(FrameKind::Root, Vec::new(), String::new());
        session.stack.push(root);
        session.rerank(now);
        session
    }

    /// The effects that load root search's apps (when `apps_in_root` is
    /// on). The launcher calls this once after [`Self::new`].
    pub fn start(&mut self) -> Vec<Effect> {
        if !self.config.apps_in_root {
            return Vec::new();
        }
        let root = &mut self.stack[0];
        root.generation += 1;
        root.items.clear();
        root.pending = None;
        root.state = SourceState::Loading;
        vec![Effect::RunSource(SourceRun {
            frame: root.id,
            generation: root.generation,
            command: ROOT_NAMESPACE.to_owned(),
            delay: Duration::ZERO,
            kind: SourceRunKind::Builtin {
                name: "apps".to_owned(),
                request: SourceRequest {
                    command: ROOT_NAMESPACE.to_owned(),
                    query: None,
                    args: serde_json::Map::new(),
                },
            },
            cache: None,
        })]
    }

    /// Recorded uses, for saving after [`Effect::SaveFrecency`].
    #[must_use]
    pub fn frecency(&self) -> &Frecency {
        &self.frecency
    }

    /// Replaces the plugin environment (after reloading it).
    pub fn set_env(&mut self, env: Env) {
        self.env = env;
    }

    /// The configuration.
    #[must_use]
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Whether no source or action is running.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.actions_in_flight == 0
            && self.stack.iter().all(|frame| {
                !matches!(
                    frame.state,
                    SourceState::Loading | SourceState::Streaming | SourceState::Refreshing { .. }
                )
            })
    }

    /// Whether the top frame is root search.
    #[must_use]
    pub fn at_root(&self) -> bool {
        self.stack.len() == 1
    }

    fn new_frame(&mut self, kind: FrameKind, crumbs: Vec<String>, query: String) -> Frame {
        self.next_id += 1;
        Frame {
            id: self.next_id,
            generation: 0,
            kind,
            crumbs,
            query,
            selected: 0,
            items: Vec::new(),
            pending: None,
            ranked: Vec::new(),
            state: SourceState::Idle,
            previews: HashMap::new(),
        }
    }

    pub(super) fn top(&self) -> &Frame {
        self.stack.last().expect("the root frame is never popped")
    }

    pub(super) fn top_mut(&mut self) -> &mut Frame {
        self.stack
            .last_mut()
            .expect("the root frame is never popped")
    }

    fn frame_mut(&mut self, id: FrameId, generation: u64) -> Option<&mut Frame> {
        self.stack
            .iter_mut()
            .find(|frame| frame.id == id && frame.generation == generation)
    }

    // ----- ranking -------------------------------------------------------

    /// Re-ranks the top frame for its query.
    fn rerank(&mut self, now: u64) {
        let index = self.stack.len() - 1;
        self.rerank_frame(index, now);
    }

    /// Root search's ranking (`root_order`).
    fn rank_root(&self, now: u64) -> Vec<Ranked> {
        match self.config.root_order {
            RootOrder::Use => self.rank_root_by_use(now),
            RootOrder::Kind => self.rank_root_by_kind(now),
        }
    }

    /// Ranking by kind: commands, then (with a query) the active quicklink
    /// or matching quicklinks, then matching apps.
    fn rank_root_by_kind(&self, now: u64) -> Vec<Ranked> {
        let active = self.active_quicklink().map(|(link, _)| link);
        let frame = &self.stack[0];
        let keywords: Vec<Vec<String>> = self
            .config
            .commands
            .iter()
            .map(|command| command.keyword.iter().cloned().collect())
            .collect();
        let candidates: Vec<Candidate<'_>> = self
            .config
            .commands
            .iter()
            .zip(&keywords)
            .map(|(command, keywords)| Candidate {
                title: &command.name,
                keywords,
                frecency: self.frecency.value(ROOT_NAMESPACE, &command.id, now),
            })
            .collect();
        let mut ranked = rank(&candidates, &frame.query);
        if !frame.query.is_empty() {
            let commands = self.config.commands.len();
            if let Some(link) = active {
                // `npm react`: the keyword search goes first.
                ranked.insert(
                    0,
                    Ranked {
                        index: commands + link,
                        positions: Vec::new(),
                        score: f64::MAX,
                    },
                );
            } else {
                let keywords: Vec<Vec<String>> = self
                    .config
                    .quicklinks
                    .iter()
                    .map(|link| vec![link.keyword.clone()])
                    .collect();
                let links: Vec<Candidate<'_>> = self
                    .config
                    .quicklinks
                    .iter()
                    .zip(&keywords)
                    .map(|(link, keywords)| Candidate {
                        title: &link.name,
                        keywords,
                        frecency: self
                            .frecency
                            .value(ROOT_NAMESPACE, &link.frecency_id(), now),
                    })
                    .collect();
                ranked.extend(rank(&links, &frame.query).into_iter().map(|mut link| {
                    link.index += commands;
                    link
                }));
            }
            let offset = commands + self.config.quicklinks.len();
            let apps: Vec<Candidate<'_>> = frame
                .items
                .iter()
                .map(|item| Candidate {
                    title: &item.title,
                    keywords: &item.keywords,
                    frecency: self.frecency.value(ROOT_NAMESPACE, item.id.as_str(), now),
                })
                .collect();
            ranked.extend(rank(&apps, &frame.query).into_iter().map(|mut app| {
                app.index += offset;
                app
            }));
        }
        ranked
    }

    fn rerank_frame(&mut self, index: usize, now: u64) {
        let frame = &self.stack[index];
        let ranked = match &frame.kind {
            FrameKind::Root => self.rank_root(now),
            kind if kind.is_query_source() => frame
                .items
                .iter()
                .enumerate()
                .map(|(index, item)| Ranked {
                    index,
                    positions: fuzzy(&frame.query, &item.title)
                        .map_or_else(Vec::new, |found| found.positions),
                    score: 0.0,
                })
                .collect(),
            kind => {
                let command = kind.command().unwrap_or_default();
                let candidates: Vec<Candidate<'_>> = frame
                    .items
                    .iter()
                    .map(|item| Candidate {
                        title: &item.title,
                        keywords: &item.keywords,
                        frecency: self.frecency.value(command, item.id.as_str(), now),
                    })
                    .collect();
                rank(&candidates, &frame.query)
            }
        };
        let frame = &mut self.stack[index];
        frame.ranked = ranked;
        frame.selected = frame.selected.min(frame.ranked.len().saturating_sub(1));
    }

    /// The selected item of the top frame; in root search, the selected
    /// app (commands are not items).
    #[must_use]
    pub fn selected_item(&self) -> Option<&Item> {
        let frame = self.top();
        let ranked = frame.ranked.get(frame.selected)?;
        if matches!(frame.kind, FrameKind::Root) {
            return match self.root_entry(ranked.index)? {
                RootEntry::App(item) => Some(item),
                _ => None,
            };
        }
        frame.items.get(ranked.index)
    }

    fn selected_root_entry(&self) -> Option<RootEntry<'_>> {
        let frame = self.top();
        if !matches!(frame.kind, FrameKind::Root) {
            return None;
        }
        self.root_entry(frame.ranked.get(frame.selected)?.index)
    }

    fn selected_command(&self) -> Option<&Command> {
        match self.selected_root_entry()? {
            RootEntry::Command(command) => Some(command),
            _ => None,
        }
    }

    /// What index `index` in root search refers to: commands come first, then
    /// quicklinks, then apps.
    pub(super) fn root_entry(&self, index: usize) -> Option<RootEntry<'_>> {
        let commands = self.config.commands.len();
        let links = self.config.quicklinks.len();
        if index < commands {
            self.config.commands.get(index).map(RootEntry::Command)
        } else if index < commands + links {
            Some(RootEntry::Quicklink(
                index - commands,
                &self.config.quicklinks[index - commands],
            ))
        } else {
            self.stack[0]
                .items
                .get(index - commands - links)
                .map(RootEntry::App)
        }
    }

    /// The quicklink whose keyword starts the root query (`npm react`), and
    /// the trimmed term after it.
    pub(super) fn active_quicklink(&self) -> Option<(usize, &str)> {
        let (keyword, term) = self.stack[0].query.split_once(' ')?;
        let index = self
            .config
            .quicklinks
            .iter()
            .position(|link| link.keyword == keyword)?;
        Some((index, term.trim()))
    }

    /// Shows root search with `<keyword> ` typed (a quicklink hotkey).
    pub fn start_quicklink(&mut self, keyword: &str, now: u64) -> Vec<Effect> {
        let mut effects = self.reset(now);
        effects.extend(self.set_query(&format!("{keyword} "), now));
        effects
    }

    /// Enter on a quicklink: open its URL, or type its keyword when it still
    /// needs a term.
    fn run_quicklink(&mut self, index: usize, now: u64) -> Vec<Effect> {
        let Some(link) = self.config.quicklinks.get(index).cloned() else {
            return Vec::new();
        };
        let term = self
            .active_quicklink()
            .filter(|(active, _)| *active == index)
            .map(|(_, term)| term.to_owned());
        let url = match (link.takes_query(), term) {
            (false, _) => link.url_for(""),
            (true, Some(term)) if !term.is_empty() => link.url_for(&term),
            (true, Some(_)) => return Vec::new(),
            (true, None) => return self.set_query(&format!("{} ", link.keyword), now),
        };
        let Some(id) = ItemId::new(url.clone()) else {
            return Vec::new();
        };
        self.frecency
            .record(ROOT_NAMESPACE, &link.frecency_id(), now);
        self.actions_in_flight += 1;
        vec![
            Effect::SaveFrecency,
            Effect::RunAction(ActionRun {
                frame: self.stack[0].id,
                name: link.name.clone(),
                kind: ActionRunKind::Builtin {
                    name: "open".to_owned(),
                    with: Some(url),
                },
                items: vec![Item::new(id, link.name)],
            }),
        ]
    }

    // ----- input ---------------------------------------------------------

    /// Sets the query of the top frame (or of the palette when it is open).
    pub fn set_query(&mut self, query: &str, now: u64) -> Vec<Effect> {
        if let Some(palette) = &mut self.palette {
            query.clone_into(&mut palette.query);
            palette.selected = 0;
            return Vec::new();
        }
        self.notice = None;
        if self.at_root()
            && let Some(keyword) = query.strip_suffix(' ')
            && let Some(command) = self
                .config
                .commands
                .iter()
                .find(|command| command.keyword.as_deref() == Some(keyword))
        {
            let id = command.id.clone();
            self.top_mut().query.clear();
            return self.open_command(&id, "", now);
        }
        let frame = self.top_mut();
        if frame.query == query {
            return Vec::new();
        }
        query.clone_into(&mut frame.query);
        frame.selected = 0;
        if frame.kind.is_query_source() {
            let index = self.stack.len() - 1;
            return self.start_source(index, QUERY_DEBOUNCE, false);
        }
        self.rerank(now);
        Vec::new()
    }

    /// Moves the selection by `delta` rows, stopping at either end.
    pub fn move_selection(&mut self, delta: isize) {
        if let Some(palette) = &mut self.palette {
            let count = palette_count(&self.config, &self.stack, palette);
            palette.selected = step(palette.selected, delta, count);
            return;
        }
        let frame = self.top_mut();
        frame.selected = step(frame.selected, delta, frame.ranked.len());
    }

    /// Selects the item with `id` in the top frame's results; false if it is
    /// not among them.
    pub fn select_id(&mut self, id: &str) -> bool {
        let frame = self.top_mut();
        let found = frame.ranked.iter().position(|ranked| {
            frame
                .items
                .get(ranked.index)
                .is_some_and(|item| item.id.as_str() == id)
        });
        if let Some(index) = found {
            frame.selected = index;
        }
        found.is_some()
    }

    /// Selects row `index`, clamped.
    pub fn select(&mut self, index: usize) {
        let frame = self.top_mut();
        frame.selected = index.min(frame.ranked.len().saturating_sub(1));
    }

    /// Enter: open the selected command, or run the Enter action (or the
    /// palette's selected action).
    pub fn enter(&mut self, now: u64) -> Vec<Effect> {
        if let Some(palette) = self.palette.clone() {
            let index = self
                .palette_actions(&palette.query)
                .get(palette.selected)
                .map(|(index, _)| *index);
            return index.map_or_else(Vec::new, |index| self.run_action(index, now));
        }
        self.learn_root_choice(now);
        if let Some(RootEntry::Quicklink(index, _)) = self.selected_root_entry() {
            return self.run_quicklink(index, now);
        }
        if self.at_root() && self.selected_item().is_none() {
            let query = String::new();
            return self.open_selected_command(&query, now);
        }
        self.run_key(&KeyChord::enter(), now).unwrap_or_default()
    }

    /// Tab in root search: open the selected command with the query.
    pub fn tab(&mut self, now: u64) -> Vec<Effect> {
        if !self.at_root() || self.palette.is_some() {
            return Vec::new();
        }
        self.learn_root_choice(now);
        if let Some(RootEntry::Quicklink(_, link)) = self.selected_root_entry() {
            let query = format!("{} ", link.keyword);
            return self.set_query(&query, now);
        }
        let query = self.top().query.clone();
        self.open_selected_command(&query, now)
    }

    fn open_selected_command(&mut self, query: &str, now: u64) -> Vec<Effect> {
        let Some(id) = self.selected_command().map(|command| command.id.clone()) else {
            return Vec::new();
        };
        self.top_mut().query.clear();
        self.open_command(&id, query, now)
    }

    /// Runs the action bound to `key`, if the top frame has one.
    pub fn key(&mut self, key: &KeyChord, now: u64) -> Option<Vec<Effect>> {
        if self
            .actions()
            .iter()
            .any(|action| action.keys.contains(key))
        {
            self.learn_root_choice(now);
        }
        self.run_key(key, now)
    }

    fn run_key(&mut self, key: &KeyChord, now: u64) -> Option<Vec<Effect>> {
        let index = self
            .actions()
            .iter()
            .position(|action| action.keys.contains(key))?;
        Some(self.run_action(index, now))
    }

    /// Escape: close the palette, clear the query, go back, or close.
    ///
    /// # Panics
    ///
    /// Never: the root frame is not popped.
    pub fn escape(&mut self, now: u64) -> Vec<Effect> {
        if self.palette.take().is_some() {
            return Vec::new();
        }
        self.notice = None;
        if self.config.escape == EscapeMode::Close {
            return vec![Effect::Close];
        }
        if !self.top().query.is_empty() {
            return self.set_query("", now);
        }
        if self.at_root() {
            return vec![Effect::Close];
        }
        let frame = self.stack.pop().expect("not at root");
        // Frecency may have changed while the frame was open.
        self.rerank(now);
        vec![Effect::Cancel { frame: frame.id }]
    }

    /// Returns to root search with an empty query, as when the launcher
    /// hides; cancels the runs of the frames it closes.
    pub fn reset(&mut self, now: u64) -> Vec<Effect> {
        self.palette = None;
        self.notice = None;
        let mut effects: Vec<Effect> = self
            .stack
            .drain(1..)
            .map(|frame| Effect::Cancel { frame: frame.id })
            .collect();
        if self.preview_run.take().is_some() {
            effects.push(Effect::CancelPreview);
        }
        self.stack[0].query.clear();
        self.stack[0].selected = 0;
        self.rerank(now);
        effects
    }

    /// Shows `message` as a notice until the next input.
    pub fn notify(&mut self, kind: NoticeKind, message: impl Into<String>) {
        self.notice = Some(Notice {
            kind,
            message: message.into(),
        });
    }

    /// Reruns the top frame's source, ignoring a fresh cache, or the selected
    /// item's failed preview when the source did not fail (`cmd+r`).
    pub fn retry(&mut self) -> Vec<Effect> {
        if !matches!(self.top().state, SourceState::Failed { .. }) && self.forget_failed_preview() {
            self.notice = None;
            return self.sync_preview();
        }
        if !matches!(self.top().kind, FrameKind::Source { .. }) {
            return Vec::new();
        }
        self.notice = None;
        let index = self.stack.len() - 1;
        self.start_source(index, Duration::ZERO, true)
    }

    /// Opens or closes the action palette.
    pub fn toggle_palette(&mut self) {
        if self.palette.take().is_none() && !self.actions().is_empty() {
            self.palette = Some(Palette::default());
        }
    }

    /// Whether the palette is open.
    #[must_use]
    pub fn palette_open(&self) -> bool {
        self.palette.is_some()
    }

    // ----- commands and sources -------------------------------------------

    /// Opens command `id` with `query`, as from root search or its
    /// hotkey. Unknown ids do nothing.
    pub fn open_command(&mut self, id: &str, query: &str, now: u64) -> Vec<Effect> {
        let config = Arc::clone(&self.config);
        let Some(command) = config.command(id) else {
            return Vec::new();
        };
        self.palette = None;
        self.notice = None;
        self.frecency.record(ROOT_NAMESPACE, id, now);
        // Opening from a hotkey starts over from the root.
        self.stack.truncate(1);
        let Some(source) = command.source.clone() else {
            return self.run_direct_action(command, now);
        };
        let kind = FrameKind::Source {
            command: command.id.clone(),
            label: command.name.clone(),
            source,
            args: command.args.clone(),
        };
        let frame = self.new_frame(kind, vec![command.name.clone()], query.to_owned());
        self.stack.push(frame);
        let index = self.stack.len() - 1;
        let mut effects = vec![Effect::SaveFrecency];
        effects.extend(self.start_source(index, Duration::ZERO, false));
        self.rerank(now);
        effects
    }

    /// Runs an action command's action with no item, from root search
    /// (action-commands D2, D3).
    fn run_direct_action(&mut self, command: &Command, now: u64) -> Vec<Effect> {
        let Some(action) = command.direct_action().cloned() else {
            return Vec::new();
        };
        self.rerank(now);
        let mut effects = vec![Effect::SaveFrecency];
        let context = Value::Object(Map::new());
        match self.action_effect(&action, &command.id, None, &context, now) {
            Ok(more) => effects.extend(more),
            Err(failure) => self.fail(&action.name, &failure),
        }
        effects
    }

    /// Starts (or restarts) the source of frame `index`.
    fn start_source(&mut self, index: usize, delay: Duration, force: bool) -> Vec<Effect> {
        let env = self.env.clone();
        let plugin_cache = self.plugin_cache.clone();
        let frame = &mut self.stack[index];
        let FrameKind::Source {
            command,
            source,
            args,
            ..
        } = frame.kind.clone()
        else {
            return Vec::new();
        };
        frame.generation += 1;
        let query_source = frame.kind.is_query_source();
        let query = frame.query.clone();
        let run = build_source_run(&SourceInputs {
            frame: frame.id,
            generation: frame.generation,
            command: &command,
            source: &source,
            args: &args,
            query: query_source.then_some(query.as_str()),
            env: &env,
            plugin_cache: plugin_cache.as_ref(),
            delay,
            force,
        });
        match run {
            Ok(run) => {
                if frame.items.is_empty() {
                    frame.pending = None;
                    frame.state = SourceState::Loading;
                } else {
                    frame.pending = Some(Vec::new());
                    frame.state = match frame.state {
                        SourceState::Ready {
                            cached_at: Some(cached_at),
                        }
                        | SourceState::Refreshing { cached_at }
                        | SourceState::Failed {
                            cached_at: Some(cached_at),
                            ..
                        } => SourceState::Refreshing { cached_at },
                        _ => SourceState::Loading,
                    };
                }
                vec![Effect::RunSource(run)]
            }
            Err(failure) => {
                frame.state = SourceState::Failed {
                    failure,
                    cached_at: None,
                };
                Vec::new()
            }
        }
    }

    // ----- events ----------------------------------------------------------

    /// Applies an event from the driver.
    pub fn handle(&mut self, event: Event, now: u64) -> Vec<Effect> {
        match event {
            Event::Cached {
                frame,
                generation,
                cached,
                fresh,
            } => {
                if let Some(target) = self.frame_mut(frame, generation) {
                    target.items = cached.items;
                    target.pending = (!fresh).then(Vec::new);
                    target.state = if fresh {
                        SourceState::Ready {
                            cached_at: Some(cached.fetched_at),
                        }
                    } else {
                        SourceState::Refreshing {
                            cached_at: cached.fetched_at,
                        }
                    };
                    self.rerank_id(frame, now);
                    self.note_previews(frame);
                }
                Vec::new()
            }
            Event::Items {
                frame,
                generation,
                items,
            } => {
                if let Some(target) = self.frame_mut(frame, generation) {
                    let query_source = target.kind.is_query_source();
                    if let Some(pending) = &mut target.pending {
                        pending.extend(items);
                        if query_source {
                            target.items.clone_from(pending);
                        }
                    } else {
                        target.items.extend(items);
                    }
                    if target.state == SourceState::Loading {
                        target.state = SourceState::Streaming;
                    }
                    self.rerank_id(frame, now);
                    self.note_previews(frame);
                }
                Vec::new()
            }
            Event::SourceDone {
                frame,
                generation,
                result,
            } => {
                if let Some(target) = self.frame_mut(frame, generation) {
                    finish_source(target, result);
                    self.rerank_id(frame, now);
                }
                Vec::new()
            }
            Event::PreviewDone {
                frame,
                item,
                result,
            } => {
                self.preview_done(frame, item, result);
                Vec::new()
            }
            Event::ActionDone {
                frame,
                name,
                result,
            } => self.action_done(frame, &name, result, now),
        }
    }

    fn rerank_id(&mut self, id: FrameId, now: u64) {
        if let Some(index) = self.stack.iter().position(|frame| frame.id == id) {
            self.rerank_frame(index, now);
        }
    }

    // ----- actions ----------------------------------------------------------

    /// The actions of the top frame's command; in root search, the app
    /// actions when an app is selected, else none.
    #[must_use]
    pub fn actions(&self) -> &[Action] {
        if self.at_root() {
            return if self.selected_item().is_some() {
                &self.root_actions
            } else {
                &[]
            };
        }
        self.top()
            .kind
            .command()
            .and_then(|id| self.config.command(id))
            .map_or(&[], |command| command.actions.as_slice())
    }

    /// Palette actions matching `query`: (index into [`Self::actions`], positions).
    pub(super) fn palette_actions(&self, query: &str) -> Vec<(usize, Vec<usize>)> {
        palette_matches(self.actions(), query)
    }

    /// Runs action `index` of the top frame on the selected item.
    pub fn run_action(&mut self, index: usize, now: u64) -> Vec<Effect> {
        self.palette = None;
        let Some(action) = self.actions().get(index).cloned() else {
            return Vec::new();
        };
        let Some(item) = self.selected_item().cloned() else {
            return Vec::new();
        };
        let command = self
            .top()
            .kind
            .command()
            .unwrap_or(ROOT_NAMESPACE)
            .to_owned();
        self.frecency.record(&command, item.id.as_str(), now);
        let mut effects = vec![Effect::SaveFrecency];
        let context = serde_json::to_value(&item).unwrap_or(Value::Null);
        match self.action_effect(&action, &command, Some(&item), &context, now) {
            Ok(more) => effects.extend(more),
            Err(failure) => self.fail(&action.name, &failure),
        }
        effects
    }

    fn action_effect(
        &mut self,
        action: &Action,
        command: &str,
        item: Option<&Item>,
        context: &Value,
        now: u64,
    ) -> Result<Vec<Effect>, Failure> {
        let frame = self.top().id;
        let kind = match &action.kind {
            ActionKind::Builtin { name, .. } if name == "reload-environment" => {
                return Ok(vec![Effect::ReloadEnvironment, Effect::Close]);
            }
            ActionKind::Builtin { name, with } => ActionRunKind::Builtin {
                name: name.clone(),
                with: with
                    .as_ref()
                    .map(|with| render(with, context, "with"))
                    .transpose()?,
            },
            ActionKind::Exec { argv, args } => {
                let rendered = render_all(argv, context, "exec")?;
                let args = render_args(args, context)?;
                let mut invocation = Invocation::action(
                    rendered,
                    self.env.clone(),
                    Context {
                        command: command.to_owned(),
                        query: None,
                        args,
                        cache_dir: self.plugin_cache.as_ref().map(|dir| dir.join(command)),
                    },
                );
                if let Some(timeout) = action.timeout {
                    invocation.timeout = timeout;
                }
                ActionRunKind::Exec { invocation }
            }
            ActionKind::Push { source, args } => {
                let args = render_args(args, context)?;
                let crumb = item.map_or_else(|| action.name.clone(), |item| item.title.clone());
                return Ok(self.push_source(command, source, args, crumb, now));
            }
        };
        self.actions_in_flight += 1;
        Ok(vec![Effect::RunAction(ActionRun {
            frame,
            name: action.name.clone(),
            kind,
            items: item.into_iter().cloned().collect(),
        })])
    }

    fn push_source(
        &mut self,
        command: &str,
        source: &Source,
        args: Map<String, Value>,
        crumb: String,
        now: u64,
    ) -> Vec<Effect> {
        let label = source_label(source);
        let mut crumbs = self.top().crumbs.clone();
        crumbs.push(crumb);
        crumbs.push(label.clone());
        let kind = FrameKind::Source {
            command: command.to_owned(),
            label,
            source: source.clone(),
            args,
        };
        let frame = self.new_frame(kind, crumbs, String::new());
        self.stack.push(frame);
        let index = self.stack.len() - 1;
        let effects = self.start_source(index, Duration::ZERO, false);
        self.rerank(now);
        effects
    }

    fn action_done(
        &mut self,
        frame: FrameId,
        name: &str,
        result: Result<ActionOutcome, Failure>,
        now: u64,
    ) -> Vec<Effect> {
        self.actions_in_flight = self.actions_in_flight.saturating_sub(1);
        let outcome = match result {
            Ok(outcome) => outcome,
            Err(failure) => {
                self.fail(name, &failure);
                return Vec::new();
            }
        };
        if !outcome.notifications.is_empty() {
            self.notice = Some(Notice {
                kind: NoticeKind::Info,
                message: outcome.notifications.join("\n"),
            });
        }
        let on_top = self.top().id == frame;
        if let Some(query) = outcome.set_query
            && on_top
        {
            self.top_mut().query = query;
            self.top_mut().selected = 0;
            self.rerank(now);
        }
        if outcome.reload && on_top && matches!(self.top().kind, FrameKind::Source { .. }) {
            let index = self.stack.len() - 1;
            return self.start_source(index, Duration::ZERO, true);
        }
        if outcome.paste {
            return vec![Effect::Close, Effect::Paste];
        }
        match outcome.result {
            ActionResult::Close => vec![Effect::Close],
            ActionResult::Stay => Vec::new(),
            ActionResult::Push(items) => {
                let command = self.top().kind.command().unwrap_or_default().to_owned();
                let mut crumbs = self.top().crumbs.clone();
                crumbs.push(name.to_owned());
                let kind = FrameKind::Items {
                    command,
                    label: name.to_owned(),
                };
                let mut pushed = self.new_frame(kind, crumbs, String::new());
                pushed.items = items;
                pushed.state = SourceState::Ready { cached_at: None };
                self.stack.push(pushed);
                self.rerank(now);
                Vec::new()
            }
        }
    }

    fn fail(&mut self, action: &str, failure: &Failure) {
        let mut message = format!("{action} failed: {}", failure.summary);
        if let Some(line) = failure.last_stderr_line() {
            message.push('\n');
            message.push_str(line);
        }
        self.notice = Some(Notice {
            kind: NoticeKind::Error,
            message,
        });
    }
}

fn finish_source(frame: &mut Frame, result: Result<u64, Failure>) {
    match result {
        Ok(_) => {
            if let Some(pending) = frame.pending.take() {
                frame.items = pending;
            }
            frame.state = SourceState::Ready { cached_at: None };
        }
        Err(failure) => {
            let cached_at = match frame.state {
                SourceState::Refreshing { cached_at } => Some(cached_at),
                SourceState::Ready { cached_at } | SourceState::Failed { cached_at, .. } => {
                    cached_at
                }
                _ => None,
            };
            frame.pending = None;
            frame.state = SourceState::Failed { failure, cached_at };
        }
    }
}

/// The name of a source, for breadcrumbs and status.
pub(super) fn source_label(source: &Source) -> String {
    match source {
        Source::Builtin(name) => builtins::find(name, Kind::Source)
            .map_or_else(|| name.clone(), |builtin| builtin.title.to_owned()),
        Source::Exec(exec) => exec
            .name
            .clone()
            .or_else(|| exec.id.clone())
            .unwrap_or_else(|| "Results".to_owned()),
    }
}

fn step(current: usize, delta: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    current.saturating_add_signed(delta).min(count - 1)
}

fn palette_count(config: &Config, stack: &[Frame], palette: &Palette) -> usize {
    let actions = stack
        .last()
        .and_then(|frame| frame.kind.command())
        .and_then(|id| config.command(id))
        .map_or(&[][..], |command| command.actions.as_slice());
    palette_matches(actions, &palette.query).len()
}

fn palette_matches(actions: &[Action], query: &str) -> Vec<(usize, Vec<usize>)> {
    let candidates: Vec<Candidate<'_>> = actions
        .iter()
        .map(|action| Candidate {
            title: &action.name,
            keywords: &[],
            frecency: 0.0,
        })
        .collect();
    rank(&candidates, query)
        .into_iter()
        .map(|ranked| (ranked.index, ranked.positions))
        .collect()
}

fn render(template: &Template, context: &Value, field: &str) -> Result<String, Failure> {
    template
        .render(context)
        .map_err(|err| Failure::new(format!("{field}: {err}")))
}

pub(super) fn render_all(
    templates: &[Template],
    context: &Value,
    field: &str,
) -> Result<Vec<String>, Failure> {
    templates
        .iter()
        .map(|template| render(template, context, field))
        .collect()
}

fn render_args(
    args: &std::collections::BTreeMap<String, Template>,
    context: &Value,
) -> Result<Map<String, Value>, Failure> {
    args.iter()
        .map(|(name, template)| {
            render(template, context, &format!("args.{name}"))
                .map(|value| (name.clone(), Value::String(value)))
        })
        .collect()
}

/// Everything needed to build a source run.
struct SourceInputs<'a> {
    frame: FrameId,
    generation: u64,
    command: &'a str,
    source: &'a Source,
    args: &'a Map<String, Value>,
    query: Option<&'a str>,
    env: &'a Env,
    plugin_cache: Option<&'a PathBuf>,
    delay: Duration,
    force: bool,
}

fn build_source_run(inputs: &SourceInputs<'_>) -> Result<SourceRun, Failure> {
    let (kind, cache) = match inputs.source {
        Source::Builtin(name) => (
            SourceRunKind::Builtin {
                name: name.clone(),
                request: SourceRequest {
                    command: inputs.command.to_owned(),
                    query: inputs.query.map(str::to_owned),
                    args: inputs.args.clone(),
                },
            },
            None,
        ),
        Source::Exec(exec) => {
            let context = json!({
                "query": inputs.query.unwrap_or_default(),
                "args": inputs.args,
            });
            let argv = render_all(&exec.argv, &context, "exec")?;
            let args_json = Value::Object(inputs.args.clone()).to_string();
            let cache = exec.cache.filter(|_| !exec.query).map(|ttl| CachePolicy {
                key: cache::key(argv.iter().map(String::as_str).chain([args_json.as_str()])),
                ttl,
                force: inputs.force,
            });
            let mut invocation = Invocation::source(
                argv,
                inputs.env.clone(),
                Context {
                    command: inputs.command.to_owned(),
                    query: inputs.query.map(str::to_owned),
                    args: inputs.args.clone(),
                    cache_dir: inputs.plugin_cache.map(|dir| dir.join(inputs.command)),
                },
            );
            if let Some(timeout) = exec.timeout {
                invocation.timeout = timeout;
            }
            (
                SourceRunKind::Exec {
                    invocation,
                    mapping: exec.item.clone(),
                },
                cache,
            )
        }
    };
    Ok(SourceRun {
        frame: inputs.frame,
        generation: inputs.generation,
        command: inputs.command.to_owned(),
        delay: inputs.delay,
        kind,
        cache,
    })
}
