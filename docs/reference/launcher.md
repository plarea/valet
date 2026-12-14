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
| `settings.hotkey` (default ⌥Space) | Show the launcher in root search, or hide it |
| A command's `hotkey` | Show the launcher with that command open |
| Typing | Search; in root search, `<keyword>` opens the command with that keyword, and `<quicklink keyword> <term>` (e.g. `npm react`) offers to search for the term |
| ↑ ↓ or ⌃P ⌃N | Move the selection (also in the action palette) |
| ↵ | Run the Enter action (in root search: open the command) |
| ⇥ | Open the selected command with the current query |
| ⌘K | Open or close the action palette |
| ⌘R | Retry the source, ignoring the cache; or retry a failed preview |
| ⌘Y | Show or hide the details pane |
| ⌘, ⌃ or ⌥ chords | Run the action bound to that key; other chords (⌘A, ⌘V) edit text |
| esc | Close the palette, clear the query, go back, or hide; with `[settings] escape = "close"`, close the palette or hide |

Click a row to select it; double-click to run its Enter action. Hiding the
launcher returns focus to the previous app and resets it to root search.

## Root search order

Root search learns from what you choose (`[settings] root_order = "use"`,
the default):

- **Typing** ranks commands, quicklinks and apps together in one list, by
  how well they match plus how often and how recently you chose them.
- **Learned queries:** what you choose after typing something is remembered
  for that query. Choosing Safari after typing `saf` makes `saf`, and also
  `s` and `sa`, favour Safari next time. A much closer match still wins:
  `clo` finds Clock even if you once chose Clipboard history after `c`.
- **Nothing typed:** "Frequently used" lists up to 8 commands, quicklinks
  and apps you use most, followed by your other commands in config order.

Uses fade by half every 7 days. They are stored in `frecency.json` in the
data directory (`~/.local/share/valet`); deleting it starts over. With
`root_order = "kind"`, results stay in fixed sections and only commands are
shown when nothing is typed.

## Details pane

A list whose items have a [`preview`](items.md#previews), or whose command
has a [preview program](protocol.md#preview-programs), shows the selected
item's preview beside the results. The launcher widens from 720 to 960
points, and each row shows its subtitle under its title. The pane shows
Markdown, text, an image, or a page's title and URL, with details rows
under it. While a preview program runs it shows a loading state; if the
program fails it shows the error with Retry (⌘R) and Open log.

⌘Y, or the footer's Preview button, shows and hides the pane until the
configuration is reloaded. `[settings] preview = false` starts with it
hidden. Root search and lists without previews keep the narrow layout.

Clipboard history shows the whole entry with its size and age, and the
[browser tabs](../cookbook.md#browser-tabs) recipe shows each tab's URL,
window and position.

## Working on the frontend

The frontend is plain HTML, CSS and JavaScript in `crates/valet-app/ui`
(ADR-0011), linted and formatted by Biome in `just check`. To check it without
the app, serve `crates/valet-app` and open `ui/dev.html`, which stubs Tauri
with the design canvas's screens:

```sh
python3 -m http.server --directory crates/valet-app 8765
# http://localhost:8765/ui/dev.html?screen=error&theme=light
```

The screens are real engine views in `crates/valet-app/fixtures/views.json`,
built by a valet-core test from fixed events. When a change to the view
makes that test fail, run `just fixtures` to rewrite the file and review the
difference.

The frontend's decisions (which input a key sends, highlighting, the parts
of the details pane) are in `ui/model.js`, which must not touch the DOM.
`crates/valet-app/test/ui.test.mjs` tests them against the fixtures with
Node's test runner, in `just test`.
