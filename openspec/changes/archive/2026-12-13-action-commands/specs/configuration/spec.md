## ADDED Requirements

### Requirement: Action commands

A `[[command]]` SHALL have exactly one of `source` and `action`. `action` SHALL be one action table (`run` or `exec`, with `with`, `args`, `timeout`, `name`); a command with `action` SHALL NOT have `keyword`, `actions`, or a `push` action.

#### Scenario: Valid action command

- **WHEN** a command has `action = { run = "builtin:clipboard.clear", with = "5m" }` and no `source`
- **THEN** `valet validate` reports no problems and `valet list commands` shows it as `action builtin:clipboard.clear`

#### Scenario: Both source and action

- **WHEN** a command has both `source` and `action`
- **THEN** `valet validate` reports that a command needs exactly one of them
