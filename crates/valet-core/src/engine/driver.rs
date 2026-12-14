//! Executes a session's effects on tokio and reports back with events.

use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::task::JoinHandle;

use super::{
    ActionOutcome, ActionRun, ActionRunKind, Effect, Event, Failure, FrameId, PreviewRun, Session,
    SharedBuiltins, SourceRun, SourceRunKind,
};
use crate::cache::Cache;
use crate::item::Item;
use crate::jsonl::Outcome;
use crate::mapping::{map_items, parse_values};
use crate::protocol::{run_action, run_preview, run_source, run_source_raw};

/// Streamed items are sent in batches at most this often.
const BATCH_INTERVAL: Duration = Duration::from_millis(30);

/// The current time in Unix seconds.
#[must_use]
pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Runs sources and actions for a session.
pub struct Driver {
    builtins: SharedBuiltins,
    cache: Option<Cache>,
    events: UnboundedSender<Event>,
    sources: HashMap<FrameId, JoinHandle<()>>,
    preview: Option<JoinHandle<()>>,
    clock: fn() -> u64,
}

impl std::fmt::Debug for Driver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Driver")
            .field("cache", &self.cache)
            .field("running", &self.sources.len())
            .finish_non_exhaustive()
    }
}

impl Driver {
    /// A driver sending events to `events`, with an optional result cache.
    #[must_use]
    pub fn new(
        builtins: SharedBuiltins,
        cache: Option<Cache>,
        events: UnboundedSender<Event>,
    ) -> Self {
        Self {
            builtins,
            cache,
            events,
            sources: HashMap::new(),
            preview: None,
            clock: unix_now,
        }
    }

    /// Uses `clock` for cache ages and fetch times (tests).
    #[must_use]
    pub fn with_clock(mut self, clock: fn() -> u64) -> Self {
        self.clock = clock;
        self
    }

    /// Starts the runs among `effects` and returns the effects for the
    /// application: [`Effect::Close`], [`Effect::SaveFrecency`] and
    /// [`Effect::ReloadEnvironment`]. Must be called within a tokio runtime.
    pub fn execute(&mut self, effects: Vec<Effect>) -> Vec<Effect> {
        let mut rest = Vec::new();
        for effect in effects {
            match effect {
                Effect::RunSource(run) => self.run_source(run),
                Effect::Cancel { frame } => {
                    if let Some(task) = self.sources.remove(&frame) {
                        task.abort();
                    }
                }
                Effect::RunAction(run) => self.run_action(run),
                Effect::RunPreview(run) => self.run_preview(run),
                Effect::CancelPreview => {
                    if let Some(task) = self.preview.take() {
                        task.abort();
                    }
                }
                other => rest.push(other),
            }
        }
        rest
    }

    /// Stops every source run.
    pub fn cancel_all(&mut self) {
        for (_, task) in self.sources.drain() {
            task.abort();
        }
        if let Some(task) = self.preview.take() {
            task.abort();
        }
    }

    fn run_preview(&mut self, run: PreviewRun) {
        let task = tokio::spawn(preview_task(run, self.events.clone()));
        if let Some(previous) = self.preview.replace(task) {
            previous.abort();
        }
    }

    fn run_source(&mut self, run: SourceRun) {
        let frame = run.frame;
        let task = tokio::spawn(source_task(
            run,
            self.builtins.clone(),
            self.cache.clone(),
            self.events.clone(),
            self.clock,
        ));
        if let Some(previous) = self.sources.insert(frame, task) {
            previous.abort();
        }
    }

    fn run_action(&self, run: ActionRun) {
        let builtins = self.builtins.clone();
        let events = self.events.clone();
        tokio::spawn(async move {
            let ActionRun {
                frame,
                name,
                kind,
                items,
            } = run;
            let result = match kind {
                ActionRunKind::Exec { invocation } => run_action(&invocation, &items)
                    .await
                    .map(|report| ActionOutcome {
                        result: report.result,
                        notifications: report.notifications,
                        set_query: report.set_query,
                        reload: report.reload,
                        paste: false,
                    })
                    .map_err(Failure::from),
                ActionRunKind::Builtin { name, with } => builtins.action(&name, with, items).await,
            };
            let _ = events.send(Event::ActionDone {
                frame,
                name,
                result,
            });
        });
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.cancel_all();
    }
}

