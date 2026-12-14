# Design

## Decisions

### D1: Quicklinks are root rows, not commands

A command needs a source and opens a list; a quicklink opens a URL from the
root query. The root list's ranked indices cover commands, then quicklinks,
then apps (offsets by count), and the view groups consecutive rows of one
kind into sections (`Commands`, `Quick links`, `Applications`).

### D2: Active quicklink

When the root query is `<keyword> <rest>` and `<keyword>` is a quicklink's,
that quicklink is ranked first and selected, its title becomes
`Search <name> for “<rest>”` and its subtitle the URL that would open. The
rest of the root list is ranked against the whole query as usual.

### D3: Opening

The URL template is rendered with `query` set to the percent-encoded rest
(RFC 3986 unreserved characters kept, everything else `%XX` of its UTF-8,
spaces as `%20`). The session runs the built-in `open` action with the URL,
records root frecency under `quicklink:<keyword>`, and closes. With an empty
rest, Enter does nothing.

### D4: Hotkeys

A quicklink hotkey shows the launcher at the root with `<keyword>` typed
(`Session::set_query`), reusing the app's existing hotkey registration.
