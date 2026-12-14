---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Launcher UI toolkit: Tauri

## Context and Problem Statement

The launcher panel is the part of Valet that feels native or doesn't: it
must appear instantly on a global hotkey, float over full-screen apps and on
all Spaces, take keyboard input without disrupting the previous app, and give
focus back to that app on close (required for paste flows). Which UI approach
should Valet use, given the Rust core ([ADR-0003](0003-rust-with-platform-abstraction.md))
and the goal of a possible Linux port?

The target look is the "Native" direction of the
[Valet launcher design canvas](https://claude.ai/code/artifact/01bae888-e8f8-4652-8a52-c62cb8c0f9d6):
a translucent vibrancy panel, the system font, a selection-highlighted results
list, breadcrumbs for drill-down, a ⌘K actions popover and an error banner, in
dark and light appearances. The design is written in HTML and CSS.

## Decision Drivers

* Matching the design closely, including vibrancy and both appearances
* Correct floating-panel and focus behavior on macOS
* Time to first usable launcher
* Feasibility of a Linux port
* Binary size, startup time and memory use

## Considered Options

* Tauri (web UI)
* A native Rust GUI toolkit (e.g. egui, iced, gpui)
* A thin native shell per platform (AppKit on macOS) over `valet-core`

## Decision Outcome

Chosen option: "Tauri (web UI)", because the design is already HTML and CSS
and ports almost directly, Tauri 2 applies macOS vibrancy materials to
transparent windows, the `tauri-nspanel` plugin provides a floating
non-activating panel, and the same UI runs on Linux.

`valet-app` hosts the Tauri app. The UI talks to `valet-core` through Tauri
commands and events; it holds no business logic (ranking, matching and
navigation state live in `valet-core`, per the design doc's separation of
pipeline definition and launcher state).

The `spike-launcher-window` prototype across three toolkits is no longer
needed; its four checks become acceptance criteria of the `launcher-ui` change.

### Consequences

* Good, because the canvas can be implemented with the same layout, colors and
  states, and visual review compares like with like.
* Good, because one UI codebase serves macOS and Linux.
* Bad, because a webview costs memory and startup time compared with AppKit;
  both are measured in `launcher-ui`.
* Bad, because focus return and synthesized paste still need native code in
  `valet-platform`.
* Bad, because it adds a web frontend toolchain to the repository, which ADR-0007's
  tooling must cover (formatting, linting, pinned versions).

### Confirmation

The `launcher-ui` OpenSpec change is accepted only when:

1. The global hotkey opens the panel over a full-screen app, on the current Space.
2. Typing filters a list of 10,000 items with no visible lag.
3. Esc closes the panel and returns focus to the previous app.
4. Selecting an item and synthesizing `cmd+v` pastes into the previous app.
5. The six screens of the design's Native core flow match the canvas in dark
   and light appearances.

If checks 1, 3 or 4 cannot be met, this ADR is revisited.

## Pros and Cons of the Options

### Tauri

* Good, because the HTML/CSS design ports nearly 1:1.
* Good, because vibrancy and NSPanel behavior are available (window effects,
  `tauri-nspanel`).
* Good, because it is cross-platform.
* Bad, because a webview costs memory.

### Native Rust GUI toolkit

* Good, because it is one Rust codebase across platforms.
* Bad, because vibrancy and panel behavior vary in maturity, and the design
  would be rebuilt by hand.

### Thin native shell per platform

* Good, because it gives the best feel and full access to AppKit behavior.
* Bad, because every view is rebuilt by hand per platform.
