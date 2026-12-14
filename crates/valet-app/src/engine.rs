//! The engine inside the app: one session and driver behind a mutex
//! (launcher-ui design D1). Every change ends with a `view` event.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::mpsc;
use valet_core::cache::Cache;
use valet_core::config::{self, Config};
use valet_core::engine::{Driver, Effect, Event, NoticeKind, Session, unix_now};
use valet_core::environment::{self, Inputs, Origin};
use valet_core::frecency::{self, Frecency};
use valet_core::protocol::Env;

use crate::{hotkeys, panel};

/// Where Valet reads and writes.
pub struct Paths {
    /// The config directory.
    pub config: PathBuf,
    /// The data directory (frecency).
    pub data: Option<PathBuf>,
    /// The cache directory (source cache, plugin caches, logs).
    pub cache: Option<PathBuf>,
}

impl Paths {
    fn frecency(&self) -> Option<PathBuf> {
        self.data.as_ref().map(|dir| dir.join(frecency::FILE_NAME))
    }

    fn plugins(&self) -> Option<PathBuf> {
        self.cache.as_ref().map(|dir| dir.join("plugins"))
    }

    /// Where "Open log" writes the failed source's stderr.
    pub fn log(&self) -> PathBuf {
        self.cache
            .clone()
            .unwrap_or_else(std::env::temp_dir)
            .join("logs")
            .join("last-error.log")
    }
}

/// The session and the driver that runs its effects.
pub struct Engine {
    /// What the launcher shows.
    pub session: Session,
    driver: Driver,
}

/// The app's managed state.
pub struct AppState {
    /// Where Valet reads and writes.
    pub paths: Paths,
    /// Whether this launch created the config directory.
    pub first_launch: bool,
    engine: Mutex<Engine>,
    /// The base environment (login shell or process) before the config's `env`.
    base: Mutex<(Env, Origin)>,
}

impl AppState {
    /// Loads the config, creates the session and starts the event pump.
    pub fn start(app: &AppHandle) -> Self {
        let paths = Paths {
            config: config::config_dir().unwrap_or_else(|| PathBuf::from(".")),
            data: config::data_dir(),
            cache: config::cache_dir(),
        };
        // First launch: write the starter config and AGENTS.md (agent-docs D4).
        let mut first_launch = false;
        if !paths.config.exists() {
            match valet_core::init::init(&paths.config, false) {
                Ok(_) => {
                    eprintln!("valet: created {}", paths.config.display());
                    first_launch = true;
                }
                Err(err) => eprintln!("valet: cannot create {}: {err}", paths.config.display()),
            }
        }
        let (config, problems) = match config::load(&paths.config) {
            Ok(config) => (config, None),
            Err(problems) => (Config::empty(paths.config.clone()), Some(problems.len())),
        };
        let base: (Env, Origin) = (std::env::vars().collect(), Origin::Process);
        let env = resolve_env(&base, &config);
        let frecency = paths
            .frecency()
            .as_deref()
            .map_or_else(Frecency::new, Frecency::load);
        let mut session =
            Session::new(Arc::new(config), env, frecency, paths.plugins(), unix_now());
        if let Some(count) = problems {
            session.notify(NoticeKind::Error, problems_notice(count));
        } else if first_launch {
            session.notify(NoticeKind::Info, welcome_notice(&session.config().hotkey));
        }
        let (tx, rx) = mpsc::unbounded_channel();
        let driver = Driver::new(
            Arc::new(valet_builtins::Provider::new().with_paste()),
            paths.cache.clone().map(Cache::new),
            tx,
        );
        tauri::async_runtime::spawn(pump(app.clone(), rx));
        Self {
            paths,
            first_launch,
            engine: Mutex::new(Engine { session, driver }),
            base: Mutex::new(base),
        }
    }

    /// Locks the engine.
    ///
    /// # Panics
    ///
    /// If a previous holder panicked.
    pub fn lock(&self) -> MutexGuard<'_, Engine> {
        self.engine.lock().expect("engine lock")
    }

    /// Replaces the configuration, keeping frecency and the environment base.
    pub fn replace_config(&self, engine: &mut Engine, config: Config) {
        engine.driver.cancel_all();
        let env = resolve_env(&self.base.lock().expect("base lock"), &config);
        let frecency = engine.session.frecency().clone();
        engine.session = Session::new(
            Arc::new(config),
            env,
            frecency,
            self.paths.plugins(),
            unix_now(),
        );
        let effects = engine.session.start();
        engine.driver.execute(effects);
    }
}

/// Shown on first launch (macos-distribution, app-status).
pub fn welcome_notice(hotkey: &valet_core::config::KeyChord) -> String {
    format!(
        "Welcome to Valet. Press {} to open it any time; run `valet setup` in a terminal to finish setting up.",
        hotkey.symbols().concat()
    )
}

