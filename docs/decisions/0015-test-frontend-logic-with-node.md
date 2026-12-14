---
status: accepted
date: 2026-12-14
decision-makers: Valet maintainers
---

# Test the frontend's logic with Node's built-in test runner

## Context and Problem Statement

The launcher frontend is plain JavaScript with no build step
([ADR-0011](0011-launcher-frontend-toolchain.md)). Its view types are JSDoc
copies of Rust types, and it decides which input a key sends, which
characters of a title are bold, and which parts the details pane shows.
None of that was tested: the only check was looking at the browser preview.
A renamed view field or a new preview kind in Rust would show up only as a
wrong render in the app.

How should the frontend be tested without making the checks flaky or adding
a package manager?

## Decision Drivers

* Tests must give the same result on every run, locally and in CI
  ([ADR-0007](0007-deterministic-tooling.md)): no timing, rendering or
  network.
* No `package.json`, lockfile or `node_modules` (ADR-0011).
* Test against what the engine really sends, not hand-written copies.
* Cheap to extend when the view changes.

## Considered Options

* Node's built-in test runner on DOM-free modules, against engine-generated
  view fixtures
* Browser tests with Playwright (DOM assertions or screenshot comparison)
* A DOM emulation in Node (jsdom or happy-dom)

## Decision Outcome

Chosen option: "Node's built-in test runner on DOM-free modules", because it
needs nothing beyond the Node that `mise.toml` already pins for the OpenSpec
CLI, and pure function calls cannot be flaky.

* The frontend's decisions live in `ui/model.js` (and `ui/keys.js`), which
  must not use `document` or `window`. `main.js` only turns their results
  into DOM.
* Tests in `crates/valet-app/test/` read
  `crates/valet-app/fixtures/views.json`, the views a valet-core test
  generates from the engine, and check the frontend against them: the
  `View` fields, the preview kinds, highlight positions, key symbols.
* `just test` names the test file, so a missing file fails instead of
  running zero tests.

### Consequences

* Good, because a change to the Rust view that the frontend does not
  handle fails `just check`.
* Good, because the tests run in milliseconds with no browser.
* Bad, because how things look (CSS, layout) is still checked by eye in
  the browser preview.
* Bad, because logic left in `main.js` is untested; new decisions belong in
  `model.js`.

### Confirmation

* `just test` runs `node --test crates/valet-app/test/ui.test.mjs`.
* `ui/model.js` contains no `document` or `window`.
* The frontend still has no `package.json`.

## Pros and Cons of the Options

### Node's built-in test runner

* Good, because it is already installed and pinned.
* Good, because it needs no dependencies.
* Bad, because it cannot test DOM code.

### Playwright

* Good, because it tests what users see.
* Bad, because it needs npm packages and a downloaded browser.
* Bad, because timing, fonts and rendering make it a source of flaky
  failures, especially screenshot comparison.

### jsdom or happy-dom

* Good, because DOM code could be tested in Node.
* Bad, because it needs npm packages.
* Bad, because an emulated DOM differs from WebKit in the ways that matter
  for layout.
