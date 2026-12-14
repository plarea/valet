---
status: accepted
date: 2026-12-14
decision-makers: Valet maintainers
---

# Render Markdown previews in Rust with pulldown-cmark

## Context and Problem Statement

The details pane shows previews that plugins provide, and Markdown is the
most common kind (a README, notes, a pull request description). Something
has to turn Markdown into what the webview displays. That output comes from
programs Valet does not control, so it must not be able to run script,
navigate the launcher's webview or load remote content.

Where should Markdown be rendered, and with what?

## Decision Drivers

* The frontend has no build step or packages
  ([ADR-0011](0011-launcher-frontend-toolchain.md)).
* Plugin output is untrusted. The result must hold only formatting.
* Rendering should be testable headlessly in `valet-core`, like the rest of
  the view.
* Few, well-maintained, permissively licensed dependencies.

## Considered Options

* `pulldown-cmark` in `valet-core`, filtering events before its HTML writer
* `comrak` in `valet-core`
* A Markdown library in the frontend
* Show Markdown as plain text

## Decision Outcome

Chosen option: "`pulldown-cmark` in `valet-core`", because it is a small,
pure-Rust CommonMark parser with an event stream that is easy to filter.
Before HTML is written:

* raw HTML becomes escaped text;
* links keep only their text;
* images keep only their alt text.

The view then carries HTML with formatting elements only. Only the `html`
feature is enabled.

### Consequences

* Good, because the sanitizing rule is a few lines of Rust with unit tests,
  and needs no HTML sanitizer.
* Good, because the frontend stays free of packages.
* Bad, because links in previews cannot be clicked. Actions remain the way
  to open things.
* Neutral, because the launcher's CSP still blocks scripts as a second
  barrier.

### Confirmation

Unit tests in `valet_core::preview` check that raw HTML, links and images
are neutralized. `cargo deny` checks the license.

## Pros and Cons of the Options

### pulldown-cmark in valet-core

* Good, because it is widely used, MIT licensed, and has a pull-parser API
  suited to filtering.
* Good, because it has few dependencies once default features are off.

### comrak in valet-core

* Good, because it is GitHub-flavoured and can render with unsafe HTML
  turned off.
* Bad, because it is a larger dependency tree for the same result.

### A Markdown library in the frontend

* Bad, because it needs a vendored or bundled package (ADR-0011), and an
  HTML sanitizer in JavaScript.

### Show Markdown as plain text

* Good, because it needs no dependency.
* Bad, because a README as raw Markdown is what the design replaces.
