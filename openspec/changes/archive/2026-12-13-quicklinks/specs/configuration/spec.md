# Configuration Specification Delta

## ADDED Requirements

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
