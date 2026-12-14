# Design

## Context

The canvas shows the pane in six states: image, Markdown, browser tab,
loading, no preview, and preview error. Each state appears in dark and light.
The panel is 960 points wide. A 380-point results column has rows with a
26-point icon and the title above the subtitle. The pane is padded 16/18 and
holds a body, then a details list under a divider. Detail keys are 90 points
wide. The footer shows a "Preview ⌘Y" button, highlighted while the pane is
shown.

## Decisions

### D1: The preview object

Fields of `item.preview`, all optional:

| Field | Type | Shown as |
| --- | --- | --- |
| `markdown` | string | rendered Markdown |
| `text` | string | monospace text, wrapped |
| `image` | string | an absolute path to a PNG, JPEG, GIF, WebP or SVG file, fitted in a well |
| `url` | string | a header: the item's icon and title, then the URL in monospace |
| `meta` | array of `{"label", "value"}` | details rows under a divider |
| `message` | string | the line under "No preview" when there is no body and no `url` |

- Only one body is shown, in the order `image`, `markdown`, `text`.
- Fields with the wrong type are ignored, and so are `meta` entries missing
  a label or value. The pane must not fail because of one bad field.
- `meta` is an array, not an object, so that the order holds.

### D2: Preview programs

`preview = { exec = [...], timeout = "5s" }` on a `[[command]]`. Its `exec`
templates refer to the selected item's fields, as an action's do
(`{{id}}`, `{{data.url}}`).

The program gets `[item]` on stdin, as an action does, and has the plugin
environment. Its whole stdout must be one JSON object: the preview. The
default timeout is 10 seconds.

- Exit status 0 with an object: ready.
- Anything else: a failure, which keeps stderr for Open log.

The command's program also serves frames pushed from that command. An item
that has an inline `preview` never runs the program.

### D3: Engine state

- The session keeps preview results per frame, keyed by item id. These are
  `Loading`, `Ready(Preview)` or `Failed(Failure)`, and the cache is
  dropped with the frame.
- `Session::sync_preview()` returns `Effect::RunPreview` when the pane is
  shown, the selected item has no inline preview, its command has a
  program, and there is no entry for it yet. The app calls it after every
  input and event, so selection changes from any source are covered.
- The run waits 100 ms first. The driver keeps one preview task and
  replaces it on each new run, which also cancels the previous one.
- An `Event::PreviewDone` for an item is applied to its frame's cache. A
  result for an item that is no longer selected stays cached.
- Retry (⌘R) retries the frame's source when the source failed. Otherwise,
  if the selected item's preview failed, it removes that entry and runs it
  again. Open log likewise prefers the source banner's log, then the
  preview failure's.

### D4: When the pane shows

`View.preview` is `Some` when all of these hold:

- the setting or the toggle says shown;
- the top frame is not root search;
- the frame can preview: its command has a preview program, or any of its
  items has a `preview` object.

Otherwise it is `None`, and the panel keeps its 720-point single column. So
lists without previews look exactly as before.

`View.can_preview` controls the footer button, which appears whenever the
frame can preview, including when the pane is hidden.

The toggle is session state. It starts at `[settings] preview`, survives
closing and reopening, and is reset only by a config reload.

`PreviewView` has a `state`:

- `ready` with the parsed content: `html` for Markdown and `image_url` for
  images;
- `loading` with the program's name;
- `failed` with a title, message, detail and log, like the source banner;
- `empty` with the message.

`empty` is used when the selected item has no preview and no program, or
the program printed an object with no body and no `url`. With no selection
there is no pane content: the pane is still shown, with an empty state
without a message.

### D5: Markdown in Rust

`pulldown-cmark` renders Markdown with tables and strikethrough. Before the
HTML writer:

- raw HTML events become text, so they are escaped;
- link start and end events are removed, keeping their text;
- images become their alt text.

The webview receives HTML that holds only formatting tags. The CSP blocks
scripts in any case. This needs a new dependency and was a choice between
options, so it is recorded in ADR-0014.

### D6: Images

`image` is a local path. The view carries
`valetpreview://localhost/<percent-encoded path>`, built in core so the
frontend needs no knowledge of the scheme.

The app's scheme handler serves a file only when all of these hold:

- the path is absolute;
- the extension is `png`, `jpg`, `jpeg`, `gif`, `webp` or `svg`;
- the file is a regular file under 20 MB.

Anything else is a 404, and the frontend then shows the empty state. The
CSP adds `valetpreview:` to `img-src`. Remote images are not supported:
loading them would tell a server what you look at.

### D7: Window width

The app tracks the width it last set: 720 or 960 logical points. Each
`emit` compares `view.preview.is_some()` with it and, on a change, resizes
the window, keeping its center. The height stays 486.

A command opened by its hotkey is shown only after its first view is
applied, so it opens at the right width without visibly jumping.

### D8: Rows in the split layout

In split mode each row stacks its title over its subtitle (13.5 and
11.5 points), with a 26-point icon. Keyword pills and hotkey caps stay at
the right. The frontend wraps title and subtitle in a `.text` element:

- in the single column it uses `display: contents`, so the layout is
  unchanged;
- in split mode it is a column.

### D9: Built-in and cookbook previews

- Clipboard history items get `preview.text` with the whole entry, plus
  `meta`:
  - Characters;
  - Lines;
  - Copied, as a date and time;
  - Pinned, when it applies.
- The browser-tabs script adds `preview.url` (the tab's URL) and `meta`:
  Browser, Window and Tab.

## Risks / Trade-offs

- A preview program per selection change could start many processes while
  scrolling. The 100 ms debounce, cancelling and the per-frame cache keep
  this to the items you actually stop on.
- Rendering Markdown in core adds a dependency. It is pure Rust and MIT
  licensed, and keeping it out of the frontend matches ADR-0011.
