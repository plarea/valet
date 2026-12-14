# development-workflow Specification

## Purpose

Defines how contributors, agents and CI set up, format and verify the Valet
repository, so that "is this change done?" has one deterministic answer
everywhere.

## Requirements

### Requirement: One-command setup

The repository SHALL provide a single setup command that installs every
pinned development tool and the git hooks, given only the toolchain managers
documented in `AGENTS.md`.

#### Scenario: Fresh clone

- **GIVEN** a fresh clone on a machine with the documented toolchain managers installed
- **WHEN** the contributor runs the setup command
- **THEN** every tool used by the quality gate is installed at its pinned version
- **AND** the git hooks are installed

### Requirement: Pinned tool versions

Every tool used by the quality gate, including the Rust toolchain, SHALL be
pinned to an exact version in a file committed to the repository, and the
dependency lockfile SHALL be committed.

#### Scenario: Same versions on every machine

- **WHEN** two machines run the setup command at the same commit
- **THEN** both use identical versions of every tool and every Rust dependency

### Requirement: Single quality gate

The repository SHALL provide one check command that runs every automated
check and exits non-zero if any check fails.

#### Scenario: All checks pass

- **GIVEN** a working tree with no violations
- **WHEN** the contributor runs the check command
- **THEN** it exits with status 0

#### Scenario: Any check fails

- **GIVEN** a working tree with a violation of any one check
- **WHEN** the contributor runs the check command
- **THEN** it exits non-zero and the output names the failing check

### Requirement: Checks covered by the quality gate

The quality gate SHALL verify formatting and lints for Rust, TOML, Markdown and
shell scripts; spelling; dependency licenses, advisories and sources; unused
dependencies; internal links in documentation; CI workflow files;
`.editorconfig` conformance; tests; and OpenSpec validity.

#### Scenario: Unformatted Rust code

- **GIVEN** a Rust file that does not match the configured formatting
- **WHEN** the check command runs
- **THEN** it fails and reports the file

#### Scenario: Broken documentation link

- **GIVEN** a Markdown file in `docs/` linking to a file that does not exist
- **WHEN** the check command runs
- **THEN** it fails and reports the broken link

#### Scenario: Invalid OpenSpec change

- **GIVEN** an OpenSpec change whose spec delta fails validation
- **WHEN** the check command runs
- **THEN** it fails and reports the invalid change

### Requirement: Deterministic, offline checks

The check command SHALL NOT require network access once setup has completed,
and SHALL give the same result for the same commit on any supported machine.

#### Scenario: No network

- **GIVEN** setup has completed and the machine is offline
- **WHEN** the contributor runs the check command
- **THEN** it completes without network errors

### Requirement: Auto-formatting command

The repository SHALL provide a format command that rewrites files to satisfy
every formatting check in the quality gate.

#### Scenario: Formatting fixes formatting failures

- **GIVEN** the check command fails only because of formatting
- **WHEN** the contributor runs the format command and then the check command
- **THEN** the check command passes

### Requirement: Platform-independent core

The `valet-core` crate SHALL NOT depend, directly or transitively, on any
workspace platform crate or OS-specific binding crate, and the quality gate
SHALL enforce this.

#### Scenario: Platform dependency added to core

- **GIVEN** `valet-core` declares a dependency on `valet-platform`
- **WHEN** the check command runs
- **THEN** it fails and names the forbidden dependency

### Requirement: Conventional Commits

Commit messages SHALL follow the Conventional Commits format, enforced when
committing locally and in CI.

#### Scenario: Non-conforming commit message

- **WHEN** a contributor commits with the message "fixed stuff"
- **THEN** the commit is rejected with a message explaining the expected format

### Requirement: Git hooks

The installed git hooks SHALL run fast checks before each commit and the full
quality gate before each push.

#### Scenario: Push with a failing check

- **GIVEN** a commit that fails the quality gate
- **WHEN** the contributor pushes
- **THEN** the push is blocked and the failing check is reported

### Requirement: Continuous integration parity

CI SHALL run the same quality gate as local development, on macOS, and SHALL
build and test the platform-independent crates on Linux.

#### Scenario: CI runs the same gate

- **WHEN** a pull request is opened
- **THEN** CI runs the check command on macOS with the lockfile enforced
- **AND** CI builds and tests the platform-independent crates on Linux

### Requirement: Frontend checks

`just check` SHALL lint and check the formatting of the launcher frontend
with Biome, pinned in `mise.toml`, and `just fmt` SHALL format it. The
frontend SHALL have no package manager manifest. `just test` SHALL run the
frontend tests with Node's built-in test runner against the engine view
fixtures. The frontend's decisions SHALL live in modules that do not use the
DOM, so these tests need no browser.

#### Scenario: Unformatted CSS

- **WHEN** a frontend file is not formatted
- **THEN** `just fmt-check` fails and `just fmt` fixes it

#### Scenario: Unhandled preview kind

- **WHEN** the engine sends a preview kind that `ui/model.js` does not list
- **THEN** `just test` fails

#### Scenario: Missing test file

- **WHEN** the frontend test file is renamed without updating `just test`
- **THEN** `just test` fails instead of running no tests

### Requirement: Engine view fixtures

The launcher views the frontend is developed against SHALL be generated by a valet-core test that drives the engine with fixed events and a fixed clock, and SHALL be stored in `crates/valet-app/fixtures/views.json`. The test SHALL fail when the stored file differs from the generated views, and `just fixtures` SHALL rewrite it. The browser preview (`ui/dev.html`) SHALL show these views.

#### Scenario: View change without new fixtures

- **WHEN** a change to the engine's `View` alters a fixture screen and `views.json` is not rewritten
- **THEN** `just check` fails and names `just fixtures`

#### Scenario: Preview in a browser

- **WHEN** `crates/valet-app` is served over HTTP and `ui/dev.html?screen=splitError` is opened
- **THEN** the page shows the `splitError` view from `views.json`
