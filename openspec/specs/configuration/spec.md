# configuration Specification

## Purpose

Defines where Valet's configuration lives, its TOML format (settings,
environment, commands, sources, actions, templates) and how it is validated.

## Requirements

### Requirement: Config location

The config directory SHALL be `$XDG_CONFIG_HOME/valet` when `XDG_CONFIG_HOME` is set to an absolute path, and `~/.config/valet` otherwise, on every platform. The main file SHALL be `valet.toml` in that directory.

#### Scenario: Default location on macOS

- **WHEN** `XDG_CONFIG_HOME` is not set and `HOME` is `/Users/ada`
- **THEN** the config file is `/Users/ada/.config/valet/valet.toml`

#### Scenario: XDG override

- **WHEN** `XDG_CONFIG_HOME` is `/tmp/cfg`
- **THEN** the config file is `/tmp/cfg/valet/valet.toml`

### Requirement: Command files

Every `*.toml` file in the `commands/` subdirectory SHALL be loaded in file-name order and its `[[command]]` and `[[source]]` entries merged with those of `valet.toml`. Command files SHALL NOT contain `[settings]` or `[env]`.

#### Scenario: Merged command

- **WHEN** `valet.toml` defines command `clipboard` and `commands/repos.toml` defines command `repos`
- **THEN** the loaded config has both commands, `clipboard` first

#### Scenario: Settings in a command file

- **WHEN** `commands/repos.toml` contains a `[settings]` table
- **THEN** validation reports an error at that file and line

### Requirement: Missing config

A missing config directory or `valet.toml` SHALL load as an empty configuration with default settings. A `commands/` directory without `valet.toml` SHALL still be loaded.

#### Scenario: First run

- **WHEN** the config directory does not exist
- **THEN** loading succeeds with no commands and the default hotkey `alt+space`

### Requirement: Settings

`[settings]` SHALL accept `hotkey`, the key chord that opens the launcher, defaulting to `alt+space`. Unknown keys SHALL be errors.

#### Scenario: Custom hotkey

- **WHEN** `[settings]` has `hotkey = "cmd+shift+space"`
- **THEN** the launcher hotkey is command, shift and space

### Requirement: Environment table

`[env]` SHALL map variable names to a string or an array of strings. An array SHALL be joined with `:`. Values are kept unexpanded; expansion happens when the environment is resolved.

#### Scenario: PATH as an array

- **WHEN** `[env]` has `PATH = ["~/.local/bin", "$PATH"]`
- **THEN** the configured value of `PATH` is `~/.local/bin:$PATH`

### Requirement: Commands

A `[[command]]` SHALL have a unique `id` (lowercase letters, digits, `-`, `_` and `.`, starting with a letter or digit), a `name`, a `source` and at least one action, and MAY have a `keyword`, a `hotkey`, an `icon` (same forms as an item icon) and `args` (a table passed to plugins as `VALET_ARGS`).

#### Scenario: Duplicate command id

- **WHEN** two commands, in `valet.toml` line 3 and `commands/a.toml` line 1, both have id `repos`
- **THEN** validation reports the second as a duplicate and names the first location

#### Scenario: Invalid id

- **WHEN** a command has `id = "My Repos"`
- **THEN** validation reports that the id may contain only lowercase letters, digits, `-`, `_` and `.`

### Requirement: Sources

A command's `source` SHALL be one of: a built-in name (`builtin:<name>`), the id of a `[[source]]`, or an inline table. An exec source (inline or `[[source]]`) SHALL have an `exec` argument array and MAY have `item` (a mapping from raw JSON objects to items), `cache` (a duration), `timeout` (a duration) and `query` (boolean; the source is rerun with each query).

#### Scenario: Unknown built-in

- **WHEN** a command has `source = "builtin:clipbaord"`
- **THEN** validation reports an unknown built-in source and suggests `builtin:clipboard`

#### Scenario: Reference to a reusable source

- **WHEN** a command has `source = "repo-prs"` and a `[[source]]` with id `repo-prs` exists
- **THEN** the command uses that source

#### Scenario: Unknown source id

- **WHEN** a command has `source = "repo-pr"` and only `repo-prs` exists
- **THEN** validation reports an unknown source and suggests `repo-prs`

