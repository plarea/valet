# Delta

## ADDED Requirements

### Requirement: Root order setting

`[settings] root_order` SHALL be `"use"` (default) or `"kind"`. `"use"` ranks root search as one list by use, with a frequently used section for an empty query. `"kind"` keeps per-kind sections and shows only commands for an empty query. Any other value SHALL be a validation problem.

#### Scenario: Invalid value

- **WHEN** `valet.toml` has `[settings] root_order = "alpha"`
- **THEN** validation reports that `root_order` must be `"use"` or `"kind"`
