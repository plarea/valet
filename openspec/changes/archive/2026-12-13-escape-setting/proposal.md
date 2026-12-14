# Proposal

## Why

The user wants Escape to close Valet at once, as in Alfred, rather than
clear the query and go back one level first (Raycast's behavior, today's
default).

## What Changes

- `[settings] escape`: `"back"` (default, unchanged) or `"close"`. With
  `"close"`, Escape closes the launcher from anywhere; an open action
  palette still closes first.
- In close mode the view never offers "esc back" / "Back to …".

## Capabilities

### Modified Capabilities

- `engine`: Escape follows the setting.
- `configuration`: the `escape` setting.

## Impact

`valet-core` config and session/view; docs.
