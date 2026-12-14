# Delta

## ADDED Requirements

### Requirement: Learned queries

Choosing an entry in root search with a non-empty query SHALL record a use of the entry under that query (trimmed, lowercased), except while a quicklink's search term is typed. For a query `q`, an entry's learned score SHALL be its recorded uses for `q`, plus half of those for longer queries that start with `q`, with frecency decay.

#### Scenario: A prefix favours the learned choice

- **WHEN** Safari was chosen three times after typing `saf`, and the command `Slack status` was never chosen
- **THEN** typing `s` lists Safari above `Slack status`

### Requirement: Root search score

In root search ordered by use, an entry's score SHALL be its match score plus 8·ln(1 + frecency) plus 20·ln(1 + learned score), and equal scores SHALL keep config order: commands, quicklinks, then apps.

#### Scenario: A much better match still wins

- **WHEN** the query is `clo`, the app Clock was never used and the command `Clipboard history` was chosen once after typing `c`
- **THEN** Clock is listed first
