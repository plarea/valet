---
status: proposed
date: 2026-12-13
decision-makers: Valet maintainers
---

# Launcher UI toolkit

## Context and Problem Statement

The launcher panel is the part of Valet that feels native or doesn't: it
must appear instantly on a global hotkey, float over full-screen apps and on
all Spaces, take keyboard input without disrupting the previous app, and give
focus back to that app on close (required for paste flows). Which UI approach
should Valet use, given the Rust core ([ADR-0003](0003-rust-with-platform-abstraction.md))
and the goal of a possible Linux port?

## Decision Drivers

* Correct floating-panel and focus behavior on macOS
* Time to first usable launcher
* Feasibility of a Linux port
* Binary size, startup time and memory use

## Considered Options

* Tauri (web UI)
* A native Rust GUI toolkit (e.g. egui, iced, gpui)
* A thin native shell per platform (AppKit on macOS) over `valet-core`

## Decision Outcome

Undecided. The `spike-launcher-window` OpenSpec change will prototype the
following in each option, and this ADR will be updated with the result:

1. Global hotkey opens the panel over a full-screen app, on the current Space.
2. Typing filters a list of 10,000 items with no visible lag.
3. Esc closes the panel and returns focus to the previous app.
4. Selecting an item and synthesizing `cmd+v` pastes into the previous app.

## Pros and Cons of the Options

### Tauri

* Good, because it is cross-platform and fast to build UI with.
* Bad, because panel and focus behavior may need native workarounds.
* Bad, because it uses a webview, which costs memory.

### Native Rust GUI toolkit

* Good, because it is one Rust codebase across platforms.
* Bad, because maturity of window management (panels, Spaces) varies.

### Thin native shell per platform

* Good, because it gives the best feel and full access to AppKit behavior.
* Bad, because each platform needs its own UI code.
