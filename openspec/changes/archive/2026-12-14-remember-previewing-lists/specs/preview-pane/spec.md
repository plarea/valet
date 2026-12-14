# Delta

## MODIFIED Requirements

### Requirement: Split layout

When the pane is shown the panel SHALL be 960 points wide, with the results in a 380-point column whose rows put the title above the subtitle, and the pane filling the rest. A list SHALL show the pane only if its command has a preview program or one of its items has a `preview`, or, while it loads, if the command's items had a `preview` earlier since the launcher started; other lists and root search SHALL keep the 720-point single column.

#### Scenario: List without previews

- **WHEN** a command's source prints items without `preview` and the command has no preview program
- **THEN** the panel stays 720 points wide with no pane and no Preview button

#### Scenario: Opened by hotkey

- **WHEN** a command with a preview program, or whose items showed previews before since the launcher started, is opened by its hotkey
- **THEN** the panel appears at 960 points wide without first showing at 720

#### Scenario: First open of inline previews

- **WHEN** a command without a preview program is opened for the first time since the launcher started and its items have `preview`
- **THEN** the panel widens to 960 points when the first such item arrives
