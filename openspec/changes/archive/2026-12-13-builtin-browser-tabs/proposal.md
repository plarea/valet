# Proposal

## Why

Switching to an open browser tab by typing part of its title is one of the
four workflows Valet was started for (docs/design.md §2: "Tabs in Brave (any
Chromium browser)").

## What Changes

- `builtin:browser-tabs` lists the open tabs of a Chromium-based browser
  (Brave by default; `args.browser` names another, e.g. "Google Chrome",
  "Arc", "Microsoft Edge") through JavaScript for Automation (`osascript -l
  JavaScript`). A browser that is not running yields no tabs and is not
  launched.
- `tab.focus` brings the browser, the tab's window and the tab to the front;
  `tab.close` closes tabs and reloads the list.
- Commands with this source and no `actions` get Switch to tab (enter), Copy
  URL (cmd+c) and Close tab (cmd+w). Built-in defaults may now carry a `with`.
- macOS asks once per browser for the Automation permission; a refusal
  becomes a clear error that says where to allow it.

## Capabilities

### New Capabilities

- `builtin-browser-tabs`: the tabs source and its actions.

### Modified Capabilities

None.

## Impact

- `valet-builtins` gains `tabs.rs`; `Programs.osascript` is reused.
- `valet-core::builtins::DefaultAction` gains `with`.
