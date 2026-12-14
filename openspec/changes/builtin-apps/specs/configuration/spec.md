# Configuration Specification Delta

## ADDED Requirements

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
