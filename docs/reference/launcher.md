# Launcher

The launcher is the Tauri app in `crates/valet-app` (ADR-0008). It has no Dock
icon and stays hidden until its hotkey is pressed.

## Running it

```sh
cargo run -p valet-app
```

It reads the same configuration as the CLI (see [configuration](configuration.md)),
reloads it within a second of a change, and keeps the last valid one when an
edit has problems (run `valet validate`). There is no app bundle yet. In debug
builds, `VALET_SHOW_ON_START=1` shows the panel at startup.

## Keys

| Key | Does |
| --- | --- |
| `settings.hotkey` (default ⌥Space) | Show the launcher at the root list, or hide it |
| A command's `hotkey` | Show the launcher with that command open |
| Typing | Search; at the root list, `<keyword>` opens the command with that keyword, and `<quicklink keyword> <term>` (e.g. `npm react`) offers to search for the term |
| ↑ ↓ or ⌃P ⌃N | Move the selection (also in the action palette) |
| ↵ | Run the Enter action (at the root list: open the command) |
| ⇥ | Open the selected command with the current query |
| ⌘K | Open or close the action palette |
| ⌘R | Retry the source, ignoring the cache |
| ⌘, ⌃ or ⌥ chords | Run the action bound to that key; other chords (⌘A, ⌘V) edit text |
| esc | Close the palette, clear the query, go back, or hide; with `[settings] escape = "close"`, close the palette or hide |

Click a row to select it; double-click to run its Enter action. Hiding the
launcher returns focus to the previous app and resets it to the root list.

## Working on the frontend

The frontend is plain HTML, CSS and JavaScript in `crates/valet-app/ui`
(ADR-0011), linted and formatted by Biome in `just check`. To check it without
the app, serve the folder and open `dev.html`, which stubs Tauri with the
design canvas's screens:

```sh
python3 -m http.server --directory crates/valet-app/ui 8765
# http://localhost:8765/dev.html?screen=error&theme=light
```
