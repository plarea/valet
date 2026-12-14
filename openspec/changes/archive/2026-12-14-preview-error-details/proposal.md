# Proposal

## Why

The design's "Preview error" artboard shows details rows (`Repository:
plarea/eval-harness`) under the failure card. Valet showed none: details
came only from the preview object, and a failed program prints none.

## What Changes

- An item's `preview` that has only `meta` (and maybe `message`), with no
  body and no `url`, no longer stops its command's preview program from
  running. Its rows are the item's own details.
- The failure state shows the item's details rows under the warning.
- A program result without `meta` shows the item's details rows.
- The view's `failed` pane gains `meta`. The frontend renders it, and the
  dev mock's error screen shows it, as on the canvas.

## Capabilities

### Modified Capabilities

- `preview-pane`: when a program runs despite an inline `preview`, and
  details rows in the failed state.

## Impact

- `valet-core`: `engine/preview.rs` and `engine/view.rs`.
- Frontend: `main.js`, `dev.js`.
- Docs: items and protocol references.
