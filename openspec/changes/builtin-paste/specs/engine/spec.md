# Engine Specification Delta

## ADDED Requirements

### Requirement: Paste after closing

When an action's outcome asks to paste, the session SHALL emit `Close` and
then `Paste`, so the launcher hides before the keystroke is sent.

#### Scenario: Order of effects

- **WHEN** a built-in paste action finishes
- **THEN** the effects are `Close` followed by `Paste`
