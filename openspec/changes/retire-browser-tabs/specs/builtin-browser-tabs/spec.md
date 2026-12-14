# Delta

## REMOVED Requirements

### Requirement: Tabs source

**Reason**: Replaced by the first-party `browser-tabs` plugin (ADR-0013).
**Migration**: Use `source = { exec = ["browser-tabs", "list", "<browser>"] }`; see the `tabs-plugin` spec and the cookbook recipe.

### Requirement: Tab actions

**Reason**: Replaced by the plugin's `focus` and `close` commands.
**Migration**: Use exec actions `["browser-tabs", "focus", "{{data.browser}}", "{{id}}"]` and `["browser-tabs", "close", "{{data.browser}}", "{{id}}"]`.

### Requirement: Default tab actions

**Reason**: Exec sources have no default actions; the recipe lists them.
**Migration**: Copy the `actions` from the cookbook recipe or the starter config.

### Requirement: Automation permission errors

**Reason**: Moved to the plugin.
**Migration**: None; see `tabs-plugin` requirement "Automation refused".
