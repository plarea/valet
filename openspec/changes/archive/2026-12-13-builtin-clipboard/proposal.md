# Proposal

## Why

Clipboard history is one of the four workflows Valet was started for
(docs/design.md §2). The catalog already names `builtin:clipboard` and its
actions, but they fail with "not available yet".

## What Changes

- The launcher app watches the system clipboard and records copied **text**
  in a SQLite history in the data directory. Entries marked concealed or
  transient (password managers) are never recorded. Images and files are out of
  scope for this change.
- `builtin:clipboard` lists the history, pinned entries first, then newest
  first. `valet run clipboard` reads the same history.
- Actions: `clipboard.set` (put an entry back on the clipboard),
  `clipboard.pin` (new; pin or unpin), `clipboard.delete`. A command with
  `source = "builtin:clipboard"` and no `actions` gets these as defaults.
- `[settings] clipboard_history` (default 500) caps unpinned entries; `0`
  turns recording off. `valet clipboard clear` empties the history.
- A built-in action may ask for its list to be reloaded (used by pin and
  delete).
- Pasting (`clipboard.paste`, `paste`) and the Accessibility permission it
  needs are a separate change, `builtin-paste`.

## Capabilities

### New Capabilities

- `builtin-clipboard`: the history, its source and actions.

### Modified Capabilities

- `configuration`: `clipboard_history` setting.
- `engine`: actions that reload their list.

## Impact

- New dependency `rusqlite` (bundled SQLite) in `valet-builtins`, as chosen in
  docs/design.md §8.
- `valet-platform` gains pasteboard reading (macOS); `valet-app` polls it.
