# Proposal

## Why

The configuration says what to run; nothing yet runs it interactively. The
launcher UI, `valet run` and tests all need one engine that turns a command
into ranked, highlighted results, runs actions, and navigates drill-downs
(`docs/design.md` §3, §3.5, §3.6). The design canvas's Native core flow fixes
what that engine must expose: breadcrumbs, sections of rows with match
highlights, counts such as "4 of 37", loading and "Refreshing…" states, an
error banner over cached results, and an action palette.

## What Changes

- A fuzzy matcher with character match positions (ADR-0010).
- Ranking that combines match score with per-command frecency, persisted
  locally.
- A pure session state machine: root list of commands, keyword and Tab
  shortcuts, query, selection, action selection by key or palette, push and
  pop of drill-down frames, and source events.
- A serializable view snapshot that the UI renders and `valet run --json`
  prints.
- A driver that executes the session's effects: runs exec sources (streaming
  JSON Lines, or buffered raw JSON for `item` mappings), runs actions, calls
  built-ins through a trait, debounces query sources, and serves the
  stale-while-revalidate cache.
- `valet run` and `valet list` in the CLI.
- `run_source` and `run_action` futures become `Send`.

## Capabilities

### New Capabilities

- `engine`: sessions, navigation, actions, source states, caching, the view.
- `ranking`: fuzzy matching, frecency, result order.

### Modified Capabilities

- `cli`: adds `run` and `list`.

## Impact

- New modules in `valet-core`: `matcher`, `ranking`, `frecency`, `cache`,
  `mapping`, `engine`. Data in `$XDG_DATA_HOME/valet` (default
  `~/.local/share/valet`), caches in `$XDG_CACHE_HOME/valet` (default
  `~/.cache/valet`).
- Built-in sources and actions are not implemented here; without a provider
  they fail with "not available yet".
