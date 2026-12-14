# Engine Specification Delta

## ADDED Requirements

### Requirement: Reloading after an action

When a built-in action's outcome asks for a reload and its frame is on top,
the session SHALL rerun that frame's source without the cache, keep the
launcher open and keep the selected row index, clamped to the new list.

#### Scenario: Delete keeps position

- **WHEN** the third of five entries is deleted
- **THEN** the list reloads with four entries and the third row is selected
