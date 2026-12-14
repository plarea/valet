# Development Workflow Specification Delta

## ADDED Requirements

### Requirement: Frontend checks

`just check` SHALL lint and check the formatting of the launcher frontend
with Biome, pinned in `mise.toml`, and `just fmt` SHALL format it. The
frontend SHALL have no package manager manifest.

#### Scenario: Unformatted CSS

- **WHEN** a frontend file is not formatted
- **THEN** `just fmt-check` fails and `just fmt` fixes it