/// `2 problems in the configuration; run valet validate`.
pub fn problems_notice(count: usize) -> String {
    let noun = if count == 1 { "problem" } else { "problems" };
    format!("{count} {noun} in the configuration; run `valet validate` for details")
}

fn resolve_env(base: &(Env, Origin), config: &Config) -> Env {
    let bundle_bin = environment::current_bundle_bin();
    environment::resolve(&Inputs {
        base: base.0.clone(),
        base_origin: base.1,
        config_dir: Some(&config.dir),
        config_env: &config.env,
        bundle_bin: bundle_bin.as_deref(),
    })
    .env()
}

/// Runs `effects`, handles the ones meant for the app and emits the view.
pub fn apply(app: &AppHandle, engine: &mut Engine, mut effects: Vec<Effect>) {
    // Every change may move the selection: start or stop its preview.
    effects.extend(engine.session.sync_preview());
    let mut close = false;
    let mut paste = false;
    for effect in engine.driver.execute(effects) {
        match effect {
            Effect::Close => close = true,
            Effect::Paste => paste = true,
            Effect::SaveFrecency => save(app, engine),
            Effect::ReloadEnvironment => {
                tauri::async_runtime::spawn(load_environment(app.clone()));
            }
            _ => {}
        }
    }
    if close {
        let more = engine.session.reset(unix_now());
        engine.driver.execute(more);
        panel::hide(app);
    }
    if paste {
        tauri::async_runtime::spawn(paste_into_previous_app());
    }
    emit(app, engine);
}

/// Sends ⌘V once the previous app is active again (builtin-paste D1, D2).
async fn paste_into_previous_app() {
    #[cfg(target_os = "macos")]
    {
        use valet_platform::{accessibility, keyboard};
        if !accessibility::trusted(false) {
            // The text is on the clipboard; macOS explains and links to
            // System Settings.
            eprintln!("valet: paste needs the Accessibility permission");
            let _ = accessibility::trusted(true);
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        keyboard::paste();
    }
}

/// Loads root search's apps (after the state is managed, inside the async
/// runtime, which the driver needs).
#[allow(
    clippy::unused_async,
    reason = "spawned so it runs inside the runtime the driver spawns onto"
)]
pub async fn start_session(app: AppHandle) {
    let state = app.state::<AppState>();
    let mut engine = state.lock();
    let effects = engine.session.start();
    apply(&app, &mut engine, effects);
}

/// Sends the current view to the frontend, first widening or narrowing the
/// window for the details pane.
pub fn emit(app: &AppHandle, engine: &Engine) {
    let view = engine.session.view(unix_now());
    panel::fit(app, view.preview.is_some());
    if let Err(err) = app.emit_to(panel::LABEL, "view", &view) {
        eprintln!("valet: cannot send the view: {err}");
    }
}

fn save(app: &AppHandle, engine: &Engine) {
    let state = app.state::<AppState>();
    if let Some(path) = state.paths.frecency()
        && let Err(err) = engine.session.frecency().save(&path, unix_now())
    {
        eprintln!("valet: cannot save {}: {err}", path.display());
    }
}

/// Saves frecency on exit.
pub fn save_frecency(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        save(app, &state.lock());
    }
}

/// Applies driver events to the session as they arrive.
async fn pump(app: AppHandle, mut events: mpsc::UnboundedReceiver<Event>) {
    while let Some(event) = events.recv().await {
        let state = app.state::<AppState>();
        let mut engine = state.lock();
        let effects = engine.session.handle(event, unix_now());
        apply(&app, &mut engine, effects);
    }
}

/// Captures the login shell environment and gives it to the session
/// (at startup and on `builtin:reload-environment`).
pub async fn load_environment(app: AppHandle) {
    let base = environment::base(std::env::vars().collect()).await;
    let state = app.state::<AppState>();
    let base_pair = (base.env, base.origin);
    let mut engine = state.lock();
    let env = resolve_env(&base_pair, engine.session.config());
    *state.base.lock().expect("base lock") = base_pair;
    engine.session.set_env(env);
    if let Some(err) = base.error {
        engine.session.notify(
            NoticeKind::Error,
            format!(
                "Couldn’t read the environment of {}: {err}. Run `valet doctor`.",
                base.shell
            ),
        );
        emit(&app, &engine);
    }
}

/// Loads the config again; keeps the current one if it is invalid.
pub fn reload_config(app: &AppHandle) {
    let state = app.state::<AppState>();
    let result = config::load(&state.paths.config);
    {
        let mut engine = state.lock();
        match result {
            Ok(config) => state.replace_config(&mut engine, config),
            Err(problems) => engine
                .session
                .notify(NoticeKind::Error, problems_notice(problems.len())),
        }
        emit(app, &engine);
    }
    hotkeys::register(app);
}
