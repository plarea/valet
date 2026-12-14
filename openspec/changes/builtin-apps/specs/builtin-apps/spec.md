# Built-in Apps Specification

## Purpose

Installed applications as a source, and the actions that open, reveal and
quit them.

## ADDED Requirements

### Requirement: Apps source

`builtin:apps` SHALL list the `.app` bundles in `/Applications`,
`/System/Applications`, their `Utilities` folders, `~/Applications`, and the
folders directly inside `/Applications`, sorted by title. Each item SHALL have
the bundle path as id and `data.path`, the bundle name without `.app` as
title, the containing folder as subtitle, and the app's icon.

#### Scenario: Calculator

- **WHEN** `builtin:apps` runs on a Mac with Calculator installed
- **THEN** an item has title `Calculator`, subtitle `/System/Applications`
  and id `/System/Applications/Calculator.app`

### Requirement: App actions

`builtin:app.open` SHALL open the app at its value (`with`, or the item id),
which brings it forward when it is already running. `builtin:app.reveal`
SHALL show the bundle in Finder. `builtin:app.quit` SHALL ask the app to quit.
Each SHALL close the launcher.

#### Scenario: Quit

- **WHEN** `builtin:app.quit` runs on `/Applications/Notes.app`
- **THEN** Notes is asked to quit, without the path being interpreted as
  script code

### Requirement: Default app actions

The default actions of `builtin:apps` SHALL be Open (`enter`,
`builtin:app.open`), Reveal in Finder (`cmd+shift+f`, `builtin:app.reveal`)
and Quit (no key, `builtin:app.quit`).

#### Scenario: Apps command without actions

- **WHEN** a command has `source = "builtin:apps"` and no actions
- **THEN** it has Open on Enter, Reveal in Finder on ⌘⇧F and Quit in the palette
