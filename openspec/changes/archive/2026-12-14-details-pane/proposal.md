# Proposal

## Why

The design canvas ("Split pane — content types and states") adds a details
pane beside the results. The selected item's preview appears on the right
(image, Markdown, a page's title and URL) with key/value details under it.
The pane also has loading, empty and error states. Items have had a
reserved `preview` field since the item model was written, but nothing reads
it.

## What Changes

- **Preview content.** The item's `preview` object is now read:
  - `markdown`, `text` or `image` is the body;
  - `url` adds a header with the item's icon, title and the URL;
  - `meta` is a list of `{label, value}` rows;
  - `message` explains an empty preview.

  Unknown or mistyped fields are ignored.

- **Preview programs** (a primitive, per ADR-0013). A command can set
  `preview = { exec = [...] }`. When an item without an inline preview is
  selected, the program runs with that item on stdin and prints one preview
  object.
  - Runs are debounced while moving through the list, and a new selection
    cancels the run.
  - Results are cached for the frame.
  - While the program runs the pane shows a loading state. A failure shows
    the error with Retry (⌘R) and Open log.

- **Split layout.** In a list that can preview (its command has a preview
  program, or one of its items has a preview), the panel widens from 720 to
  960 points. The results take a 380-point column, with each row's title
  above its subtitle. The pane fills the rest.

- **Toggle.** ⌘Y, or the footer's "Preview ⌘Y" button, shows and hides the
  pane. The new setting `[settings] preview` (default `true`) chooses
  whether it starts shown.

- **Markdown** is rendered to HTML in Rust with `pulldown-cmark`. Raw HTML
  is escaped, links become plain text and images are dropped (ADR-0014).

- **Images** are local files served to the webview by a `valetpreview:`
  URI scheme that answers only for image files.

- Clipboard history items carry a text preview of the whole entry. The
  browser-tabs cookbook script adds a URL preview with the browser, window
  and tab position as details.

## Capabilities

### New Capabilities

- `preview-pane`: preview content, preview programs, the pane's states, the
  split layout, the toggle and its setting.

### Modified Capabilities

- `item-model`: `preview` stays as given in the item model, and the preview
  pane interprets it.

## Impact

- `valet-core`:
  - a new `preview` module (content parsing, Markdown);
  - engine preview state, `Effect::RunPreview` and `Event::PreviewDone`;
  - the driver's preview task and `protocol::run_preview`;
  - config `preview` on commands and in settings, plus the schema.
- `valet-app`:
  - the window's width follows the view;
  - the `valetpreview:` scheme, the CSP, the ⌘Y input, and Retry and Open log
    for previews.
- Frontend: `main.js`, `styles.css`, `dev.js` (split-pane screens).
- `valet-builtins`: clipboard items get `preview`.
- Docs: items and protocol reference, configuration, launcher, cookbook,
  ADR-0014.
- New dependency: `pulldown-cmark`, with only its `html` feature.
