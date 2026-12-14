//! Records clipboard history while the app runs (builtin-clipboard design D1).

use std::time::Duration;

use tauri::{AppHandle, Manager};
use valet_builtins::clipboard::{self, History};

use valet_core::engine::unix_now;

use crate::engine::AppState;

/// How often the pasteboard's change count is checked.
const INTERVAL: Duration = Duration::from_millis(500);

/// Polls the pasteboard and records new text, skipping concealed and
/// transient (password manager) changes.
pub async fn watch(app: AppHandle) {
    let Some(path) = app
        .state::<AppState>()
        .paths
        .data
        .as_ref()
        .map(|dir| dir.join(clipboard::FILE_NAME))
    else {
        eprintln!("valet: no data directory; clipboard history is off");
        return;
    };
    let history = match History::open(&path) {
        Ok(history) => history,
        Err(failure) => {
            eprintln!("valet: {}", failure.summary);
            return;
        }
    };
    // Only changes after launch are recorded.
    let mut last = valet_platform::pasteboard::change_count();
    loop {
        tokio::time::sleep(INTERVAL).await;
        let count = valet_platform::pasteboard::change_count();
        if count == last {
            continue;
        }
        last = count;
        let limit = app
            .state::<AppState>()
            .lock()
            .session
            .config()
            .clipboard_history;
        if limit == 0 {
            continue;
        }
        let contents = valet_platform::pasteboard::read();
        let Some(text) = contents.text else { continue };
        if clipboard::should_record(&text, &contents.types)
            && let Err(failure) = history.record(&text, unix_now(), limit)
        {
            eprintln!("valet: {}", failure.summary);
        }
    }
}
