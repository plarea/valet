# Quicklinks Specification Delta

## Purpose

Keyword searches and bookmarks typed into root search, such as `npm react`.

## ADDED Requirements

### Requirement: Keyword search

When the root query is a quicklink keyword, a space and a term, that
quicklink SHALL be the first, selected row, titled `Search <name> for
“<term>”` with the URL as subtitle. Enter SHALL open the URL with `{{query}}`
replaced by the percent-encoded term and close the launcher.

#### Scenario: npm react

- **WHEN** a quicklink has keyword `npm` and url
  `https://www.npmjs.com/search?q={{query}}`, and the user types `npm react`
  and presses Enter
- **THEN** `https://www.npmjs.com/search?q=react` opens and the launcher
  closes

#### Scenario: Encoding

- **WHEN** the term is `a b&c`
- **THEN** the query part of the URL is `a%20b%26c`

### Requirement: Finding quicklinks

With a non-empty root query that is not an active keyword search, quicklinks
SHALL be ranked by name and keyword with commands and shown in a `Quick
links` section. Enter or Tab on a quicklink whose URL has `{{query}}` SHALL
set the root query to `<keyword> `; on one without it, Enter SHALL open the
URL.

#### Scenario: Partial name

- **WHEN** the user types `np` and presses Enter on the npm quicklink
- **THEN** the query becomes `npm` and the row reads `Search npm…`

### Requirement: Quicklink hotkey

A quicklink's `hotkey` SHALL show the launcher with `<keyword>` typed.

#### Scenario: Hotkey

- **WHEN** the npm quicklink has `hotkey = "ctrl+alt+n"` and it is pressed
- **THEN** the launcher shows with the query `npm`
