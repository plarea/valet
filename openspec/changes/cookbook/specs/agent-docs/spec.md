# Agent Docs Specification Delta

## ADDED Requirements

### Requirement: Cookbook

`docs/cookbook.md` SHALL hold copyable recipes for the motivating workflows.
Every TOML block in it SHALL load as a configuration without problems, and
every script under `docs/cookbook/bin/` SHALL pass shellcheck and shfmt; both
SHALL be part of `just check`. `valet docs cookbook` SHALL print it.

#### Scenario: A recipe breaks

- **WHEN** a recipe uses a key the configuration no longer accepts
- **THEN** `just check` fails naming the recipe's block
