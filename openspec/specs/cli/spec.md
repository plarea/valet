# cli Specification

## Purpose

Defines the `valet` command-line interface, which lets people, scripts and
agents validate, inspect and run Valet configuration without the launcher.

## Requirements

### Requirement: Validate command

`valet validate` SHALL load the configuration, print every problem as `<file>:<line>:<column>: error: <message>` followed by an indented hint when there is one, and exit with status 1 if there are problems and 0 otherwise. `--config <dir>` SHALL select another config directory.

#### Scenario: Valid config

- **WHEN** `valet validate` runs against a valid config with two commands
- **THEN** it prints a one-line summary naming the config file and two commands, and exits 0

#### Scenario: Invalid config

- **WHEN** `valet validate` runs against a config with an unknown built-in on line 7
- **THEN** it prints an error line starting with the file path and `:7:`, and exits 1

### Requirement: Machine-readable validation

`valet validate --json` SHALL print one JSON object with `ok` (boolean), `config_dir` and `problems` (an array of objects with `file`, `line`, `column`, `message` and `hint`, absent values as `null`), and use the same exit status as without `--json`.

#### Scenario: JSON output for an agent

- **WHEN** `valet validate --json` finds one problem
- **THEN** stdout is a single JSON object with `"ok": false` and one entry in `problems`

### Requirement: Schema command

`valet schema` SHALL print the configuration JSON Schema to stdout.

#### Scenario: Print schema

- **WHEN** `valet schema` runs
- **THEN** stdout is a JSON Schema document whose top level describes `settings`, `env`, `command` and `source`

### Requirement: Doctor command

`valet doctor` SHALL resolve the environment as the launcher does and print:
whether the login shell capture succeeded (and why not), each `PATH` entry
with its origin, configuration problems, and every literal program in the
configuration's `exec` arrays that cannot be resolved, with the command or
source that uses it. It SHALL exit 1 when there are configuration problems
or missing programs, and 0 otherwise. `--config <dir>` selects the config
directory.

#### Scenario: Missing executable

- **WHEN** a source runs `["plarea-repos"]` and no `PATH` entry contains it
- **THEN** doctor reports `plarea-repos` as not found for that command and
  exits 1

#### Scenario: Programs with placeholders

- **WHEN** an `exec` program is a template such as `{{data.tool}}`
- **THEN** it is not checked

### Requirement: Machine-readable doctor

`valet doctor --json` SHALL print one JSON object with `ok`, `config_dir`,
`shell` (`ok`, `program`, `error`), `path` (entries with `dir` and `origin`),
`problems` (as in `valet validate --json`) and `missing` (entries with
`program` and `used_by`).

#### Scenario: Agent checks the setup

- **WHEN** an agent runs `valet doctor --json`
- **THEN** it can tell which `PATH` entries came from the config and which
  programs are missing without parsing text

### Requirement: Run command

`valet run <command> [--query <text>] [--json]` SHALL run the command's source
as the launcher would (environment, cache, mapping, ranking) and print the
ranked items: one `title — subtitle` line per item, or with `--json` the
engine's view. It SHALL exit 1 when the source fails. With `--select <id>`
and `--action <key or name>` it SHALL run that action on that item; with
`--dry-run` it SHALL print what would run instead.

#### Scenario: Headless results

- **WHEN** an agent runs `valet run repos --query val --json`
- **THEN** it gets the same rows, order and highlights the launcher shows

#### Scenario: Dry run of an action

- **WHEN** `valet run repos --select <id> --action cmd+c --dry-run` runs
- **THEN** it prints the built-in or argv and the rendered values, and runs
  nothing

### Requirement: List command

`valet list commands|sources|actions [--json]` SHALL list configured commands
(id, name, keyword, hotkey, source), sources (built-in and configured) and
actions (built-in, and each command's actions with their keys).

#### Scenario: Built-ins are listed

- **WHEN** `valet list sources` runs with an empty config
- **THEN** every built-in source is listed with its description

### Requirement: Setup command

`valet setup` SHALL check, in order, that Valet.app is installed, the app is running, the config exists, Accessibility is granted, and launch at login is on, and explain Automation permission and the launcher hotkey. Each step SHALL print `✓` or `✗` with what to do. It SHALL exit 0 when every checked step passes and 1 otherwise.

#### Scenario: Not running, non-interactive

- **WHEN** `valet setup` runs without a terminal and there is no fresh status file
- **THEN** it prints `✗` for the running step with how to start Valet, and exits 1

#### Scenario: All good

- **WHEN** a fresh status reports Accessibility and launch at login on, and the config exists
- **THEN** every step prints `✓` and it exits 0

### Requirement: Setup fixes

On a terminal, `valet setup` SHALL offer to fix a failing step (start the app, create the config, open the System Settings pane) and re-check after the user presses Enter. `--yes` SHALL accept every offer; without a terminal it SHALL only report.

#### Scenario: Opening Accessibility settings

- **WHEN** Accessibility is not granted and the user accepts the offer
- **THEN** System Settings opens at Privacy & Security › Accessibility and the step is checked again after Enter

### Requirement: App status in doctor

`valet doctor` SHALL report whether the app is running, its version, Accessibility and launch at login from the status file, in text and under `app` in `--json`. The app's state SHALL not change doctor's exit status.

#### Scenario: App not running

- **WHEN** `valet doctor --json` runs with no status file
- **THEN** its output has `app.running` false and the exit status depends only on the config and environment

### Requirement: Source command

`valet source <builtin> [--query <text>] [--args <json>]` SHALL print the built-in source's items as plugin-protocol JSON Lines, one item per line, unranked, exactly as the built-in gives them to the engine, and exit 0. The `builtin:` prefix SHALL be optional. An unknown built-in SHALL exit 2 with the closest known name; a failing source SHALL exit 1 with its error on stderr.

#### Scenario: Clipboard history as data

- **WHEN** `valet source builtin:clipboard` runs with two entries in history
- **THEN** it prints two lines, each a valid item whose `data` holds `text` and `pinned`

#### Scenario: Output works as an exec source

- **WHEN** a command has `source = { exec = ["valet", "source", "builtin:apps"] }`
- **THEN** it lists the same apps as `builtin:apps`, with app icons

#### Scenario: Unknown built-in

- **WHEN** `valet source builtin:clipbaord` runs
- **THEN** it exits 2 and suggests `builtin:clipboard`
