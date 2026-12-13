---
status: accepted
date: 2026-12-13
decision-makers: Valet maintainers
---

# Run plugins with the user's login shell environment

## Context and Problem Statement

macOS GUI apps launched from Finder, the Dock or a login item do not load
shell configuration; their `PATH` is `/usr/bin:/bin:/usr/sbin:/sbin`. Tools
installed with Homebrew, cargo, mise/asdf or set up in `.zshrc` would be
invisible to plugins. How should Valet find executables and set their
environment?

## Decision Drivers

* "Works in my terminal" should mean "works in Valet"
* Behavior is explainable and debuggable
* Startup must not hang on a slow or broken shell config
* Users can always override

## Considered Options

* Capture the login shell environment, plus defaults, plus config overrides
* Fixed default PATH only
* Require users to configure PATH explicitly

## Decision Outcome

Chosen option: "Capture the login shell environment, plus defaults, plus
config overrides". Resolution order, later wins:

1. Defaults always added: `/opt/homebrew/bin`, `/usr/local/bin`,
   `~/.local/bin`, `~/.cargo/bin`, `~/.config/valet/bin`.
2. The environment of `$SHELL` run as a login, interactive shell, printed after
   a unique marker (banners are ignored), with a ~3 s timeout and fallback.
3. `[env]` in config.

Executables are resolved only through that `PATH` or by absolute path; Valet
never scans arbitrary directories. The environment is re-resolved on config
reload and on demand.

### Consequences

* Good, because most setups work with no configuration.
* Good, because `valet doctor` can explain where every value came from.
* Bad, because running an interactive shell can be slow or print noise;
  mitigated by the marker, the timeout and caching.

### Confirmation

* `valet doctor` reports the resolved `PATH` with sources, and any missing
  executables referenced in config.
* Tests cover marker parsing, timeouts and override precedence.

## Pros and Cons of the Options

### Capture login shell environment

* Good, because it matches the user's terminal.
* Bad, because it depends on the user's shell config behaving.

### Fixed default PATH

* Good, because it is simple and fast.
* Bad, because version managers and custom installs are missed.

### Explicit configuration only

* Good, because it is fully predictable.
* Bad, because it guarantees a bad first-run experience.

## More Information

VS Code resolves the shell environment for GUI launches in a similar way.
