## ADDED Requirements

### Requirement: Launch at login setting

`[settings] launch_at_login` SHALL be a boolean, default `true`, that controls whether the bundled app registers itself as a login item.

#### Scenario: Default

- **WHEN** `valet.toml` has no `launch_at_login`
- **THEN** the loaded settings have `launch_at_login` true
