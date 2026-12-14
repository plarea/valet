# agent-docs Specification

## Purpose

Documentation for people and AI agents configuring Valet: the files `valet
init` writes, `valet docs`, and `llms.txt`.

## Requirements

### Requirement: Init

`valet init` SHALL create the config directory and write `valet.toml` and `bin/browser-tabs` (each only if absent, the latter executable), and `AGENTS.md` and `schema.json` (if absent, or always with `--force`), and SHALL print each file it wrote or kept. The starter `valet.toml` SHALL load without problems.

#### Scenario: Fresh machine

- **WHEN** `valet init` runs and `~/.config/valet` does not exist
- **THEN** it contains `valet.toml`, `AGENTS.md`, `schema.json` and an executable `bin/browser-tabs`, and `valet validate` passes

#### Scenario: Existing config

- **WHEN** `valet init --force` runs where `valet.toml` and an edited `bin/browser-tabs` exist
- **THEN** `valet.toml` and `bin/browser-tabs` are unchanged and `AGENTS.md` and `schema.json` are rewritten

### Requirement: First launch

When the launcher starts and the config directory does not exist, it SHALL
initialise it as `valet init` does.

#### Scenario: First start

- **WHEN** the app starts with no config directory
- **THEN** the directory is created with the starter files and the starter
  commands are listed

### Requirement: Docs command

`valet docs` SHALL list the topics with a one-line description; `valet docs
<topic>` SHALL print the topic; `valet docs all` SHALL print every topic as
one page; an unknown topic SHALL fail and list the topics. The `builtins`
topic SHALL be generated from the built-in catalog, including default
actions.

#### Scenario: Built-ins topic

- **WHEN** the user runs `valet docs builtins`
- **THEN** every built-in source and action is listed with its description,
  and sources show their default actions

### Requirement: llms.txt

`docs/llms.txt` SHALL equal the output of `valet docs all`, checked by a test.

#### Scenario: Reference changed

- **WHEN** a reference page changes and `docs/llms.txt` is not regenerated
- **THEN** `just check` fails

### Requirement: Cookbook

`docs/cookbook.md` SHALL hold copyable recipes for the motivating workflows.
Every TOML block in it SHALL load as a configuration without problems, and
every script under `docs/cookbook/bin/` SHALL pass shellcheck and shfmt; both
SHALL be part of `just check`. `valet docs cookbook` SHALL print it.

#### Scenario: A recipe breaks

- **WHEN** a recipe uses a key the configuration no longer accepts
- **THEN** `just check` fails naming the recipe's block
