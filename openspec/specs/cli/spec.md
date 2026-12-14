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
