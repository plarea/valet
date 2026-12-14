//! Publishes the app's state in `status.json` and applies
//! `[settings] launch_at_login` (macos-distribution design D4, D5).

use std::time::Duration;

use tauri::{AppHandle, Manager};
use valet_core::engine::{NoticeKind, unix_now};
use valet_core::status::{self, AppStatus};

use crate::engine::{self, AppState};

/// Rewrites the status every few seconds; applies the login item setting
/// whenever it differs from what was last applied (at start and after a
/// config reload).
pub async fn publish(app: AppHandle) {
    let Some(dir) = app.state::<AppState>().paths.data.clone() else {
        eprintln!("valet: no data directory; status is not published");
        return;
    };
    let bundle = std::env::current_exe()
        .ok()
        .and_then(|exe| status::app_bundle(&exe));
    let mut applied: Option<bool> = None;
    loop {
        let wanted = app
            .state::<AppState>()
            .lock()
            .session
            .config()
            .launch_at_login;
        if bundle.is_some() && applied != Some(wanted) {
            applied = Some(wanted);
            if let Err(err) = valet_platform::login_item::set(wanted) {
                let message = format!("Couldn’t change launch at login: {err}");
                eprintln!("valet: {message}");
                let state = app.state::<AppState>();
                let mut engine = state.lock();
                engine.session.notify(NoticeKind::Error, message);
                engine::emit(&app, &engine);
            }
        }
        let current = AppStatus {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            app_path: bundle.clone(),
            pid: std::process::id(),
            config_dir: Some(app.state::<AppState>().paths.config.clone()),
            accessibility: valet_platform::accessibility::trusted(false),
            launch_at_login: bundle
                .as_ref()
                .map(|_| valet_platform::login_item::enabled()),
            updated_at: unix_now(),
        };
        if let Err(err) = status::write(&dir, &current) {
            eprintln!(
                "valet: couldn’t write {}: {err}",
                status::path(&dir).display()
            );
        }
        tokio::time::sleep(Duration::from_secs(status::INTERVAL_SECS)).await;
    }
}
