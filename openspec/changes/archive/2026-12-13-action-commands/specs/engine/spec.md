## ADDED Requirements

### Requirement: Running action commands

Enter (or Tab) on an action command in the root list, or its hotkey, SHALL run its action with no selected item and an empty template context, record the command's frecency, and stay on the root list showing the action's notifications unless the action closes the launcher.

#### Scenario: Clear from root search

- **WHEN** the user types `clear 5` and presses Enter on "Clear clipboard: last 5 minutes"
- **THEN** `builtin:clipboard.clear` runs with `with = "5m"` and no items, and the launcher shows its notice
