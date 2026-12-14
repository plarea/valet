# Configuration Specification Delta

## ADDED Requirements

### Requirement: Apps in root setting

`[settings] apps_in_root` SHALL be a boolean, default `true`, that controls
whether installed apps appear in root search.

#### Scenario: Turned off

- **WHEN** `valet.toml` has `[settings] apps_in_root = false`
- **THEN** starting a session does not load `builtin:apps`
