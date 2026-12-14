# Proposal

## Why

Rows for applications (root search and `builtin:apps`) show a generic app
glyph; the user wants each app's real icon, as in Alfred and Raycast.

## What Changes

- Rows whose item has `icon = { app = … }` (a path or bundle identifier)
  show that app's icon, rendered by macOS and served to the frontend from a
  `valeticon:` URL, loaded lazily per visible row and cached in memory.
- If the icon cannot be found, the row keeps the generic glyph.

## Capabilities

### Modified Capabilities

- `launcher-ui`: app icons in rows.

## Impact

`valet-platform` (`icon::png`, AppKit features), `valet-app` (URI scheme,
cache, CSP), frontend `icons.js` and CSS.
