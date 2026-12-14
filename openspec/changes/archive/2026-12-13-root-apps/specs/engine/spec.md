# Engine Specification Delta

## ADDED Requirements

### Requirement: Apps in the root list

When `apps_in_root` is on, starting a session SHALL load `builtin:apps` into
the root list. A failure SHALL be ignored (no banner at the root list). With a
non-empty root query, matching apps SHALL follow the matching commands in a
section named `Applications`, ranked by match and root-list frecency. A
selected app SHALL have the default actions of `builtin:apps`.

#### Scenario: Typing shows apps

- **WHEN** the root query is `cl`, a command `Clipboard history` exists and
  the app `Clock` is installed
- **THEN** the view shows section `Commands` with `Clipboard history` and
  section `Applications` with `Clock`

#### Scenario: Enter opens an app

- **WHEN** the app `Clock` is selected in the root list and Enter is pressed
- **THEN** `builtin:app.open` runs on `Clock`

#### Scenario: Empty query

- **WHEN** the root query is empty
- **THEN** only the `Commands` section is shown
