# Builtin Clipboard Specification Delta

## ADDED Requirements

### Requirement: Paste from history

`clipboard.paste` SHALL put the selected entry's full text on the clipboard,
close the launcher and paste it as `builtin:paste` does. Commands with
`source = "builtin:clipboard"` and no `actions` SHALL also get Paste on
`cmd+enter`.

#### Scenario: Multi-line paste

- **WHEN** Paste runs on the entry "first\nsecond"
- **THEN** "first\nsecond" is pasted into the previous app
