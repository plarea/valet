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
closes it. macOS asks once whether Valet may control the browser. For another
Chromium-based browser, change `browser`.

```toml
[[command]]
id = "brave-tabs"
name = "Brave tabs"
keyword = "t"
hotkey = "ctrl+alt+t"
source = "builtin:browser-tabs"
args = { browser = "Brave Browser" }

[[command]]
id = "chrome-tabs"
name = "Chrome tabs"
source = "builtin:browser-tabs"
args = { browser = "Google Chrome" }
```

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

## Web search (a query source)

[`web-search`](cookbook/bin/web-search) turns the query into one item whose
id is a search URL (needs `jq`).

```toml
[[command]]
id = "web"
name = "Search the web"
keyword = "w"
source = { exec = ["web-search", "{{query}}"], query = true }
actions = [{ key = "enter", run = "builtin:open" }]
```

## Reload the environment

Valet reads `PATH` from your login shell when it starts. After installing a
tool, run this instead of restarting Valet. The source is a program that
prints one fixed item to act on.

```toml
[[command]]
id = "reload-env"
name = "Reload environment"
source = { exec = ["echo", '{"id": "reload", "title": "Reload PATH from my login shell"}'] }
actions = [{ key = "enter", run = "builtin:reload-environment" }]
```
