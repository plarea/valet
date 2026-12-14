# Configuration Specification Delta

## ADDED Requirements

### Requirement: Clipboard history setting

`[settings] clipboard_history` SHALL be a non-negative integer, default 500:
the most unpinned clipboard entries kept. `0` SHALL turn recording off.

#### Scenario: Off

- **WHEN** `valet.toml` has `[settings] clipboard_history = 0`
- **THEN** the launcher records no clipboard changes
