# Design

## Decisions

### D1: JXA with bulk property reads

One `osascript -l JavaScript` run per listing. The script reads
`windows.id()`, `windows.tabs.id()`, `windows.tabs.title()` and
`windows.tabs.url()` as whole arrays (four Apple events, not four per tab, so
hundreds of tabs list quickly) and prints JSON. The browser name is passed as
an argument, never spliced into the script. `Application(name).running()` is
checked first so listing never launches the browser.

### D2: Items

id = the tab's id (stable while the browser runs); title = the tab title, or
the URL when empty; subtitle = the URL; `data = {browser, window, tab, url}`.
Tabs keep the browser's order (window by window).

### D3: Actions find tabs by id

`tab.focus` and `tab.close` run a second script with the browser, window id
and tab id as arguments; it finds the tab by id, so a tab that moved still
works. Focus sets the window's `activeTabIndex`, raises the window (`index =
1`) and activates the browser.

### D4: Permission errors

osascript error -1743 ("Not authorized to send Apple events") becomes
"Valet may not control <browser>: allow it in System Settings → Privacy &
Security → Automation".
