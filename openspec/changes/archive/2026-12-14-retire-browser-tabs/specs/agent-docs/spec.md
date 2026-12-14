# Delta

## MODIFIED Requirements

### Requirement: Init

`valet init` SHALL create the config directory and write `valet.toml` and `bin/browser-tabs` (each only if absent, the latter executable), and `AGENTS.md` and `schema.json` (if absent, or always with `--force`), and SHALL print each file it wrote or kept. The starter `valet.toml` SHALL load without problems.

#### Scenario: Fresh machine

- **WHEN** `valet init` runs and `~/.config/valet` does not exist
- **THEN** it contains `valet.toml`, `AGENTS.md`, `schema.json` and an executable `bin/browser-tabs`, and `valet validate` passes

#### Scenario: Existing config

- **WHEN** `valet init --force` runs where `valet.toml` and an edited `bin/browser-tabs` exist
- **THEN** `valet.toml` and `bin/browser-tabs` are unchanged and `AGENTS.md` and `schema.json` are rewritten
