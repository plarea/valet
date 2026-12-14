# Design

## Decisions

### D1: Apps are the root frame's items

The root frame already has `items`, `ranked` and a source state. Its items
are the apps; `ranked` lists commands (indices below the command count) and
then apps (offset by the command count), so selection, rows and Enter keep
working on one list.

### D2: Root actions come from the built-in defaults

`config::default_actions("apps")` builds the same actions a command with
`source = "builtin:apps"` gets; the session uses them when an app row is
selected.

### D3: No cache

Scanning the Applications folders takes milliseconds, so the root run has no
cache and runs once per session (and on config reload).
