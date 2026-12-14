## ADDED Requirements

### Requirement: Escape setting

`[settings] escape` SHALL be `"back"` (default) or `"close"`, selecting what Escape does in the launcher; any other value SHALL be a validation problem.

#### Scenario: Unknown value

- **WHEN** `valet.toml` has `[settings] escape = "exit"`
- **THEN** `valet validate` reports a problem on that line
