# Delta

## MODIFIED Requirements

### Requirement: Default PATH directories

`/opt/homebrew/bin`, `/usr/local/bin`, `~/.local/bin`, `~/.cargo/bin` and the config directory's `bin/` SHALL be appended to `PATH` when not already present, with `~` expanded from `HOME`. When Valet runs from an app bundle, the directory holding the bundled `valet` SHALL be appended after them.

#### Scenario: Minimal launchd PATH

- **WHEN** capture fails and the process `PATH` is `/usr/bin:/bin`
- **THEN** the resolved `PATH` is `/usr/bin:/bin` followed by the defaults

#### Scenario: No duplicates

- **WHEN** the shell `PATH` already contains `/opt/homebrew/bin`
- **THEN** it appears once, in the shell's position

#### Scenario: Installed from the DMG

- **WHEN** Valet runs from `/Applications/Valet.app` and `valet` is not otherwise on `PATH`
- **THEN** a plugin running `valet source builtin:apps` runs the bundled `valet`
