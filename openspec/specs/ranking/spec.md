# ranking Specification

## Purpose

How results are matched against the query, highlighted and ordered.

## Requirements

### Requirement: Fuzzy matching

A query SHALL match an item when its characters appear in order,
case-insensitively, in the item's title or in one of its keywords. Matches in
the title SHALL report the matched character positions; keyword-only matches
SHALL report none. Matches at word starts, at the start of the text and in
consecutive runs SHALL score higher than scattered matches.

#### Scenario: Highlight positions

- **WHEN** the query is `cl` and an item's title is `Clipboard history`
- **THEN** it matches with positions 0 and 1

#### Scenario: Word starts beat scattered letters

- **WHEN** the query is `ch` and the titles are `Clipboard history` and
  `Launch`
- **THEN** `Clipboard history` ranks first

#### Scenario: Keyword match

- **WHEN** an item titled `Code` has keyword `vscode` and the query is `vsc`
- **THEN** it matches with no highlighted positions

#### Scenario: Non-ASCII title

- **WHEN** the query is `ca` and the title is `Café app`
- **THEN** the positions count characters, not bytes

### Requirement: Frecency

Choosing an item SHALL record a use for its id within its command. An item's
frecency SHALL be its uses, each weighted by half for every 7 days of age.
Frecency SHALL be stored in `frecency.json` in the data directory, written
atomically, and keep at most 5,000 entries (dropping the lowest).

#### Scenario: Recent use wins

- **WHEN** item A was used once today and item B once 30 days ago
- **THEN** A's frecency is higher than B's

### Requirement: Result order

With an empty query, items SHALL be ordered by frecency, then by source order.
With a query, non-matching items SHALL be hidden and matches ordered by match
score plus a frecency bonus, then by source order.

#### Scenario: Empty query

- **WHEN** the query is empty and the third item was used most
- **THEN** it is listed first and the rest keep source order

#### Scenario: Equal scores keep source order

- **WHEN** two items match with equal score and frecency
- **THEN** the one the source printed first is listed first

#### Scenario: Large lists

- **WHEN** a source has 10,000 items
- **THEN** re-ranking for a new query takes under 50 ms in a release build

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
