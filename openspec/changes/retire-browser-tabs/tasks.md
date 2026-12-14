# Tasks

## 0. Gate

- [ ] 0.1 `reload-directive` is applied and archived
- [ ] 0.2 The user confirms that ⌘⇧' lists, switches to and closes Brave tabs through the script in the running app, and that Automation is still attributed to Valet

## 1. Plugin

- [ ] 1.1 Make `docs/cookbook/bin/browser-tabs` catch error -1743 and exit 1 with the browser name and the System Settings path (D4)
- [ ] 1.2 Write `bin/browser-tabs` from `valet init` and first launch (only if absent, mode 0755), including the file at compile time (D2); init tests for a fresh directory and for an edited copy being kept
- [ ] 1.3 A test that the script starts with a shebang and passes `bash -n`

## 2. Remove the built-in

- [ ] 2.1 Delete `tabs.rs` and `jxa/`, and the tabs code in `valet-builtins` `lib.rs` and `tests.rs`
- [ ] 2.2 Remove the catalog entries, `TAB_DEFAULTS` and the name in `suggest.rs`; update `config/tests.rs` and `crates/valet-cli/tests/cli.rs`
- [ ] 2.3 The retired built-ins table with the migration message (D3), and its test
- [ ] 2.4 Frontend: remove `builtin:browser-tabs` from `icons.js` and `dev.js`
- [ ] 2.5 Reword the `valet setup` Automation step and the `Info.plist` usage text to "tab commands" or plugins; keep the entitlement

## 3. Starter config and docs

- [ ] 3.1 Starter `init/valet.toml`: a tabs command with the plugin's exec source and actions; update `init/AGENTS.md`
- [ ] 3.2 Docs: remove the built-in from configuration.md; in the cookbook, make the script recipe the browser tabs recipe; update design.md (features table, platform table, capability list, milestone list)
- [ ] 3.3 `just fmt`, `just docs-gen`, `just check`; archive this change with `retire_capabilities: true` so the `builtin-browser-tabs` spec is deleted
