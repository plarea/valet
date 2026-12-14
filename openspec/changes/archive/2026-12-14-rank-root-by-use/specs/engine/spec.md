# Delta

## MODIFIED Requirements

### Requirement: Apps in root search

When `apps_in_root` is on, starting a session SHALL load `builtin:apps` into root search, and a failure SHALL be ignored (no banner in root search). With a non-empty root query, matching apps SHALL be ranked with matching commands and quicklinks in one list named `Results`, or with `root_order = "kind"` follow them in a section named `Applications`. A selected app SHALL have the default actions of `builtin:apps`.

#### Scenario: Typing shows apps

- **WHEN** the root query is `cl`, a command `Clipboard history` exists and the app `Clock` is installed
- **THEN** the `Results` section lists both `Clipboard history` and `Clock`

#### Scenario: Enter opens an app

- **WHEN** the app `Clock` is selected in root search and Enter is pressed
- **THEN** `builtin:app.open` runs on `Clock`

#### Scenario: Empty query

- **WHEN** the root query is empty
- **THEN** no app is listed except in `Frequently used`, and with `root_order = "kind"` only the `Commands` section is shown

#### Scenario: Sections by kind

- **WHEN** `root_order = "kind"` and the root query is `cl`
- **THEN** the view shows section `Commands` with `Clipboard history` and section `Applications` with `Clock`

## ADDED Requirements

### Requirement: Frequently used in root search

With `root_order = "use"` and an empty root query, the view SHALL show a section `Frequently used` listing up to 8 commands, quicklinks and apps with root frecency above 0.1, highest first, followed by a section `Commands` with the other commands in config order. Without such entries only `Commands` SHALL be shown.

#### Scenario: A daily app comes first

- **WHEN** the app Safari was opened from root search five times today and the root query is empty
- **THEN** the first section is `Frequently used`, starting with Safari, followed by `Commands`

#### Scenario: Fresh install

- **WHEN** nothing has been used and the root query is empty
- **THEN** only the `Commands` section is shown
