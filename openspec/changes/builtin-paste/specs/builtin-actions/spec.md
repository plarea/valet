# Builtin Actions Specification Delta

## ADDED Requirements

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
