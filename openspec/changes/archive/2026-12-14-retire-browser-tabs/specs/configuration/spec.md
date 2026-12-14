# Delta

## ADDED Requirements

### Requirement: Retired built-ins

Validation SHALL report a retired built-in as an error that names what replaced it, instead of as an unknown built-in. The source `builtin:browser-tabs` and the actions `builtin:tab.focus` and `builtin:tab.close` SHALL be reported as replaced by the `browser-tabs` plugin, pointing to its cookbook recipe.

#### Scenario: Old tabs command

- **WHEN** a command has `source = "builtin:browser-tabs"`
- **THEN** validation fails saying `builtin:browser-tabs` was replaced by the `browser-tabs` plugin, and points to the cookbook recipe
