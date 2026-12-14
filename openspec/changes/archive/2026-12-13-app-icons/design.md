# Design

## Decisions

### D1: A custom URI scheme, not data in the view

The view is re-sent on every keystroke; embedding base64 PNG images would make
each update hundreds of kilobytes. An `<img src="valeticon://localhost/…">`
is fetched once per icon by the webview, only for rows on screen, and the
app answers from an in-memory cache (`register_asynchronous_uri_scheme_protocol`,
rendering on a worker thread).

### D2: Rendered by AppKit

`NSWorkspace.iconForFile` covers icons in asset catalogs as well as
`.icns` files, and matches what Finder shows (including the system's
light/dark icon style). It is drawn into a 64-pixel RGBA bitmap (32 points
at 2x) and encoded as PNG. Bundle identifiers resolve through
`URLForApplicationWithBundleIdentifier`.
