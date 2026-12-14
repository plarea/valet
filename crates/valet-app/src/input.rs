//! The frontend's input, mapped to the session (launcher-ui design D2).

use std::fs;

use serde::Deserialize;
use tauri::{AppHandle, State};
use valet_core::config::KeyChord;
use valet_core::engine::{Effect, View, unix_now};

use crate::engine::{self, AppState};

/// One input from the frontend.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Input {
    /// The search field changed.
    Query { text: String },
    /// ↑ (-1) or ↓ (1).
    Move { delta: isize },
    /// A row was clicked.
    Select { index: usize },
    /// A row was double-clicked.
    Activate { index: usize },
    /// Enter.
    Enter,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// ⌘K.
    Palette,
    /// ⌘R.
    Retry,
    /// A palette action was clicked.
    Action { index: usize },
    /// Another chord with ⌘, ⌃ or ⌥, e.g. `cmd+c`.
    Key { chord: String },
    /// The banner's or the preview's Open log button.
    OpenLog,
    /// ⌘Y or the Preview button.
    TogglePreview,
}

/// Applies `input` to the session and emits the new view.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands take their arguments by value"
)]
pub async fn input(app: AppHandle, state: State<'_, AppState>, input: Input) -> Result<(), String> {
    let mut engine = state.lock();
    let now = unix_now();
    let session = &mut engine.session;
    let effects: Vec<Effect> = match input {
        Input::Query { text } => session.set_query(&text, now),
        Input::Move { delta } => {
            session.move_selection(delta);
            Vec::new()
        }
        Input::Select { index } => {
            session.select(index);
            Vec::new()
        }
        Input::Activate { index } => {
            session.select(index);
            session.enter(now)
        }
        Input::Enter => session.enter(now),
        Input::Tab => session.tab(now),
        Input::Escape => session.escape(now),
        Input::Palette => {
            session.toggle_palette();
            Vec::new()
        }
        Input::Retry => session.retry(),
        Input::Action { index } => session.run_action(index, now),
        Input::Key { chord } => chord
            .parse::<KeyChord>()
            .ok()
            .and_then(|chord| session.key(&chord, now))
            .unwrap_or_default(),
        Input::OpenLog => {
            let log = session
                .view(now)
                .banner
                .map(|banner| banner.log)
                .or_else(|| session.preview_log());
            if let Some(log) = log {
                open_log(&state, &log);
            }
            Vec::new()
        }
        Input::TogglePreview => session.toggle_preview(),
    };
    engine::apply(&app, &mut engine, effects);
    Ok(())
}

/// The current view, for the frontend's first render.
#[tauri::command]
#[allow(
    clippy::needless_pass_by_value,
    reason = "Tauri commands take their arguments by value"
)]
pub fn view(state: State<'_, AppState>) -> View {
    if cfg!(debug_assertions) {
        eprintln!("valet: the frontend asked for its first view");
    }
    state.lock().session.view(unix_now())
}

/// Writes the failed source's or preview's stderr to the log file and opens it.
fn open_log(state: &AppState, log: &str) {
    let path = state.paths.log();
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&path, log));
    if let Err(err) = written {
        eprintln!("valet: cannot write {}: {err}", path.display());
        return;
    }
    if let Err(err) = std::process::Command::new("/usr/bin/open")
        .arg("-t")
        .arg(&path)
        .spawn()
    {
        eprintln!("valet: cannot open {}: {err}", path.display());
    }
}
