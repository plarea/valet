# CLI Specification Delta

## ADDED Requirements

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