async fn preview_task(run: PreviewRun, events: UnboundedSender<Event>) {
    if !run.delay.is_zero() {
        tokio::time::sleep(run.delay).await;
    }
    let result = match run_preview(&run.invocation, &run.item).await {
        Ok((out, stderr)) => parse_preview(&out, &run.invocation, stderr),
        Err(error) => Err(Failure::from(error)),
    };
    let _ = events.send(Event::PreviewDone {
        frame: run.frame,
        item: run.item.id.as_str().to_owned(),
        result,
    });
}

/// A preview program's stdout: one JSON object.
fn parse_preview(
    out: &[u8],
    invocation: &crate::protocol::Invocation,
    stderr: String,
) -> Result<serde_json::Map<String, serde_json::Value>, Failure> {
    match serde_json::from_slice(out) {
        Ok(serde_json::Value::Object(object)) => Ok(object),
        _ => Err(Failure {
            summary: format!(
                "{} did not print a preview object",
                invocation.argv.first().map_or("", String::as_str)
            ),
            stderr,
        }),
    }
}

async fn source_task(
    run: SourceRun,
    builtins: SharedBuiltins,
    cache: Option<Cache>,
    events: UnboundedSender<Event>,
    clock: fn() -> u64,
) {
    if !run.delay.is_zero() {
        tokio::time::sleep(run.delay).await;
    }
    let (frame, generation) = (run.frame, run.generation);
    let cache = cache.filter(|_| run.cache.is_some());
    if let (Some(cache), Some(policy)) = (&cache, &run.cache)
        && let Some(cached) = cache.get(&run.command, &policy.key)
    {
        let age = clock().saturating_sub(cached.fetched_at);
        let fresh = !policy.force && age < policy.ttl.as_secs();
        let _ = events.send(Event::Cached {
            frame,
            generation,
            cached,
            fresh,
        });
        if fresh {
            return;
        }
    }
    let result = fetch(&run, &builtins, &events).await;
    let result = result.map(|items| {
        let now = clock();
        if let (Some(cache), Some(policy)) = (&cache, &run.cache) {
            // A cache that cannot be written only costs a future refresh.
            let _ = cache.put(&run.command, &policy.key, &items, now);
        }
        now
    });
    let _ = events.send(Event::SourceDone {
        frame,
        generation,
        result,
    });
}

/// Runs the source, sending items as they arrive; returns all of them.
async fn fetch(
    run: &SourceRun,
    builtins: &SharedBuiltins,
    events: &UnboundedSender<Event>,
) -> Result<Vec<Item>, Failure> {
    let (frame, generation) = (run.frame, run.generation);
    let send = |items: Vec<Item>| {
        if !items.is_empty() {
            let _ = events.send(Event::Items {
                frame,
                generation,
                items,
            });
        }
    };
    match &run.kind {
        SourceRunKind::Exec {
            invocation,
            mapping: Some(mapping),
        } => {
            let (out, _stderr) = run_source_raw(invocation).await.map_err(Failure::from)?;
            let values = parse_values(&out).map_err(Failure::new)?;
            let items = map_items(values, mapping).items;
            send(items.clone());
            Ok(items)
        }
        SourceRunKind::Exec {
            invocation,
            mapping: None,
        } => {
            let mut all = Vec::new();
            let mut batch = Vec::new();
            let mut flushed = Instant::now();
            run_source(invocation, |line| {
                if let Outcome::Item { item, .. } = line.outcome {
                    all.push(item.clone());
                    batch.push(item);
                    if flushed.elapsed() >= BATCH_INTERVAL {
                        send(std::mem::take(&mut batch));
                        flushed = Instant::now();
                    }
                }
            })
            .await
            .map_err(Failure::from)?;
            send(batch);
            Ok(all)
        }
        SourceRunKind::Builtin { name, request } => {
            let items = builtins.source(name, request.clone()).await?;
            send(items.clone());
            Ok(items)
        }
    }
}

/// Executes `effects` and feeds events back into `session` until it is
/// [settled](Session::settled). Returns the application effects collected
/// on the way. For headless use (`valet run`, tests).
pub async fn run_until_settled(
    session: &mut Session,
    driver: &mut Driver,
    events: &mut UnboundedReceiver<Event>,
    effects: Vec<Effect>,
    now: fn() -> u64,
) -> Vec<Effect> {
    let mut app = driver.execute(effects);
    while !session.settled() {
        let Some(event) = events.recv().await else {
            break;
        };
        let more = session.handle(event, now());
        app.extend(driver.execute(more));
    }
    app
}
