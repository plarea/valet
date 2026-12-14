# Design

## Context

`valet-core` provides `Session`, `Driver` and `View`. ADR-0008 chose Tauri,
ADR-0011 a plain web frontend. `valet-platform` is the only crate allowed
`unsafe`.

## Goals / Non-Goals

**Goals:** the six canvas screens in dark and light; hotkey, focus and
full-screen behavior; live config.

**Non-Goals:** built-in providers, previews, multi-select, Linux, an
installer/bundle (`cargo run -p valet-app` is enough for now), launch at
login.

## Decisions

### D1: One engine actor behind a mutex

`AppState` holds `Mutex<Session>`, `Mutex<Driver>` and the paths. Tauri
commands take the lock, apply input, execute effects and emit a `view` event.
A tokio task receives driver events and does the same. Every change ends in
one `view` emission, so the frontend only renders snapshots.

### D2: One input command

The frontend calls `input` with a tagged object (`{type: "query", text}`,
`{type: "key", chord: "cmd+c"}`, `{type: "move", delta}`, …). Mapping
browser key events to chords happens in JavaScript; deciding what a chord
does happens in Rust.

### D3: Panel behavior in valet-platform

`valet_platform::panel::configure(ns_window)` sets the collection behavior to
`canJoinAllSpaces | fullScreenAuxiliary | stationary` and the window level to
floating, using `objc2-app-kit`. Focus return uses `NSApplication.hide`, which
reactivates the previously active app (Tauri's `AppHandle::hide`).

### D4: Config watching by polling

A task checks the modification times of `valet.toml` and `commands/*.toml`
every second. This avoids a file-watcher dependency and handles editors
that replace files. On change the config is loaded; if valid, the session is
rebuilt and hotkeys re-registered.

### D5: Visual verification without the app

`ui/dev.html` loads the real `main.js` with a stub of `window.__TAURI__` that
serves canned views for the six canvas screens, so the frontend can be checked
in a browser against the canvas.

## Risks / Trade-offs

- Webview vibrancy and transparency need `macOSPrivateApi` → acceptable for a
  non-App-Store app.
- Global hotkeys conflicting with system ones (`alt+space` is free by
  default; `cmd+space` is Spotlight) → registration errors become a notice.
