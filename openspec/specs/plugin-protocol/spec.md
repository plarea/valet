# plugin-protocol Specification

## Purpose

Defines how Valet runs plugin executables (sources and actions) and exchanges
data with them through arguments, environment variables, stdin, stdout,
stderr and the exit status.

## Requirements

### Requirement: Program resolution

A plugin's program SHALL be the first element of its argument array. A program containing `/` SHALL be used as a path, with a leading `~/` expanded to the run's `HOME`. Any other program SHALL be looked up in the `PATH` of the run's environment. Programs SHALL never be run through a shell.

#### Scenario: Found on PATH

- **WHEN** a run has argv `["plarea-repos"]` and `plarea-repos` is an executable file in the second directory of the run's `PATH`
- **THEN** that file is executed with no arguments

#### Scenario: Not found

- **WHEN** a run's program `gh` is not an executable file in any `PATH` directory
- **THEN** the run fails without starting a process, with an error naming `gh` and listing the directories searched

#### Scenario: Arguments are not interpreted

- **WHEN** a run has argv `["echo", "$HOME; rm -rf /"]`
- **THEN** the program receives exactly that string as its single argument

### Requirement: Plugin environment

A plugin SHALL run with the run's environment plus `VALET_PROTOCOL=1`, `VALET_COMMAND` (the command id), `VALET_ARGS` (a JSON object, `{}` when there are none), `VALET_QUERY` (when a query is given) and `VALET_CACHE_DIR` (when given; created if missing).

#### Scenario: Context variables

- **WHEN** a source for command `repos` runs with query `val` and args `{"org": "plarea"}`
- **THEN** the plugin sees `VALET_PROTOCOL=1`, `VALET_COMMAND=repos`, `VALET_QUERY=val` and `VALET_ARGS={"org":"plarea"}`

#### Scenario: No inherited environment

- **WHEN** the Valet process has a variable `FOO` that is not in the run's environment
- **THEN** the plugin does not see `FOO`

### Requirement: Source output streaming

A source's stdout SHALL be parsed with the item-model JSON Lines rules, and each line's outcome SHALL be delivered as soon as the line is complete, while the source is still running.

#### Scenario: First item before exit

- **WHEN** a source prints one item, then sleeps for two seconds, then prints another
- **THEN** the first item is delivered before the source exits

### Requirement: Exit status

A run SHALL succeed when its plugin exits with status 0. Any other exit status, or termination by a signal, SHALL fail the run with the status and the end of stderr. Outcomes already delivered before a failure SHALL remain delivered.

#### Scenario: Non-zero exit

- **WHEN** a source prints one item and then exits with status 1 after writing `gh: not logged in` to stderr
- **THEN** the item is delivered and the run fails with exit status 1 and stderr containing `gh: not logged in`

### Requirement: Stderr capture

Stderr SHALL never be parsed. The last 16 KiB of stderr SHALL be kept for error reports, and a plugin writing more SHALL NOT block or fail because of it.

#### Scenario: Noisy stderr

- **WHEN** a plugin writes 1 MiB to stderr and exits 0
- **THEN** the run succeeds and the kept stderr is the final 16 KiB

### Requirement: Timeouts

Each run SHALL have a timeout, by default 10 seconds for sources and 30 seconds for actions, overridable per run. When it expires, the plugin's process group SHALL be terminated and the run SHALL fail with a timeout error naming the duration.

#### Scenario: Hanging source

- **WHEN** a source with a 1 second timeout sleeps for 60 seconds
- **THEN** the run fails with a timeout error after about 1 second, and the plugin process no longer exists

### Requirement: Cancellation

A run SHALL be cancellable at any time. Cancelling SHALL terminate the plugin's whole process group, including processes it started, and SHALL deliver no further outcomes.

#### Scenario: Query changes while a source runs

- **WHEN** a source starts a child process and its run is cancelled
- **THEN** both the source and its child process are terminated

### Requirement: Action input

An action SHALL receive the selected items, in selection order, as one JSON array on stdin, followed by end of input. An action that exits without reading stdin SHALL NOT fail because of it.

#### Scenario: Two items selected

- **WHEN** an action runs with items `a` and `b` selected
- **THEN** its stdin is a JSON array of the two item objects, `a` first

#### Scenario: Action ignores stdin

- **WHEN** an action runs `true` with a large selection
- **THEN** the run succeeds

### Requirement: Action result

A successful action's stdout SHALL be parsed with the same rules as a source's. If it produced at least one item, the result SHALL be to push those items as a new list. Otherwise, if it produced a `reload` directive, the result SHALL be to reload (see Reload directive). Otherwise, if it produced a `stay` directive, the result SHALL be to stay open. Otherwise the result SHALL be to close the launcher.

#### Scenario: Silent action closes

- **WHEN** an action prints nothing and exits 0
- **THEN** the result is to close

#### Scenario: Action pushes a list

- **WHEN** an action prints two item lines and exits 0
- **THEN** the result is to push a list of those two items

#### Scenario: Action stays open

- **WHEN** an action prints `{"$valet": "stay"}` and exits 0
- **THEN** the result is to stay open

### Requirement: Directives

Protocol version 1 SHALL define four directives: `notify` with a non-empty string `message` (sources and actions), `set-query` with a string `query` (actions only), `stay` (actions only) and `reload` (actions only). A directive with missing or invalid fields SHALL be reported as an error and ignored. An unknown directive, or one not allowed in that kind of run, SHALL be reported as a warning and ignored.

#### Scenario: Notification from an action

- **WHEN** an action prints `{"$valet": "notify", "message": "Copied"}`
- **THEN** the result carries the notification `Copied` and closes

#### Scenario: Unknown directive

- **WHEN** a source prints `{"$valet": "confetti"}`
- **THEN** a warning names the unknown directive `confetti` and the run continues

#### Scenario: Notify without a message

- **WHEN** an action prints `{"$valet": "notify"}`
- **THEN** an error on that line says `message` must be a non-empty string, and no notification is shown

#### Scenario: Reload from a source

- **WHEN** a source prints `{"$valet": "reload"}`
- **THEN** a warning says `reload` is allowed only in actions, and the line is ignored

### Requirement: Reload directive

When an action's result is to reload, the launcher SHALL stay open and re-run the current list's source with the current query, after applying any `set-query`. When the current list has no source, such as items pushed by an action, it SHALL only stay open. When the action also printed items, `reload` SHALL be ignored with a warning.

#### Scenario: Action reloads the list

- **WHEN** the query is `rust` in a list from source `tabs`, and an action prints `{"$valet": "reload"}` and exits 0
- **THEN** the launcher stays open and `tabs` runs again with the query `rust`

#### Scenario: Items win over reload

- **WHEN** an action prints one item line and `{"$valet": "reload"}`
- **THEN** the item is pushed as a new list, and a warning says `reload` was ignored

#### Scenario: Reload on a pushed list

- **WHEN** an action run from a list of pushed items prints `{"$valet": "reload"}`
- **THEN** the launcher stays open showing the same items