### Requirement: Actions

Each action SHALL have exactly one of `run` (a built-in action name), `exec` (an argument array; the selected items go to stdin) or `push` (a source id or built-in source whose items are pushed as a new list), and MAY have `key`, `name`, `with` (only with `run`), `args` (only with `exec` or `push`) and `timeout`. Keys SHALL be unique within a command. If no action has the key `enter`, the first action SHALL be bound to `enter`.

#### Scenario: Two kinds in one action

- **WHEN** an action has both `run` and `exec`
- **THEN** validation reports that an action must have exactly one of `run`, `exec` or `push`

#### Scenario: Misspelled built-in action

- **WHEN** an action has `run = "builtin:brower.open"`
- **THEN** validation reports an unknown built-in action, and suggests the closest known name when one is within two edits

#### Scenario: Default enter key

- **WHEN** a command has two actions, the first with `key = "cmd+c"` and the second with no key, and no action has `enter`
- **THEN** the first action is triggered by both `cmd+c` and `enter`, and the second only from the action palette

#### Scenario: Duplicate key

- **WHEN** two actions of one command both have `key = "cmd+c"`
- **THEN** validation reports the duplicate key

### Requirement: Templates

Strings in `exec`, `with`, `args` and `item` SHALL be templates: text with `{{path}}` placeholders, where a path is a field name followed by `.field` or `[index]` parts. A template SHALL be rendered against a JSON value; strings are inserted as they are, numbers and booleans as JSON text, and arrays and objects as compact JSON. A placeholder whose path is missing or `null` SHALL make rendering fail with an error naming the path. Each `exec` element SHALL render to exactly one argument.

#### Scenario: Item field in an argument

- **WHEN** `exec = ["open", "{{data.url}}"]` is rendered for an item whose `data.url` is `https://a b`
- **THEN** the arguments are `open` and `https://a b`

#### Scenario: Missing field

- **WHEN** `with = "{{data.sshUrl}}"` is rendered for an item without `data.sshUrl`
- **THEN** rendering fails with an error naming `data.sshUrl`

#### Scenario: Malformed template

- **WHEN** an `exec` element is `"{{data.url"`
- **THEN** validation reports an unclosed placeholder at that line

### Requirement: Durations and key chords

A duration SHALL be one or more `<number><unit>` parts with units `ms`, `s`, `m`, `h` or `d`, e.g. `1h30m`. A key chord SHALL be zero or more of the modifiers `cmd`, `ctrl`, `alt` (or `opt`), `shift`, followed by one key, joined with `+`, case-insensitive.

#### Scenario: Valid values

- **WHEN** a source has `cache = "1h30m"` and an action has `key = "Cmd+Shift+C"`
- **THEN** the cache lasts 90 minutes and the key is command, shift and `c`

#### Scenario: Invalid key chord

- **WHEN** an action has `key = "cmd+shift"`
- **THEN** validation reports that the key chord has no key

### Requirement: Validation reports

Validation SHALL report every problem it can find, not only the first. Each problem SHALL name the file, the line and column when known, what is wrong, and a hint when there is a likely fix. Unknown fields SHALL be errors.

#### Scenario: Several problems

- **WHEN** `valet.toml` has an unknown source in one command and a duplicate key in another
- **THEN** both problems are reported, each with its line

#### Scenario: Unknown field

- **WHEN** a command has a field `hotky`
- **THEN** validation reports an unknown field `hotky` at its line

### Requirement: JSON Schema

Valet SHALL provide a JSON Schema describing the config file format, with a description on every field, generated from the same definitions the loader uses.

#### Scenario: Schema covers commands

- **WHEN** the schema is generated
- **THEN** it describes the `command` array with its `id`, `name`, `source` and `actions` fields

### Requirement: Default actions of built-in sources

A command whose source is a built-in with default actions MAY omit `actions`
and SHALL then get those defaults. Any other command without actions SHALL be
reported.

#### Scenario: Built-in source defaults

- **WHEN** a command has `source = "builtin:apps"` and no `actions`
- **THEN** it gets the default actions of `builtin:apps`

#### Scenario: Exec source without actions

- **WHEN** a command has an exec source and no `actions`
- **THEN** validation reports that the command has no actions

