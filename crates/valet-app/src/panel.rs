//! Showing, placing and hiding the launcher window.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow};
use valet_core::engine::unix_now;

use crate::engine::{self, AppState};

/// The launcher window's label.
pub const LABEL: &str = "main";

/// The window's width without and with the details pane, and its height,
/// in points (`preview-pane` spec, design D7).
const WIDTH: f64 = 720.0;
const SPLIT_WIDTH: f64 = 960.0;
const HEIGHT: f64 = 486.0;

/// Whether the window is at [`SPLIT_WIDTH`].
static SPLIT: AtomicBool = AtomicBool::new(false);

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// Shows the launcher on the screen with the pointer and focuses it.
pub fn show(app: &AppHandle) {
    let Some(window) = window(app) else { return };
    place(app, &window);
    #[cfg(target_os = "macos")]
    let _ = app.show();
    let _ = window.show();
    let _ = window.set_focus();
}

/// Sizes the window for the details pane, keeping its center.
pub fn fit(app: &AppHandle, split: bool) {
    if SPLIT.swap(split, Ordering::SeqCst) == split {
        return;
    }
    let Some(window) = window(app) else { return };
    let width = if split { SPLIT_WIDTH } else { WIDTH };
    if let Err(err) = window.set_size(LogicalSize::new(width, HEIGHT)) {
        eprintln!("valet: cannot resize the launcher: {err}");
        return;
    }
    // Keep the center: move left (or right) by half the change in width.
    let (Ok(position), Ok(scale)) = (window.outer_position(), window.scale_factor()) else {
        return;
    };
    let half = (SPLIT_WIDTH - WIDTH) / 2.0 * scale;
    let shift = if split { -half } else { half };
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a window offset of a few hundred pixels"
    )]
    let x = position.x + shift.round() as i32;
    let _ = window.set_position(PhysicalPosition::new(x, position.y));
}

/// Hides the launcher and gives focus back to the previous app.
pub fn hide(app: &AppHandle) {
    if let Some(window) = window(app) {
        let _ = window.hide();
    }
    // Hiding the application makes macOS activate the previous app.
    #[cfg(target_os = "macos")]
    let _ = app.hide();
}

/// Whether the launcher is visible and focused.
fn active(app: &AppHandle) -> bool {
    window(app).is_some_and(|window| {
        window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false)
    })
}

/// Resets the session to root search and hides the launcher.
pub fn close(app: &AppHandle) {
    if !window(app).is_some_and(|window| window.is_visible().unwrap_or(false)) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let mut engine = state.lock();
        let effects = engine.session.reset(unix_now());
        engine::apply(&app, &mut engine, effects);
        drop(engine);
        hide(&app);
    });
}

/// The launcher hotkey: show root search, or hide when in front.
pub fn toggle(app: &AppHandle) {
    if active(app) {
        close(app);
    } else {
        show(app);
    }
}

/// A command hotkey: show the launcher with `id` open. The window appears
/// after the first view, so it opens at the width that view needs.
pub fn open_command(app: &AppHandle, id: String) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<AppState>();
        let mut engine = state.lock();
        let now = unix_now();
        let mut effects = engine.session.reset(now);
        effects.extend(engine.session.open_command(&id, "", now));
        engine::apply(&handle, &mut engine, effects);
        drop(engine);
        show(&handle);
    });
}

/// A quicklink hotkey: shows root search with `<keyword> ` typed.
pub fn start_quicklink(app: &AppHandle, keyword: String) {
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<AppState>();
        let mut engine = state.lock();
        let effects = engine.session.start_quicklink(&keyword, unix_now());
        engine::apply(&handle, &mut engine, effects);
    });
    show(app);
}

/// Centers the window horizontally, a fifth of the way down the screen with
/// the pointer.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let cursor = app.cursor_position().ok();
    let monitors = window.available_monitors().unwrap_or_default();
    let monitor = cursor
        .and_then(|cursor| {
            monitors.into_iter().find(|monitor| {
                let position = monitor.position();
                let size = monitor.size();
                cursor.x >= f64::from(position.x)
                    && cursor.y >= f64::from(position.y)
                    && cursor.x < f64::from(position.x) + f64::from(size.width)
                    && cursor.y < f64::from(position.y) + f64::from(size.height)
            })
        })
        .or_else(|| window.primary_monitor().ok().flatten());
    let (Some(monitor), Ok(outer)) = (monitor, window.outer_size()) else {
        return;
    };
    let position = monitor.position();
    let size = monitor.size();
    let x = i64::from(position.x) + (i64::from(size.width) - i64::from(outer.width)) / 2;
    let y = i64::from(position.y) + i64::from(size.height) / 5;
    let (Ok(x), Ok(y)) = (i32::try_from(x), i32::try_from(y)) else {
        return;
    };
    let _ = window.set_position(PhysicalPosition::new(x, y));
}
