# Proposal

## Why

The engine works headlessly; people need the launcher. This change builds the
Tauri app (ADR-0008) that renders the engine's view the way the design canvas's
"Native — core flow" screens show it (root, typing, command results, ⌘K
actions, drill-down, refresh error; dark and light), opens on a global hotkey
over any app, and returns focus when it closes.

## What Changes

- `valet-app`: a Tauri 2 application with one transparent, borderless,
  vibrant panel window, no Dock icon, hidden until its hotkey is pressed.
- The launcher hotkey (`settings.hotkey`) toggles the panel; command hotkeys
  open their command directly.
- The panel joins all Spaces and shows over full-screen apps
  (`valet-platform`, AppKit through `objc2`); it hides when it loses focus or
  an action closes it, giving focus back to the previous app.
- A frontend in plain HTML, CSS and JavaScript (ADR-0011) that renders the
  view snapshot: search field with breadcrumbs, sections of rows with match
  highlights, keyword pills and key caps, activity bar, error banner with
  Retry (⌘R) and Open log, footer status with the Enter action and the ⌘K
  palette.
- Keyboard input mapped to the session: typing, ↑/↓, Enter, Tab, Escape, ⌘K,
  ⌘R and action key chords; mouse selection and activation.
- The engine runs inside the app: plugin environment resolved at startup and
  on `builtin:reload-environment`, frecency saved, source cache used.
- Configuration is reloaded when its files change; hotkeys are re-registered.
- Biome (pinned in `mise.toml`) lints and formats the frontend in `just
  check`; `deny.toml` allows the licenses Tauri's dependencies use.

## Capabilities

### New Capabilities

- `launcher-ui`: the panel window, hotkeys, focus, rendering and input.

### Modified Capabilities

- `development-workflow`: frontend checks.

## Impact

- New dependencies: `tauri`, `tauri-build`, `tauri-plugin-global-shortcut`
  (`valet-app`); `objc2`, `objc2-app-kit` (`valet-platform`, macOS only).
- Built-in sources and actions still fail with "not available yet" until the
  `builtin-*` changes.