### Requirement: Apps in root setting

`[settings] apps_in_root` SHALL be a boolean, default `true`, that controls
whether installed apps appear in root search.

#### Scenario: Turned off

- **WHEN** `valet.toml` has `[settings] apps_in_root = false`
- **THEN** starting a session does not load `builtin:apps`

### Requirement: Clipboard history setting

`[settings] clipboard_history` SHALL be a non-negative integer, default 500:
the most unpinned clipboard entries kept. `0` SHALL turn recording off.

#### Scenario: Off

- **WHEN** `valet.toml` has `[settings] clipboard_history = 0`
- **THEN** the launcher records no clipboard changes

### Requirement: Quicklink tables

`[[quicklink]]` tables, allowed in `valet.toml` and `commands/*.toml`, SHALL
have `keyword` (no whitespace), `name` and `url`, and MAY have `icon` and
`hotkey`. `url` placeholders SHALL be limited to `{{query}}`. A keyword SHALL
be unique across commands and quicklinks, and a hotkey unique across the
launcher, commands and quicklinks; violations SHALL be reported with file and
line.

#### Scenario: Keyword clash

- **WHEN** a command and a quicklink both use keyword `gh`
- **THEN** `valet validate` reports the second use and where the first is

### Requirement: Launch at login setting

`[settings] launch_at_login` SHALL be a boolean, default `true`, that controls whether the bundled app registers itself as a login item.

#### Scenario: Default

- **WHEN** `valet.toml` has no `launch_at_login`
- **THEN** the loaded settings have `launch_at_login` true

### Requirement: Escape setting

`[settings] escape` SHALL be `"back"` (default) or `"close"`, selecting what Escape does in the launcher; any other value SHALL be a validation problem.

#### Scenario: Unknown value

- **WHEN** `valet.toml` has `[settings] escape = "exit"`
- **THEN** `valet validate` reports a problem on that line

### Requirement: Action commands

A `[[command]]` SHALL have exactly one of `source` and `action`. `action` SHALL be one action table (`run` or `exec`, with `with`, `args`, `timeout`, `name`); a command with `action` SHALL NOT have `keyword`, `actions`, or a `push` action.

#### Scenario: Valid action command

- **WHEN** a command has `action = { run = "builtin:clipboard.clear", with = "5m" }` and no `source`
- **THEN** `valet validate` reports no problems and `valet list commands` shows it as `action builtin:clipboard.clear`

#### Scenario: Both source and action

- **WHEN** a command has both `source` and `action`
- **THEN** `valet validate` reports that a command needs exactly one of them

### Requirement: Retired built-ins

Validation SHALL report a retired built-in as an error that names what replaced it, instead of as an unknown built-in. The source `builtin:browser-tabs` and the actions `builtin:tab.focus` and `builtin:tab.close` SHALL be reported as replaced by the `browser-tabs` plugin, pointing to its cookbook recipe.

#### Scenario: Old tabs command

- **WHEN** a command has `source = "builtin:browser-tabs"`
- **THEN** validation fails saying `builtin:browser-tabs` was replaced by the `browser-tabs` plugin, and points to the cookbook recipe

### Requirement: Root order setting

`[settings] root_order` SHALL be `"use"` (default) or `"kind"`. `"use"` ranks root search as one list by use, with a frequently used section for an empty query. `"kind"` keeps per-kind sections and shows only commands for an empty query. Any other value SHALL be a validation problem.

#### Scenario: Invalid value

- **WHEN** `valet.toml` has `[settings] root_order = "alpha"`
- **THEN** validation reports that `root_order` must be `"use"` or `"kind"`

### Requirement: Icon names in configuration

The `symbol` of a command's or quicklink's `icon` SHALL name one of Valet's icons. Any other name SHALL be a validation problem with the file and line, suggesting the closest icon name when there is one.

#### Scenario: Misspelled icon

- **WHEN** a command has `icon = { symbol = "folders" }`
- **THEN** validation reports an unknown icon `folders` and suggests `folder`

#### Scenario: System symbol name

- **WHEN** a quicklink has `icon = { symbol = "doc.on.clipboard" }`
- **THEN** validation reports an unknown icon `doc.on.clipboard`
