# Builtin Browser Tabs Specification Delta

## Purpose

Listing, switching to and closing the tabs of a Chromium-based browser.

## ADDED Requirements

### Requirement: Tabs source

`builtin:browser-tabs` SHALL list the open tabs of the browser named by
`args.browser` (default "Brave Browser"), window by window in the browser's
order. Each item's id SHALL be the tab id, its title the tab title (the URL
when the title is empty), its subtitle the URL, and its data SHALL hold
`browser`, `window`, `tab` and `url`. When the browser is not running the
source SHALL return no items without launching it.

#### Scenario: Two windows

- **WHEN** Brave has a window with tabs A and B and another with tab C
- **THEN** the items are A, B and C with their URLs as subtitles

#### Scenario: Browser not running

- **WHEN** the browser is not running
- **THEN** the list is empty and the browser stays closed

### Requirement: Tab actions

`tab.focus` SHALL activate the browser, raise the tab's window and select the
tab, then close the launcher. `tab.close` SHALL close the selected tabs, keep
the launcher open and reload the list.

#### Scenario: Close a tab

- **WHEN** Close tab runs on tab B
- **THEN** B is closed in the browser and the list no longer shows it

### Requirement: Default tab actions

A command with `source = "builtin:browser-tabs"` and no `actions` SHALL get
Switch to tab (enter), Copy URL (cmd+c, copying `data.url`) and Close tab
(cmd+w).

#### Scenario: Copy URL

- **WHEN** ⌘C is pressed on a tab
- **THEN** its URL is on the clipboard

### Requirement: Automation permission errors

When macOS refuses Valet control of the browser, the failure SHALL say which
browser and where to allow it (System Settings → Privacy & Security →
Automation).

#### Scenario: Refused

- **WHEN** the user declined the Automation prompt for Brave
- **THEN** the banner says Valet may not control Brave Browser and where to
  allow it
