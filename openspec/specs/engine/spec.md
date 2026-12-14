# engine Specification

## Purpose

The headless launcher: what a session shows, how it navigates, and how it
runs sources and actions. The UI and `valet run` are views of it.

## Requirements

### Requirement: Root search

A new session SHALL show the configured commands as rows (name, a source
label, keyword and hotkey) in a section named `Commands`. Enter SHALL open the
selected command. Typing a command's keyword followed by a space SHALL open
that command with an empty query. Tab SHALL open the selected command and
carry the current query into it.

#### Scenario: Keyword shortcut

- **WHEN** the root query becomes `gh` and a command has keyword `gh`
- **THEN** that command is opened with an empty query

#### Scenario: Tab carries the query

- **WHEN** the root query is `val`, the selected command is `Plarea repos`
  and Tab is pressed
- **THEN** `Plarea repos` is opened with query `val`

### Requirement: Frames and navigation

Opening a command or running a push action SHALL push a frame with its own
query, selection and source state. With `[settings] escape = "back"`,
Escape SHALL clear a non-empty query, else pop the top frame, else close the
launcher; with `"close"`, Escape SHALL close the launcher. An open action
palette SHALL close first in both modes. Breadcrumbs SHALL list the command
name, then for each push the selected item's title and the pushed source's
name.

#### Scenario: Drill down and back

- **WHEN** in `Plarea repos` the item `valet` is selected and the `Pull
  requests` push action runs
- **THEN** the breadcrumbs are `Plarea repos`, `valet`, `Pull requests`
- **AND** Escape with an empty query returns to `Plarea repos` with its
  query and selection unchanged

#### Scenario: Escape closes

- **WHEN** `escape = "close"` and a command is open with a query typed
- **THEN** Escape closes the launcher

### Requirement: Selection

The selection SHALL be an index into the ranked results, clamped to them, and
SHALL reset to the first row when the query changes. Moving past either end
SHALL stop at the end.

#### Scenario: Query change resets selection

- **WHEN** the third row is selected and the query changes
- **THEN** the first row is selected

### Requirement: Actions

Enter SHALL run the action bound to `enter`. A key chord SHALL run the action
bound to it. The palette SHALL list every action of the frame's command with
its keys and whether it pushes. Actions SHALL receive the selected item. An
`exec` action's arguments and a push action's `args` SHALL be rendered from the
selected item as JSON; a missing placeholder SHALL fail the action with the
template's message. Choosing an item through an action SHALL record a use for
frecency.

#### Scenario: Exec action result

- **WHEN** an exec action prints items
- **THEN** they are pushed as a new frame named after the action
- **WHEN** it prints nothing and exits 0
- **THEN** the launcher closes

#### Scenario: Missing placeholder

- **WHEN** an action has `with = "{{data.url}}"` and the item has no
  `data.url`
- **THEN** the action fails with an error naming `data.url` and the launcher
  stays open

### Requirement: Source states

A frame's source SHALL be in one of these states: `loading` (no items yet),
`streaming` (items arriving), `ready`, `refreshing` (showing cached items while
a run is in progress) or `failed` (with the program, exit status, last
non-empty stderr line and, if any, the age of the cached items shown). Items
SHALL appear as soon as they are read. A source run SHALL be cancelled when its
frame is popped or replaced.

#### Scenario: Refresh failure over cache

- **WHEN** a cached source's refresh exits with status 1 and stderr
  `To get started with GitHub CLI, please run:  gh auth login`
- **THEN** the state is `failed` with exit status 1, that stderr line and the
  cache age, and the cached items stay visible but dimmed

### Requirement: Stale-while-revalidate cache

A source with `cache` SHALL store its items with the time they were fetched,
keyed by command, rendered argv and arguments. Opening it SHALL show cached
items immediately; if they are older than `cache`, it SHALL also run the
source and replace them on success.

#### Scenario: Fresh cache

- **WHEN** the cache is younger than `cache`
- **THEN** the source is not run and the state is `ready`

#### Scenario: Stale cache

- **WHEN** the cache is older than `cache`
- **THEN** cached items show with state `refreshing` until the run finishes

### Requirement: Query sources

A source with `query = true` SHALL be run with the current query (as
`VALET_QUERY` and `{{query}}`) 150 ms after the last query change, cancelling
the previous run, and its results SHALL NOT be filtered again by the engine.

#### Scenario: Typing fast

