# CLI Specification Delta

## ADDED Requirements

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
