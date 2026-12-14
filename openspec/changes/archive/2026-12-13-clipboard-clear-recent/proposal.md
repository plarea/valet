# Proposal

## Why

After copying something sensitive, the user wants to remove just the recent
part of clipboard history, as Alfred offers: clear the last 5 minutes, the
last 15 minutes, or everything. Today `valet clipboard clear` can only
delete everything, and only from a terminal.

## What Changes

- `valet clipboard clear --last <duration>` (e.g. `5m`, `15m`, `1h`)
  deletes unpinned entries copied within that time; without `--last` it
  deletes everything, as now. It prints how many entries were deleted.
- A built-in action `clipboard.clear` whose `with` is a duration or `all`.
  Clipboard commands without `actions` get three palette actions: Clear last
  5 minutes, Clear last 15 minutes, Clear all history. The list reloads.

## Capabilities

### Modified Capabilities

- `builtin-clipboard`: clearing recent history, from the CLI and the palette.

## Impact

`valet-builtins` (`History::clear_since`, the action), `valet-core`
(catalog, clipboard defaults), `valet-cli` (`--last`), docs.
