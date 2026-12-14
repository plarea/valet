# Command line

`valet` works on your configuration directly; the launcher does not need to
be running. Every command accepts `--config <dir>` (default
`$XDG_CONFIG_HOME/valet`, or `~/.config/valet`). Commands with `--json` print
one JSON document for scripts and agents.

| Command | Does |
| --- | --- |
| `valet validate [--json]` | Check the configuration; every problem with `file:line:column` and a hint. Exit 1 on problems. |
| `valet setup [--yes]` | Check step by step that Valet.app is installed and running, the config exists, Accessibility is on and Valet starts at login; explain Automation and the hotkey. On a terminal it offers to fix each failing step (start Valet, create the config, open the System Settings page); `--yes` accepts every offer. Exits 1 while a step needs attention. See [installing](../install.md). |
| `valet doctor [--json]` | Show the plugin environment: login shell capture, `PATH` with where each entry came from, config problems, programs that can't be found, and the running app's version and permissions (`app` in JSON; it does not affect the exit status). See [environment](environment.md). |
| `valet run <command> [-q <query>] [--json]` | Run a command's source the way the launcher does (environment, cache, mapping, ranking) and print the results, best first. `--json` prints the launcher's view: rows with highlight positions, counts, state, actions. Exit 1 if the source fails. |
| `valet run <command> --select <id> --action <key or name> [--dry-run]` | Run an action on one item. `--action` takes a key chord (`cmd+c`, `enter`) or an action name. `--dry-run` prints what would run (built-in and value, or argv, args and stdin) without running it. |
| `valet list commands\|sources\|actions\|quicklinks [--json]` | List configured commands, built-in and configured sources, built-in and configured actions, and quicklinks. |
| `valet schema` | Print the JSON Schema of config files. |
| `valet init [--force]` | Create the config directory with a starter `valet.toml` (never overwritten), `AGENTS.md` and `schema.json` (rewritten with `--force`). The launcher does this on first start. |
| `valet docs [topic]` | List the reference topics, or print one (`configuration`, `builtins`, `cookbook`, `items`, `protocol`, `environment`, `cli`, `launcher`); `all` prints everything, as in [`llms.txt`](../llms.txt). |
| `valet source <builtin> [-q <query>] [--args <json>]` | Print a built-in source's items (`builtin:apps`, `builtin:clipboard`; the prefix is optional) as plugin-protocol JSON Lines, unranked, as the launcher gets them. Use it in plugins: `source = { exec = ["valet", "source", "builtin:apps"] }`, or filter it in a script. Exit 2 for an unknown built-in, 1 if the source fails. |
| `valet clipboard clear [--last <duration>]` | Delete every clipboard history entry, pinned ones included; with `--last 5m` (or `15m`, `1h`, …) only unpinned entries copied that recently. Prints how many were deleted. |

## Examples

```sh
valet run repos --query val                      # ranked titles and subtitles
valet run repos --query val --json | jq '.sections[0].rows[0]'
valet run repos --select https://github.com/plarea/valet --action cmd+c --dry-run
valet list actions --json
valet source builtin:clipboard | jq -c 'select(.data.pinned)'
```

## Files Valet writes

| Path | Contents |
| --- | --- |
| `$XDG_DATA_HOME/valet/frecency.json` (default `~/.local/share/valet`) | How often and how recently you chose each item, per command, and what you chose after typing each root search query |
| `$XDG_DATA_HOME/valet/clipboard.sqlite` | Clipboard history (text only), recorded while the launcher runs |
| `$XDG_CACHE_HOME/valet/sources/` (default `~/.cache/valet`) | Cached source results for sources with `cache` |
| `$XDG_CACHE_HOME/valet/plugins/<command>/` | `VALET_CACHE_DIR` for plugins |

Built-ins work from the CLI as in the launcher (use `--dry-run` to see what
an action would do): `valet run clipboard` lists the history the launcher
recorded. Built-ins that are not implemented yet fail with "not available
yet".
