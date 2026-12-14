# Proposal

## Why

The user moves through lists with Control-N and Control-P (Emacs and
terminal habit, also supported by Alfred and Raycast). Today only ↑ and ↓
move the selection.

## What Changes

- ⌃N moves the selection down and ⌃P up, in the list and in the action
  palette, like ↓ and ↑. They take precedence over actions bound to the
  same chords, as the arrows do.

## Capabilities

### Modified Capabilities

- `launcher-ui`: the Keyboard requirement gains ⌃N and ⌃P.

## Impact

`crates/valet-app/ui/main.js`; `docs/reference/launcher.md`.
