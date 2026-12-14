# builtin-clipboard Specification

## Purpose

Clipboard history: recording copied text and the `builtin:clipboard` source
and actions.

## Requirements

### Requirement: Recording

While the launcher app runs and `clipboard_history` is above zero, it SHALL
record each new clipboard text in the history in the data directory. It SHALL
NOT record a change whose types include `org.nspasteboard.ConcealedType` or
`org.nspasteboard.TransientType`, nor empty or whitespace-only text. Recording
text already in the history SHALL move that entry to the top and keep its id.
Unpinned entries beyond `clipboard_history` SHALL be deleted, oldest first.

#### Scenario: Password manager copy

- **WHEN** a password manager copies a password marked concealed
- **THEN** it does not appear in the history

#### Scenario: Copy again

- **WHEN** text already in the history is copied again
- **THEN** its entry becomes the newest, with the same id

### Requirement: Clipboard source

`builtin:clipboard` SHALL list the history: pinned entries first, then newest
first. Each item's id SHALL be the entry id, its title the first non-blank
line (at most 200 characters), and `data.text` the full text.

#### Scenario: Multi-line entry

- **WHEN** the history holds "first\nsecond"
- **THEN** the item's title is `first` and `data.text` is "first\nsecond"

### Requirement: Clipboard actions

`clipboard.set` SHALL put each selected entry's `data.text` (or `with`) on the
clipboard and close the launcher. `clipboard.pin` SHALL toggle whether the
entries are pinned and `clipboard.delete` SHALL remove them; both SHALL keep
the launcher open and reload the list.

#### Scenario: Delete

- **WHEN** Delete from history is run on an entry
- **THEN** the entry is gone from the history and from the shown list

### Requirement: Default clipboard actions

A command with `source = "builtin:clipboard"` and no `actions` SHALL get Copy
to clipboard (enter), Pin (cmd+p) and Delete from history (ctrl+backspace).

#### Scenario: Minimal command

- **WHEN** a command has `source = "builtin:clipboard"` and no actions
- **THEN** `valet list actions` shows those three actions for it

### Requirement: Clearing history

`valet clipboard clear` SHALL delete every entry, pinned ones included. With `--last <duration>` it SHALL delete only unpinned entries copied within that duration. It SHALL print the number of entries deleted.

#### Scenario: Clear

- **WHEN** the user runs `valet clipboard clear`
- **THEN** `valet run clipboard` lists no items

#### Scenario: Clear the last 5 minutes

- **WHEN** history has an entry copied 2 minutes ago, one copied an hour ago, and a pinned one copied 1 minute ago, and the user runs `valet clipboard clear --last 5m`
- **THEN** only the entry copied 2 minutes ago is deleted

### Requirement: Paste from history

`clipboard.paste` SHALL put the selected entry's full text on the clipboard,
close the launcher and paste it as `builtin:paste` does. Commands with
`source = "builtin:clipboard"` and no `actions` SHALL also get Paste on
`cmd+enter`.

#### Scenario: Multi-line paste

- **WHEN** Paste runs on the entry "first\nsecond"
- **THEN** "first\nsecond" is pasted into the previous app

### Requirement: Clear action

`builtin:clipboard.clear` SHALL clear history like `valet clipboard clear`, with `with` set to a duration (`--last`) or `all`, and reload the list. Clipboard commands without `actions` SHALL get palette actions "Clear last 5 minutes" (`5m`), "Clear last 15 minutes" (`15m`) and "Clear all history" (`all`), with no keys.

#### Scenario: From the palette

- **WHEN** the user opens the palette in clipboard history and runs "Clear last 15 minutes"
- **THEN** unpinned entries from the last 15 minutes are deleted and the list reloads
