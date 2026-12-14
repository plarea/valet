# builtin-actions Specification

## Purpose

The built-in actions that act on an item's URL, path or text: open, copy and
reveal.

## Requirements

### Requirement: Open

`builtin:open` SHALL open its value (`with`, or the item id) with the system's
default handler (`/usr/bin/open` on macOS) and close the launcher. A failure
SHALL be reported with the program's stderr.

#### Scenario: Open a URL

- **WHEN** `builtin:open` runs with `with = "{{data.url}}"` on a repository
- **THEN** the repository's URL opens in the default browser and the launcher closes

### Requirement: Copy

`builtin:copy` SHALL put its value (`with`, or the item title) on the
clipboard and close the launcher with the notification `Copied`.

#### Scenario: Copy a clone URL

- **WHEN** `builtin:copy` runs with `with = "{{data.sshUrl}}"`
- **THEN** the clipboard holds the SSH clone URL

### Requirement: Reveal

`builtin:reveal` SHALL show its value (`with`, or the item id) as a file in
Finder and close the launcher.

#### Scenario: Reveal a file

- **WHEN** `builtin:reveal` runs on an item whose id is a file path
- **THEN** Finder shows the file selected

### Requirement: Unimplemented built-ins

Built-ins without an implementation SHALL keep failing with
`builtin:<name> is not available yet`, and on platforms without the needed
programs open, copy and reveal SHALL fail with
`builtin:<name> is not available on this platform`.

#### Scenario: Paste

- **WHEN** `builtin:paste` runs
- **THEN** it fails with `builtin:paste is not available yet`

### Requirement: Paste action

`builtin:paste` SHALL put `with` (default: the selected item's title) on the
clipboard, close the launcher and send ⌘V to the previously active app. It
SHALL work only in the launcher: elsewhere it SHALL fail with "builtin:paste
works only in the launcher" without changing the clipboard.

#### Scenario: Paste a snippet

- **WHEN** an action `{ run = "builtin:paste", with = "{{data.body}}" }` runs
- **THEN** the body is on the clipboard and is pasted into the previous app

#### Scenario: From the CLI

- **WHEN** `valet run snippets --select x --action enter` runs a paste action
- **THEN** it fails with "builtin:paste works only in the launcher"

### Requirement: Accessibility permission

Before sending ⌘V the launcher SHALL check the Accessibility permission. If
it is missing, it SHALL NOT send keystrokes, SHALL ask macOS to show its
permission prompt, and SHALL leave the text on the clipboard.

#### Scenario: Not yet allowed

- **WHEN** Valet lacks Accessibility permission and a paste action runs
- **THEN** macOS shows the permission prompt and the text is on the clipboard
