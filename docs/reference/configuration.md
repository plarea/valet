# Configuration

Valet is configured in TOML files that you can version with your dotfiles.
Check them with `valet validate`; the JSON Schema (`valet schema`) gives
editors completion and inline errors. The exact rules are in
[`openspec/specs/configuration`](../../openspec/specs/configuration/spec.md).

## Files

```text
$XDG_CONFIG_HOME/valet/   (default: ~/.config/valet/, on macOS too)
├── valet.toml            settings, environment, commands, sources
├── commands/*.toml       more commands and sources, merged in file-name order
└── bin/                  your plugins; on Valet's PATH
```

`commands/*.toml` files may contain only `[[command]]` and `[[source]]`.
A missing `valet.toml` means defaults and no commands.

## Complete example

```toml
#:schema ./schema.json

[settings]
hotkey = "alt+space"               # opens the launcher

[env]                              # applied over your login shell environment
PATH = ["~/.local/share/mise/shims", "$PATH"]

[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+v"
icon = { symbol = "clipboard" }
source = "builtin:clipboard"
actions = [
  { run = "builtin:clipboard.set" },                       # first action: Enter
  { key = "cmd+enter", run = "builtin:clipboard.paste" },
]

[[command]]
id = "plarea-repos"
name = "Plarea repos"
keyword = "gh"
source = { exec = ["plarea-repos"], cache = "1h" }
actions = [
  { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
  { key = "cmd+c", name = "Copy SSH clone URL", run = "builtin:copy", with = "{{data.sshUrl}}" },
  { key = "cmd+p", name = "Pull requests", push = "repo-prs", args = { repo = "plarea/{{title}}" } },
]

[[source]]                         # reusable and parameterized, used by `push`
id = "repo-prs"
name = "Pull requests"
exec = ["gh", "pr", "list", "-R", "{{args.repo}}", "--json", "number,title,url"]
item = { id = "{{url}}", title = "#{{number}} {{title}}" }
```

## `[settings]`

