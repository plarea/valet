//! Global hotkeys: the launcher hotkey, command and quicklink hotkeys.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use valet_core::config::KeyChord;
use valet_core::engine::NoticeKind;

use crate::engine::{self, AppState};
use crate::panel;

/// Registers the hotkeys of the current config, replacing earlier ones.
/// Failures become a notice.
pub fn register(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (launcher, commands, quicklinks) = {
        let engine = state.lock();
        let config = engine.session.config();
        let commands: Vec<(String, KeyChord)> = config
            .commands
            .iter()
            .filter_map(|command| Some((command.id.clone(), command.hotkey.clone()?)))
            .collect();
        let quicklinks: Vec<(String, KeyChord)> = config
            .quicklinks
            .iter()
            .filter_map(|link| Some((link.keyword.clone(), link.hotkey.clone()?)))
            .collect();
        (config.hotkey.clone(), commands, quicklinks)
    };
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let mut failed = Vec::new();
    if let Err(err) = shortcuts.on_shortcut(accelerator(&launcher).as_str(), |app, _, event| {
        if event.state == ShortcutState::Pressed {
            panel::toggle(app);
        }
    }) {
        failed.push(format!("{launcher}: {err}"));
    }
    for (id, chord) in commands {
        let result = shortcuts.on_shortcut(accelerator(&chord).as_str(), move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                panel::open_command(app, id.clone());
            }
        });
        if let Err(err) = result {
            failed.push(format!("{chord}: {err}"));
        }
    }
    for (keyword, chord) in quicklinks {
        let result = shortcuts.on_shortcut(accelerator(&chord).as_str(), move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                panel::start_quicklink(app, keyword.clone());
            }
        });
        if let Err(err) = result {
            failed.push(format!("{chord}: {err}"));
        }
    }
    if !failed.is_empty() {
        eprintln!("valet: couldn’t register hotkeys: {}", failed.join("; "));
        let mut engine = state.lock();
        engine.session.notify(
            NoticeKind::Error,
            format!("Couldn’t register hotkeys: {}", failed.join("; ")),
        );
        engine::emit(app, &engine);
    }
}

/// A key chord in the global shortcut syntax: `cmd+shift+v` becomes
/// `super+shift+KeyV`.
fn accelerator(chord: &KeyChord) -> String {
    let text = chord.to_string();
    let mut parts: Vec<String> = text.split('+').map(str::to_owned).collect();
    if let Some(key) = parts.pop() {
        for part in &mut parts {
            if part == "cmd" {
                "super".clone_into(part);
            }
        }
        parts.push(key_code(&key));
    }
    parts.join("+")
}

fn key_code(key: &str) -> String {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => format!("Key{}", c.to_ascii_uppercase()),
        (Some(c), None) if c.is_ascii_digit() => format!("Digit{c}"),
        _ => match key {
            "escape" => "Escape".to_owned(),
            "pageup" => "PageUp".to_owned(),
            "pagedown" => "PageDown".to_owned(),
            "up" | "down" | "left" | "right" => {
                let mut name = String::from("Arrow");
                name.push_str(&key[..1].to_ascii_uppercase());
                name.push_str(&key[1..]);
                name
            }
            other => other.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use tauri_plugin_global_shortcut::Shortcut;

    use super::accelerator;

    #[test]
    fn accelerators() {
        for (chord, expected) in [
            ("alt+space", "alt+space"),
            ("cmd+shift+v", "super+shift+KeyV"),
            ("ctrl+1", "ctrl+Digit1"),
            ("cmd+up", "super+ArrowUp"),
        ] {
            assert_eq!(accelerator(&chord.parse().unwrap()), expected);
        }
    }

    #[test]
    fn the_plugin_accepts_accelerators() {
        for chord in [
            "alt+space",
            "cmd+shift+v",
            "ctrl+1",
            "cmd+up",
            "ctrl+alt+f5",
            "cmd+,",
            "cmd+enter",
            "cmd+shift+;",
            "cmd+shift+'",
        ] {
            let text = accelerator(&chord.parse().unwrap());
            assert!(text.parse::<Shortcut>().is_ok(), "{chord} → {text}");
        }
    }
}
