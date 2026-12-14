# Proposal

## Why

Pasting a clipboard entry, snippet or URL straight into the app you were
using is the point of a launcher's clipboard history (docs/design.md §2, §8).
`builtin:paste` and `builtin:clipboard.paste` are in the catalog but fail with
"not available yet".

## What Changes

- `builtin:paste` puts `with` (default: the item title) on the clipboard, and
  `builtin:clipboard.paste` puts a history entry's full text there; then the
  launcher closes, focus returns to the previous app and Valet sends ⌘V.
- Sending keystrokes needs the macOS **Accessibility** permission. When Valet
  doesn't have it, it asks macOS to show the permission prompt and leaves the
  text on the clipboard, so ⌘V by hand still works.
- The clipboard source's default actions gain Paste (⌘↵).
- Paste works only in the launcher; from `valet run` it fails with a message
  saying so.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `builtin-actions`: the paste action.
- `builtin-clipboard`: clipboard.paste and its default key.
- `engine`: an outcome and effect that paste after closing.

## Impact

- `valet-platform` gains `accessibility` (trust check and prompt) and
  `keyboard::paste` (posts ⌘V), both macOS FFI.
- `valet-app` handles the new `Effect::Paste`.
