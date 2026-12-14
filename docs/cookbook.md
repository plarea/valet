# Cookbook

Copy a recipe into `~/.config/valet/valet.toml` (or its own file in
`~/.config/valet/commands/`), then check it with `valet validate` and try it
with `valet run <id>`. Every block here is loaded by Valet's tests, so it
stays valid. Scripts are in [`cookbook/bin/`](cookbook/bin/); copy them to
`~/.config/valet/bin/`, which is on Valet's `PATH`.

Each command can have its own global `hotkey` that opens it directly, from any
app, so every workflow gets a key of its own. The recipes use `ctrl+alt+<key>`,
which macOS and most apps leave free; pick any chords you like. `valet
validate` reports a chord used twice, and the launcher shows a notice if
another app already owns one.

## GitHub organisation repos

Needs the [GitHub CLI](https://cli.github.com) (`gh auth login`). Lists the
repos of an organisation (here `plarea`), refreshed hourly. Enter opens the
repo, ⌘C copies its SSH clone URL, ⌘P lists its open pull requests, where
Enter opens a pull request.

```toml
[[command]]
id = "plarea-repos"
name = "Plarea repos"
keyword = "gh"
hotkey = "ctrl+alt+g"
source = { exec = [
  "gh", "repo", "list", "plarea", "--limit", "500",
  "--json", "name,nameWithOwner,description,url,sshUrl",
], cache = "1h", item = { id = "{{url}}", title = "{{name}}", subtitle = "{{description}}" } }
actions = [
  { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
  { key = "cmd+c", name = "Copy SSH clone URL", run = "builtin:copy", with = "{{data.sshUrl}}" },
  { key = "cmd+p", name = "Pull requests", push = "repo-prs", args = { repo = "{{data.nameWithOwner}}" } },
]

[[source]]
id = "repo-prs"
name = "Pull requests"
exec = [
  "gh", "pr", "list", "-R", "{{args.repo}}", "--state", "open",
  "--json", "number,title,url,author",
]
item = { id = "{{url}}", title = "#{{number}} {{title}}", subtitle = "{{author.login}}" }
```

### README in the details pane

Add a preview program to the command above to show each repo's README beside
the list, with its branch and language as details. The program is
[`repo-readme`](cookbook/bin/repo-readme). Put it on your `PATH`, for example
in `~/.config/valet/bin/`. It runs when the selection rests on a repo, and
the result is kept until the list closes.

```toml
[[command]]
id = "plarea-repos-readme"
name = "Plarea repos"
source = { exec = [
  "gh", "repo", "list", "plarea", "--limit", "500",
  "--json", "name,nameWithOwner,description,url,sshUrl",
], cache = "1h", item = { id = "{{url}}", title = "{{name}}", subtitle = "{{description}}" } }
preview = { exec = ["repo-readme"] }
actions = [
  { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
]
```

A source can also put a `preview` object in each item directly; see
[previews](reference/items.md#previews).

## Search pull requests across an organisation

A query source: `gh` runs again as you type (after a short pause), searching
open pull requests in every repo of `plarea`.

```toml
[[command]]
id = "plarea-prs"
name = "Search Plarea pull requests"
keyword = "pr"
hotkey = "ctrl+alt+p"
source = { exec = [
  "gh", "search", "prs", "--owner", "plarea", "--state", "open", "--limit", "50",
  "--json", "number,title,url,repository", "--", "{{query}}",
], query = true, item = { id = "{{url}}", title = "#{{number}} {{title}}", subtitle = "{{repository.nameWithOwner}}" } }
actions = [
  { key = "enter", name = "Open in browser", run = "builtin:open", with = "{{data.url}}" },
  { key = "cmd+c", name = "Copy URL", run = "builtin:copy", with = "{{data.url}}" },
]
```

## Browser tabs

Switch to a tab of Brave by typing part of its title; ⌘C copies its URL, ⌘W
closes it and keeps the list open (the script prints a `reload` directive).
The tabs come from [`browser-tabs`](cookbook/bin/browser-tabs), a short
script that `valet init` writes to `~/.config/valet/bin/`; edit it to change
what it shows or does. macOS asks once whether Valet may control the
browser. For Chrome, Arc or Edge, use its name ("Google Chrome") instead of
"Brave Browser".

```toml
[[command]]
id = "tabs"
name = "Browser tabs"
keyword = "t"
hotkey = "cmd+shift+'"
icon = { symbol = "tabs" }
source = { exec = ["browser-tabs", "list", "Brave Browser"] }
actions = [
  { key = "enter", name = "Switch to tab", exec = ["browser-tabs", "focus", "{{data.browser}}", "{{id}}"] },
  { key = "cmd+c", name = "Copy URL", run = "builtin:copy", with = "{{data.url}}" },
  { key = "cmd+w", name = "Close tab", exec = ["browser-tabs", "close", "{{data.browser}}", "{{id}}"] },
]
```

Each tab's details pane shows its URL, the browser, and the window and
position of the tab.

If you set up Valet before `valet init` wrote the script, copy it from the
link above into `~/.config/valet/bin/` and make it executable
(`chmod +x`).

## Clipboard history

Enter copies the entry, ⌘↵ pastes it into the app you were using (needs the
Accessibility permission, asked for on first use), ⌘P pins, ⌃⌫ deletes.

```toml
[settings]
clipboard_history = 1000

[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+v"
source = "builtin:clipboard"
```

To make Enter paste instead, list the actions yourself:

```toml
[[command]]
id = "clipboard"
name = "Clipboard history"
hotkey = "cmd+shift+v"
source = "builtin:clipboard"
actions = [
  { key = "enter", run = "builtin:clipboard.paste" },
  { key = "cmd+c", run = "builtin:clipboard.set" },
  { key = "cmd+p", run = "builtin:clipboard.pin" },
  { key = "ctrl+backspace", run = "builtin:clipboard.delete" },
]
```

### Only pinned entries (built-in data in a plugin)

`valet source builtin:clipboard` prints the history as plugin items, so a
script can filter it and keep the built-in actions. Copy
[`cookbook/bin/pinned-clips`](cookbook/bin/pinned-clips) to
`~/.config/valet/bin/` (it needs `jq`):

```toml
[[command]]
id = "pinned"
name = "Pinned clips"
keyword = "pin"
source = { exec = ["pinned-clips"] }
actions = [
  { key = "enter", run = "builtin:clipboard.paste" },
  { key = "cmd+c", run = "builtin:clipboard.set" },
  { key = "cmd+p", name = "Unpin", run = "builtin:clipboard.pin" },
]
```

## Applications

Installed apps already show in root search; this gives them a keyword of
their own.

```toml
[[command]]
id = "apps"
name = "Applications"
keyword = "a"
hotkey = "ctrl+alt+a"
source = "builtin:apps"
```

The same list as plain data, for a script to filter or combine with its own
items (rows keep their app icons):

```toml
[[command]]
id = "apps-data"
name = "Applications (from valet source)"
source = { exec = ["valet", "source", "builtin:apps"] }
actions = [
  { key = "enter", run = "builtin:app.open" },
  { key = "cmd+shift+f", run = "builtin:app.reveal" },
]
```

## Recent downloads (a script plugin)

[`recent-files`](cookbook/bin/recent-files) prints the newest files in a
folder as items, one JSON object per line (needs `jq`). Any program that
does this is a source.

```toml
[[command]]
id = "downloads"
name = "Recent downloads"
keyword = "dl"
hotkey = "ctrl+alt+d"
source = { exec = ["recent-files"] }
actions = [
  { key = "enter", run = "builtin:open" },
  { key = "cmd+shift+f", run = "builtin:reveal" },
  { key = "cmd+c", name = "Copy path", run = "builtin:copy", with = "{{id}}" },
]
```

## Web searches (quicklinks)

Type the keyword, a space and a term in root search: `npm react`, `gh
tauri`, `mdn flexbox`. Enter opens the search in your default browser. A
quicklink's `hotkey` opens the launcher with its keyword already typed.

```toml
[[quicklink]]
keyword = "npm"
name = "npm"
url = "https://www.npmjs.com/search?q={{query}}"
hotkey = "ctrl+alt+n"

[[quicklink]]
keyword = "crate"
name = "crates.io"
url = "https://crates.io/search?q={{query}}"

[[quicklink]]
keyword = "ghs"
name = "GitHub"
url = "https://github.com/search?q={{query}}&type=repositories"

[[quicklink]]
keyword = "mdn"
name = "MDN"
url = "https://developer.mozilla.org/en-US/search?q={{query}}"

[[quicklink]]
keyword = "g"
name = "Google"
url = "https://www.google.com/search?q={{query}}"

# Without {{query}} it is a bookmark: Enter opens it at once.
[[quicklink]]
keyword = "plarea"
name = "Plarea on GitHub"
url = "https://github.com/plarea"
```

For a search that needs more than a URL, such as live suggestions, write a
query source: `source = { exec = ["my-search", "{{query}}"], query = true }`.

## Reload the environment

Valet reads `PATH` from your login shell when it starts. After installing a
tool, run this instead of restarting Valet. An action command runs one
action straight from root search: type `reload` and press Enter.

```toml
[[command]]
id = "reload-env"
name = "Reload environment"
action = { run = "builtin:reload-environment" }
```

## Clear clipboard history from root search

Type `clear` in root search, as in Alfred. Timed clears keep pinned
entries; "everything" deletes them too, so it is listed last.

```toml
[[command]]
id = "clear-clipboard-5m"
name = "Clear clipboard: last 5 minutes"
action = { run = "builtin:clipboard.clear", with = "5m" }

[[command]]
id = "clear-clipboard-15m"
name = "Clear clipboard: last 15 minutes"
action = { run = "builtin:clipboard.clear", with = "15m" }

[[command]]
id = "clear-clipboard-all"
name = "Clear clipboard: everything"
action = { run = "builtin:clipboard.clear", with = "all" }
```
