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
