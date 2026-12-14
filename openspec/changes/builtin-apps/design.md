# Design

## Context

`docs/design.md` §8 suggests a Spotlight query with a folder scan as
fallback, and `NSWorkspace` for opening.

## Goals / Non-Goals

**Goals:** a fast, dependency-free apps source and app actions; defaults so
`[[command]] source = "builtin:apps"` is enough.

**Non-Goals:** apps in root search, running-state indicators, bundle ids,
real app icons in the panel (rows show a generic app icon for `{"app": …}`).

## Decisions

### D1: Folder scan only

Scanning the standard folders takes a few milliseconds and finds what people
launch. Spotlight also finds helper apps inside other bundles, Xcode
simulators and backups, which would need filtering; it can be added later.

### D2: `open` and `osascript` with arguments

`open <path>` launches or activates; `open -R` reveals. Quit runs
`osascript -e 'on run argv' -e 'tell application (item 1 of argv) to quit'
-e 'end run' <path>`, so the path is an argument, never script text.

### D3: Default actions in the built-in catalog

`valet_core::builtins` records each built-in source's default actions; the
config resolver uses them when `actions` is omitted.
