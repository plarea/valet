# Delta

## ADDED Requirements

### Requirement: Icon names in configuration

The `symbol` of a command's or quicklink's `icon` SHALL name one of Valet's icons. Any other name SHALL be a validation problem with the file and line, suggesting the closest icon name when there is one.

#### Scenario: Misspelled icon

- **WHEN** a command has `icon = { symbol = "folders" }`
- **THEN** validation reports an unknown icon `folders` and suggests `folder`

#### Scenario: System symbol name

- **WHEN** a quicklink has `icon = { symbol = "doc.on.clipboard" }`
- **THEN** validation reports an unknown icon `doc.on.clipboard`
