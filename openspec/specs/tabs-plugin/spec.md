# tabs-plugin Specification

## Purpose

The first-party `browser-tabs` plugin, which lists, switches to and closes the tabs of a Chromium-based browser using only the plugin protocol.

## Requirements

### Requirement: Listing tabs

`browser-tabs list [browser]` SHALL print one item per open tab of the named Chromium-based browser (default "Brave Browser"), window by window in the browser's order. Each item's id SHALL be the tab id, its title the tab title (the URL when the title is empty), its subtitle the URL, and its data SHALL hold `browser`, `window`, `tab` and `url`. When the browser is not running it SHALL print nothing and SHALL NOT launch it.

#### Scenario: Two windows

- **WHEN** Brave has a window with tabs A and B and another with tab C
- **THEN** the items are A, B and C, with their URLs as subtitles

#### Scenario: Browser not running

- **WHEN** `browser-tabs list "Google Chrome"` runs and Chrome is not running
- **THEN** it prints nothing, exits 0, and Chrome stays closed

### Requirement: Switching and closing

`browser-tabs focus <browser> <id>` SHALL select the tab, raise its window and activate the browser, printing nothing so the launcher closes. `browser-tabs close <browser> <id>...` SHALL close those tabs and print `notify` and `reload` directives, so the list stays open without them.

#### Scenario: Close a tab

- **WHEN** ⌘W is pressed on tab B in the starter tabs command
- **THEN** B is closed in the browser, and the launcher stays open listing the remaining tabs

### Requirement: Automation refused

When macOS refuses control of the browser, the plugin SHALL exit 1 with a message that names the browser and says where to allow it (System Settings → Privacy & Security → Automation).

#### Scenario: Refused

- **WHEN** the user declined the Automation prompt for Brave
- **THEN** the banner says Valet may not control Brave Browser and where to allow it
