# Proposal

## Why

The user wants to type `npm react` and land on npm's search results for
"react": a keyword, a space, then a term that is put into a URL and opened in
the browser. Alfred calls these web searches, Raycast quicklinks. Today it
needs a query-source script per site (the cookbook's `web-search`); it should
be one line of config.

## What Changes

- New `[[quicklink]]` tables: `keyword`, `name`, `url` with a `{{query}}`
  placeholder (percent-encoded when filled), optional `icon` and `hotkey`.
  A URL without a placeholder is a bookmark.
- In root search, typing the keyword and a space puts that quicklink first:
  "Search npm for “react”"; Enter opens the URL in the default browser and
  closes the launcher.
- Typing part of a quicklink's name or keyword also lists it; Enter or Tab
  on it fills in `npm` so the term can be typed (a bookmark opens at once).
- A quicklink's `hotkey` opens the launcher with `<keyword>` already typed,
  so each search can have its own global key.
- `valet validate` checks quicklinks (keyword unique across commands and
  quicklinks, no spaces, placeholders limited to `query`, hotkeys unique);
  `valet list quicklinks` lists them.

## Capabilities

### New Capabilities

- `quicklinks`: root-search behaviour of quicklinks.

### Modified Capabilities

- `configuration`: the `[[quicklink]]` table.

## Impact

`valet-core` config, session and view; `valet-app` hotkeys; `valet-cli list`;
docs, cookbook and starter config.
