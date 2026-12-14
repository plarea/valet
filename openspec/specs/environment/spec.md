# environment Specification

## Purpose

Every plugin run gets the environment the user has in their terminal, even
when Valet is started by launchd. This capability defines how that
environment is built and how its provenance is reported.

## Requirements

### Requirement: Resolution order

The environment for plugin runs SHALL be built in this order, later layers
winning: the base environment (the captured login shell environment, or the
process environment when capture fails), then default `PATH` directories,
then `[env]` from the configuration.

#### Scenario: Config overrides the shell

- **WHEN** the login shell sets `GH_HOST=github.com` and `[env]` sets
  `GH_HOST = "ghe.example.com"`
- **THEN** plugins see `GH_HOST=ghe.example.com`

#### Scenario: Capture fails

- **WHEN** the login shell exits non-zero, times out or prints no marker
- **THEN** the process environment is the base
- **AND** the failure is recorded for `valet doctor`

### Requirement: Login shell capture

Valet SHALL run the user's `$SHELL` (default `/bin/zsh`) with `-l -i -c` and a
command that prints a unique marker followed by `env -0`, with stdin closed.
Only output after the marker SHALL be parsed, as NUL-separated `NAME=value`
entries. The run SHALL time out after 3 seconds and its process group SHALL
be killed on timeout.

#### Scenario: Banner before the marker

- **WHEN** the shell prints `Welcome!` before the marker
- **THEN** the banner is ignored and the variables after the marker are read

#### Scenario: Multi-line value

- **WHEN** a variable's value contains a newline
- **THEN** it is captured intact

#### Scenario: Slow shell

- **WHEN** the shell does not finish within 3 seconds
- **THEN** capture fails with a timeout and no shell process is left running

#### Scenario: Shell-session variables are dropped

- **WHEN** the captured environment contains `PWD`, `OLDPWD`, `SHLVL` or `_`
- **THEN** those variables are not part of the resolved environment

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

### Requirement: Config expansion

Values in `[env]` SHALL expand `$NAME` and `${NAME}` from the environment
resolved so far (unset names expand to nothing), `$$` to `$`, and a leading
`~` (alone or followed by `/`), also after each `:` separator, to `HOME`.

#### Scenario: Prepending to PATH

- **WHEN** `[env]` sets `PATH = ["~/.local/share/mise/shims", "$PATH"]` and
  `HOME=/Users/ada`
- **THEN** `PATH` starts with `/Users/ada/.local/share/mise/shims` followed by
  the shell and default entries

### Requirement: Provenance

Each resolved variable SHALL record whether it came from the shell, the
process, the defaults or the config, and each `PATH` entry SHALL record the
layer that introduced it.

#### Scenario: PATH entry origins

- **WHEN** the shell `PATH` is `/usr/bin` and `[env]` prepends `~/bin`
- **THEN** `/usr/bin` is reported as from the shell, `~/bin` (expanded) as
  from the config and `/opt/homebrew/bin` as a default
