## MODIFIED Requirements

### Requirement: Clearing history

`valet clipboard clear` SHALL delete every entry, pinned ones included. With `--last <duration>` it SHALL delete only unpinned entries copied within that duration. It SHALL print the number of entries deleted.

#### Scenario: Clear

- **WHEN** the user runs `valet clipboard clear`
- **THEN** `valet run clipboard` lists no items

#### Scenario: Clear the last 5 minutes

- **WHEN** history has an entry copied 2 minutes ago, one copied an hour ago, and a pinned one copied 1 minute ago, and the user runs `valet clipboard clear --last 5m`
- **THEN** only the entry copied 2 minutes ago is deleted

## ADDED Requirements

### Requirement: Clear action

`builtin:clipboard.clear` SHALL clear history like `valet clipboard clear`, with `with` set to a duration (`--last`) or `all`, and reload the list. Clipboard commands without `actions` SHALL get palette actions "Clear last 5 minutes" (`5m`), "Clear last 15 minutes" (`15m`) and "Clear all history" (`all`), with no keys.

#### Scenario: From the palette

- **WHEN** the user opens the palette in clipboard history and runs "Clear last 15 minutes"
- **THEN** unpinned entries from the last 15 minutes are deleted and the list reloads