| Key | Default | Meaning |
| --- | --- | --- |
| `hotkey` | `"alt+space"` | Global key chord that opens the launcher |
| `clipboard_history` | `500` | Most unpinned clipboard history entries kept; `0` turns recording off |
| `apps_in_root` | `true` | Show installed apps (`builtin:apps`) in root search when typing |
| `root_order` | `"use"` | How root search orders rows: `"use"` ranks commands, quicklinks and apps in one list by match and how often you choose them, with "Frequently used" first when nothing is typed; `"kind"` keeps sections (Commands, Quick links, Applications) and shows only commands when nothing is typed. See [launcher](launcher.md#root-search-order) |
| `preview` | `true` | Whether the details pane starts shown in lists that have previews; ⌘Y shows and hides it. See [launcher](launcher.md#details-pane) |
| `escape` | `"back"` | What Escape does: `"back"` clears the query, then goes back a level, then hides; `"close"` hides at once |
| `launch_at_login` | `true` | Start Valet.app when you log in (applied when the app starts or reloads the config) |

## `[env]`

Variables for every plugin run, applied over the environment captured from
your login shell. A value is a string, or an array joined with `:`. `$VAR`
and `~` are expanded when the environment is resolved.

## `[[command]]`

| Key | Required | Meaning |
| --- | --- | --- |
| `id` | yes | Unique; lowercase letters, digits, `-`, `_`, `.` |
| `name` | yes | Shown in the launcher |
| `source` | one of `source`, `action` | `"builtin:<name>"`, the id of a `[[source]]`, or an inline exec source table |
| `actions` | with `source`, unless it is a built-in with defaults | At least one action |
| `action` | one of `source`, `action` | One action (`run` or `exec`) that Enter runs directly from root search; see below |
| `keyword` | no (not with `action`) | Typing it opens the command directly |
| `hotkey` | no | Global key chord that opens the command (or runs its `action`) |
| `icon` | no | `{ symbol = … }` (one of [Valet's icons](items.md#icons); others are a validation error), `{ path = … }`, `{ app = … }` or `{ emoji = … }` |
| `args` | no | Table passed to plugins as JSON in `VALET_ARGS` |
| `preview` | no (only with `source`) | `{ exec = [...], timeout = "5s" }`: a program that previews the selected item; see [preview programs](protocol.md#preview-programs). Its templates refer to the item's fields, like an action's |

A command with `action` instead of `source` is an **action command**: it
has no list, and Enter on it in root search (or its hotkey) runs the action
at once with no selected item, so templates cannot use item fields. The
launcher stays open and shows the action's message unless the action
closes it.

```toml
[[command]]
id = "clear-clipboard-5m"
name = "Clear clipboard: last 5 minutes"
action = { run = "builtin:clipboard.clear", with = "5m" }
```

## `[[quicklink]]`

A keyword search or bookmark opened from root search. Typing `npm react`
shows "Search npm for “react”"; Enter opens the URL in your default browser.

```toml
[[quicklink]]
keyword = "npm"
name = "npm"
url = "https://www.npmjs.com/search?q={{query}}"
hotkey = "ctrl+alt+n"              # optional: opens the launcher with `npm ` typed
```

| Key | Required | Meaning |
| --- | --- | --- |
| `keyword` | yes | One word typed before the term; unique across commands and quicklinks |
| `name` | yes | Shown in the launcher |
| `url` | yes | `{{query}}` is replaced by the percent-encoded term; without it the quicklink is a bookmark that opens at once |
| `icon` | no | As for commands |
| `hotkey` | no | Global key chord that opens the launcher with `<keyword>` typed |

Typing part of a quicklink's name also lists it; Enter or Tab fills in its
keyword. Quicklinks may be in `valet.toml` or `commands/*.toml`.

## Sources

An exec source (inline, or a `[[source]]` with an `id` and optional `name`):

| Key | Meaning |
| --- | --- |
| `exec` | Program and arguments, never run through a shell |
| `item` | Map raw JSON objects to items: `id`, `title`, optional `subtitle`, `keywords` |
| `cache` | How long results stay fresh, e.g. `"1h"`; stale results show at once and refresh in the background |
| `timeout` | Default `"10s"` |
| `query` | `true` to rerun the program on each keystroke instead of filtering its items |

Without `item`, the program must print [items](items.md). With `item`, it may
print any JSON objects (one per line, or one array), e.g. `gh … --json`.

## Actions

Each action has exactly one of:

| Key | Runs |
| --- | --- |
| `run = "builtin:<name>"` | A built-in action; `with` is the value it gets |
| `exec = [...]` | A program; the selected items arrive on stdin ([protocol](protocol.md)) |
| `push = "<source>"` | Shows that source's items as a new list; `args` parameterize it |

Optional: `key` (key chord), `name` (shown in the ⌘K palette), `args` (with
`exec` or `push`), `timeout` (default `"30s"`). Keys must be unique within a
command. If no action has `key = "enter"`, the first action also runs on
Enter.

## Templates

`exec`, `with`, `args` and `item` values may contain `{{path}}` placeholders:
`{{title}}`, `{{data.url}}`, `{{tags[0]}}`. For actions the path refers to
the selected item; for `item` to the raw JSON object; for sources to
`{{query}}` and `{{args.<name>}}`. Each `exec` element becomes exactly one
argument, so spaces and shell characters in values are safe. A placeholder
with no value is an error rather than an empty string.

## Values

- **Key chords:** modifiers `cmd`, `ctrl`, `alt` (or `opt`), `shift` and one
  key, joined with `+`: `cmd+shift+v`, `enter`, `cmd+,`, `f5`.
- **Durations:** `500ms`, `10s`, `5m`, `1h30m`, `2d`.

## Built-ins

Sources: `builtin:apps`, `builtin:clipboard`.

Actions: `builtin:open`, `builtin:copy`, `builtin:paste`, `builtin:reveal`,
`builtin:clipboard.set`, `builtin:clipboard.paste`, `builtin:clipboard.pin`,
`builtin:clipboard.delete`, `builtin:clipboard.clear`,
`builtin:app.open`, `builtin:app.reveal`, `builtin:app.quit`,
`builtin:reload-environment`.

Browser tabs are not a built-in: they are the `browser-tabs` plugin, which
`valet init` writes to `bin/browser-tabs`. See the
[cookbook recipe](../cookbook.md#browser-tabs). A config that still uses
`builtin:browser-tabs`, `builtin:tab.focus` or `builtin:tab.close` fails
validation with a pointer to it.

Every built-in in the catalog is implemented on macOS.

`builtin:paste` and `builtin:clipboard.paste` put the text on the clipboard,
close the launcher and press ⌘V in the app you were using. That needs the
Accessibility permission: the first time, macOS asks for it (System Settings →
Privacy & Security → Accessibility, listed as Valet; `valet setup` checks
it); until then the text is on the clipboard and ⌘V by hand works. When
Valet runs with `cargo run` instead of as Valet.app, macOS lists the
terminal instead. Paste works only in the launcher, not from `valet run`.

`valet list sources` and `valet list actions` describe each one.

`builtin:apps` lists the `.app` bundles in `/Applications`,
`/System/Applications` (and their `Utilities` folders), `~/Applications` and
the folders directly inside `/Applications`. A command with this source may
leave out `actions` and gets Open (↵, or brings a running app forward), Reveal
in Finder (⌘⇧F) and Quit (action palette):

```toml
[[command]]
id = "apps"
name = "Applications"
keyword = "a"
source = "builtin:apps"
```

`builtin:clipboard` lists text copied while the launcher runs, pinned entries
first, then newest first. Copies marked concealed or transient (password
managers) are never recorded. Its defaults are Copy to clipboard (↵), Paste
(⌘↵), Pin (⌘P) and Delete from history (⌃⌫), and in the action palette (⌘K)
Clear last 5 minutes, Clear last 15 minutes and Clear all history. Timed
clears keep pinned entries; clearing all deletes them too. The same from a
terminal: `valet clipboard clear [--last 5m]`. For another span, add an
action `{ name = "Clear last hour", run = "builtin:clipboard.clear", with = "1h" }`.

```toml
[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+v"
source = "builtin:clipboard"
```

## Checking a config

```sh
valet validate            # every problem, with file:line:column and a hint
valet validate --json     # the same, for scripts and agents
valet schema > ~/.config/valet/schema.json
```