- **WHEN** the query changes three times within 150 ms
- **THEN** the source runs once, with the last query

### Requirement: Item mappings

A source with an `item` mapping SHALL read all of its stdout (up to 16 MiB) as
JSON values (one value, or several separated by whitespace); arrays SHALL be
flattened; each object SHALL become an item by rendering the mapping, with the
object as the item's `data`. Objects whose mapping fails SHALL be skipped and
counted.

#### Scenario: Pretty-printed array

- **WHEN** `gh pr list --json number,title,url` prints a multi-line JSON array
- **THEN** each element becomes an item with title `#<number> <title>`

### Requirement: Built-ins

Built-in sources and actions SHALL be run through a provider interface. When
no provider implements a built-in, running it SHALL fail with
`builtin:<name> is not available yet`.

#### Scenario: Missing provider

- **WHEN** `valet run clipboard` runs and no clipboard provider exists
- **THEN** the source fails with `builtin:clipboard is not available yet`

### Requirement: View

The engine SHALL produce a serializable view of the top frame with
breadcrumbs, query, placeholder, escape hint (`esc` or `esc back`), sections of
rows (id, title, subtitle, highlight positions, keyword, hotkey, icon), the
selected index, matched and total counts, source state, the Enter action's
name and the palette actions. It SHALL include at most 100 rows, or more to
reach the selection.

#### Scenario: Counts

- **WHEN** 37 items are loaded and 4 match the query
- **THEN** the view reports matched 4 and total 37 with 4 rows

### Requirement: Apps in root search

When `apps_in_root` is on, starting a session SHALL load `builtin:apps` into root search, and a failure SHALL be ignored (no banner in root search). With a non-empty root query, matching apps SHALL be ranked with matching commands and quicklinks in one list named `Results`, or with `root_order = "kind"` follow them in a section named `Applications`. A selected app SHALL have the default actions of `builtin:apps`.

#### Scenario: Typing shows apps

- **WHEN** the root query is `cl`, a command `Clipboard history` exists and the app `Clock` is installed
- **THEN** the `Results` section lists both `Clipboard history` and `Clock`

#### Scenario: Enter opens an app

- **WHEN** the app `Clock` is selected in root search and Enter is pressed
- **THEN** `builtin:app.open` runs on `Clock`

#### Scenario: Empty query

- **WHEN** the root query is empty
- **THEN** no app is listed except in `Frequently used`, and with `root_order = "kind"` only the `Commands` section is shown

#### Scenario: Sections by kind

- **WHEN** `root_order = "kind"` and the root query is `cl`
- **THEN** the view shows section `Commands` with `Clipboard history` and section `Applications` with `Clock`

### Requirement: Reloading after an action

When a built-in action's outcome asks for a reload and its frame is on top,
the session SHALL rerun that frame's source without the cache, keep the
launcher open and keep the selected row index, clamped to the new list.

#### Scenario: Delete keeps position

- **WHEN** the third of five entries is deleted
- **THEN** the list reloads with four entries and the third row is selected

### Requirement: Paste after closing

When an action's outcome asks to paste, the session SHALL emit `Close` and
then `Paste`, so the launcher hides before the keystroke is sent.

#### Scenario: Order of effects

- **WHEN** a built-in paste action finishes
- **THEN** the effects are `Close` followed by `Paste`

### Requirement: Running action commands

Enter (or Tab) on an action command in root search, or its hotkey, SHALL run its action with no selected item and an empty template context, record the command's frecency, and stay in root search showing the action's notifications unless the action closes the launcher.

#### Scenario: Clear from root search

- **WHEN** the user types `clear 5` and presses Enter on "Clear clipboard: last 5 minutes"
- **THEN** `builtin:clipboard.clear` runs with `with = "5m"` and no items, and the launcher shows its notice

### Requirement: Frequently used in root search

With `root_order = "use"` and an empty root query, the view SHALL show a section `Frequently used` listing up to 8 commands, quicklinks and apps with root frecency above 0.1, highest first, followed by a section `Commands` with the other commands in config order. Without such entries only `Commands` SHALL be shown.

#### Scenario: A daily app comes first

- **WHEN** the app Safari was opened from root search five times today and the root query is empty
- **THEN** the first section is `Frequently used`, starting with Safari, followed by `Commands`

#### Scenario: Fresh install

- **WHEN** nothing has been used and the root query is empty
- **THEN** only the `Commands` section is shown
