# Configuring Valet

This folder configures Valet, a
keyboard launcher. You can change it without the launcher's window: every
step has a command-line check. This file is Valet's; `valet init --force`
rewrites it.

## Files

| Path | What it is |
| --- | --- |
| `valet.toml` | Settings, `[env]`, commands and sources |
| `commands/*.toml` | More `[[command]]` and `[[source]]` tables, merged in file-name order |
| `bin/` | Scripts used by commands; on Valet's `PATH` |
| `schema.json` | JSON Schema of the config, for editors (`#:schema ./schema.json`) |

## The loop

```sh
valet validate                     # every problem with file:line:column and a fix
valet list commands                # what is configured
valet list actions --json          # every built-in and configured action
valet run <command> --json         # what the launcher would show, ranked
valet run <command> -q "text"      # filtered by a query
valet run <command> --select <id> --action <key> --dry-run   # what an action would run
valet doctor                       # PATH and missing programs, if a command fails
valet setup                        # Valet.app running, permissions, launch at login
```

Edit, then `valet validate`, then `valet run`. The launcher reloads the
config by itself.

## How commands work

A **command** is a **source** of items plus **actions** on the selected item.

- A source is a built-in (`source = "builtin:clipboard"`) or a program:
  `source = { exec = ["my-script", "--flag"] }`. Programs print one JSON item
  per line: `{"id": "...", "title": "...", "subtitle": "...", "data": {...}}`.
  For tools that print other JSON (`gh --json`, `curl`), map it with
  `item = { id = "{{url}}", title = "{{name}}" }` instead of writing a script.
- `cache = "1h"` shows cached items at once and refreshes them in the
  background. `query = true` reruns the source as the user types (`{{query}}`).
- An action runs a built-in (`run = "builtin:open", with = "{{data.url}}"`),
  a program (`exec = ["my-action", "{{id}}"]`, items on stdin as JSON), or
  opens another list (`push = "<source id>", args = { ... }`).
- `{{title}}`, `{{data.url}}`, `{{args.repo}}` are replaced inside single
  arguments. `exec` is always an array: there is no shell unless you write
  `["sh", "-c", "..."]`.
- The first action runs on Enter; give others `key = "cmd+c"` and so on.
  Built-in sources (`builtin:apps`, `builtin:clipboard`) come with default
  actions when `actions` is left out.
- Prefer plugins to new built-ins: `bin/` is on the plugins' `PATH`, and
  `bin/browser-tabs` is a complete example (a source plus actions that print
  `notify` and `reload` directives).

## Quicklinks

`[[quicklink]]` tables (`keyword`, `name`, `url` with `{{query}}`, optional
`hotkey`) open a URL from root search: `npm react` opens npm's search for
"react". `valet list quicklinks` shows them.

## More

`valet docs` lists the reference topics: `valet docs configuration`,
`valet docs items`, `valet docs protocol`, `valet docs builtins`,
`valet docs cookbook` (copyable recipes), or `valet docs all` for everything.
