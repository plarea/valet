# Tasks

## 1. Core

- [x] 1.1 `preview` module: parse a preview object leniently (D1), render safe Markdown with `pulldown-cmark` (D5), build `valetpreview:` image URLs (D6); unit tests; ADR-0014
- [x] 1.2 Config: `preview = { exec, timeout }` on commands, `[settings] preview`, resolution, schema, validation tests
- [x] 1.3 `protocol::run_preview`: `[item]` on stdin, one JSON object on stdout, 10 s default timeout; tests with a script plugin

## 2. Engine

- [x] 2.1 Per-frame preview cache, `sync_preview`, `Effect::RunPreview`, `Event::PreviewDone`, the driver's single preview task with a 100 ms delay (D3)
- [x] 2.2 `View.preview` and `View.can_preview` (D4), the toggle, retry and open-log of failed previews
- [x] 2.3 Engine tests: inline preview, program run, inline wins, cache on return, debounce/cancel, failure and retry, toggle, setting off, list without previews, pushed frames

## 3. App and frontend

- [x] 3.1 App: `sync_preview` in `apply`, window width follows the view keeping its center, hotkey-opened commands shown after their first view (D7), `valetpreview:` scheme and CSP, ⌘Y input, open-log for previews
- [x] 3.2 Frontend: split layout and stacked rows (D8), pane states matching the canvas, Preview ⌘Y footer button
- [x] 3.3 `dev.js`: the six split-pane screens; compare each against the canvas in both themes

## 4. Built-ins, cookbook and docs

- [x] 4.1 Clipboard history items carry `preview` (D9); browser-tabs script adds `preview` with url and details
- [x] 4.2 Docs: items, protocol, configuration, launcher references, cookbook preview recipe, llms.txt; `just check`
