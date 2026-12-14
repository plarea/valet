# app-status Specification

## Purpose

Defines what the running Valet app reports about itself (version, permissions, launch at login) so the CLI can guide setup, and how it starts at login and greets a first launch.

## Requirements

### Requirement: Status file

While running, the app SHALL write `status.json` in the data directory with its version, app path, config directory, process id, whether it has Accessibility permission, whether it is registered to launch at login, and the time written, at start and at least every 5 seconds. A status written more than 10 seconds ago SHALL be treated as the app not running.

#### Scenario: Fresh status

- **WHEN** the app has been running for a few seconds
- **THEN** `status.json` exists and its `updated_at` is within the last 10 seconds

#### Scenario: Stale status

- **WHEN** `status.json` was written 60 seconds ago
- **THEN** the CLI reports the app as not running

### Requirement: Launch at login

When running from an app bundle, the app SHALL register itself as a login item when `[settings] launch_at_login` is true and unregister when false, at start and on config reload. Outside a bundle it SHALL not change login items.

#### Scenario: Turned off

- **WHEN** the bundled app is registered and the config sets `launch_at_login = false`
- **THEN** after the config reloads, the app is no longer a login item

### Requirement: Welcome on first launch

When the app creates the config directory on first launch, it SHALL show the launcher with a notice naming the launcher hotkey and `valet setup`.

#### Scenario: First launch

- **WHEN** the app starts and no config directory exists
- **THEN** it writes the starter config and shows the launcher with a welcome notice
