# launcher-ui Specification

## Purpose

The launcher panel on macOS: how it appears, what it shows, and how keyboard
and mouse input reach the engine.

## Requirements

### Requirement: Panel window

The launcher SHALL be a single borderless, transparent window 720 points wide
with 14-point rounded corners and a native vibrancy background, centered
horizontally in the upper part of the active screen, above other windows,
on all Spaces including over full-screen apps. Valet SHALL NOT show a Dock
icon. The window SHALL start hidden.

#### Scenario: Over a full-screen app

- **WHEN** a full-screen app is in front and the launcher hotkey is pressed
- **THEN** the panel appears over it on the same Space

### Requirement: Hotkeys

The launcher hotkey (`settings.hotkey`, default `alt+space`) SHALL show the
panel in root search, or hide it when it is visible and focused. A command's
`hotkey` SHALL show the panel with that command open.

#### Scenario: Command hotkey

- **WHEN** `cmd+shift+v` is the hotkey of `Clipboard history`
- **THEN** pressing it shows the panel with `Clipboard history` open

### Requirement: Focus

Showing the panel SHALL focus its search field. Hiding it (Escape at the
root, an action that closes, or losing focus) SHALL return focus to the
previously active app and reset the session to root search with an empty
query.

#### Scenario: Escape returns focus

- **WHEN** the panel was opened over a text editor and Escape is pressed at
  root search
- **THEN** the panel hides and the text editor is focused again

### Requirement: Rendering

The panel SHALL render the engine's view: breadcrumbs and the search field,
an activity bar while loading, the error banner, labeled sections of rows with
match highlights, the selected row highlighted, a footer with status parts and
the Enter action, and the action palette.

#### Scenario: Typing highlights

- **WHEN** the query is `cl` in root search
- **THEN** the `Clipboard history` row shows `Cl` in bold and the footer
  shows `⇥ Search in Clipboard history`

#### Scenario: Error over cached results

- **WHEN** a cached source's refresh fails
- **THEN** the banner shows above dimmed `Cached results` and the footer shows
  `37 cached · Refresh failed`

### Requirement: Row and banner details

A row SHALL show its icon, title with matched characters in bold, subtitle,
keyword pill and key caps. The banner SHALL show its title, message, the last
stderr line, Retry (⌘R) and Open log. The search row SHALL end in an `esc` or
`esc back` key cap and the footer in an Actions ⌘K button.

#### Scenario: Command row

- **WHEN** root search shows `Plarea repos` with keyword `gh`
- **THEN** its row shows a `gh` pill

### Requirement: Appearance

The panel SHALL follow the system's light or dark appearance, using the
canvas's colors for each.

#### Scenario: Dark mode

- **WHEN** macOS uses the dark appearance
- **THEN** the panel uses the dark palette

### Requirement: Keyboard

Typing SHALL set the query. ↑ and ↓, and ⌃P and ⌃N, SHALL move the
selection up and down, Enter SHALL run the Enter action, Tab SHALL open the
selected command with the query, Escape SHALL go back as the engine
defines, ⌘K SHALL toggle the palette, ⌘R SHALL retry the source, and any
other chord with ⌘, ⌃ or ⌥ SHALL run the action bound to it. In the
palette, typing SHALL filter actions and Enter SHALL run the selected one.

#### Scenario: Action key chord

- **WHEN** a repository is selected and ⌘C is pressed
- **THEN** the action bound to `cmd+c` runs

#### Scenario: Control-N and Control-P

- **WHEN** the first of three rows is selected and ⌃N is pressed twice, then ⌃P once
- **THEN** the second row is selected

### Requirement: Mouse

Clicking a row SHALL select it; double-clicking SHALL run the Enter action.
Clicking a palette action SHALL run it. The footer's Enter and Actions
buttons SHALL do what their keys do.

#### Scenario: Double-click

- **WHEN** a row is double-clicked
- **THEN** the Enter action runs on that row's item

### Requirement: Live configuration

Valet SHALL load the configuration at startup and reload it within 2 seconds
of a change to `valet.toml` or `commands/*.toml`, re-registering hotkeys. An
invalid configuration SHALL keep the last valid one and show a notice naming
the number of problems and `valet validate`.

#### Scenario: Broken edit

- **WHEN** a saved `valet.toml` has a syntax error
- **THEN** the previous commands stay available and the panel shows a notice
  to run `valet validate`

### Requirement: App icons

A row whose item has an `app` icon (a path or bundle identifier) SHALL show that application's icon as macOS renders it, loaded only for rows that are displayed. When the application cannot be found, the row SHALL show the generic application glyph.

#### Scenario: Root search for an app

- **WHEN** the user types `calc` and Calculator is listed under Applications
- **THEN** its row shows Calculator's icon

#### Scenario: Missing app

- **WHEN** an item's icon is `{ app = "com.example.missing" }`
- **THEN** its row shows the generic application glyph

### Requirement: Symbol and path icons

A row whose icon is a `symbol` naming one of Valet's icons SHALL show that icon. A row whose `symbol` names no Valet icon, or that has no icon, SHALL show its default icon: the built-in's icon for built-in commands, otherwise the command icon. A row with a `path` icon SHALL show the file icon.

#### Scenario: Known symbol

- **WHEN** a command has `icon = { symbol = "repo" }`
- **THEN** its row shows the repo icon

#### Scenario: Unknown symbol from a plugin

- **WHEN** a plugin item has `"icon": {"symbol": "doc.on.clipboard"}`
- **THEN** its row shows the command icon
