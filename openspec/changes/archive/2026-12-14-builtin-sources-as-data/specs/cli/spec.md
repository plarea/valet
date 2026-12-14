# Delta

## ADDED Requirements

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
