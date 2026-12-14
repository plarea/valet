## ADDED Requirements

### Requirement: Setup command

`valet setup` SHALL check, in order, that Valet.app is installed, the app is running, the config exists, Accessibility is granted, and launch at login is on, and explain Automation permission and the launcher hotkey. Each step SHALL print `✓` or `✗` with what to do. It SHALL exit 0 when every checked step passes and 1 otherwise.

#### Scenario: Not running, non-interactive

- **WHEN** `valet setup` runs without a terminal and there is no fresh status file
- **THEN** it prints `✗` for the running step with how to start Valet, and exits 1

#### Scenario: All good

- **WHEN** a fresh status reports Accessibility and launch at login on, and the config exists
- **THEN** every step prints `✓` and it exits 0

### Requirement: Setup fixes

On a terminal, `valet setup` SHALL offer to fix a failing step (start the app, create the config, open the System Settings pane) and re-check after the user presses Enter. `--yes` SHALL accept every offer; without a terminal it SHALL only report.

#### Scenario: Opening Accessibility settings

- **WHEN** Accessibility is not granted and the user accepts the offer
- **THEN** System Settings opens at Privacy & Security › Accessibility and the step is checked again after Enter

### Requirement: App status in doctor

`valet doctor` SHALL report whether the app is running, its version, Accessibility and launch at login from the status file, in text and under `app` in `--json`. The app's state SHALL not change doctor's exit status.

#### Scenario: App not running

- **WHEN** `valet doctor --json` runs with no status file
- **THEN** its output has `app.running` false and the exit status depends only on the config and environment
