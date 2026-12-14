---
status: accepted
date: 2026-12-14
decision-makers: Valet maintainers
---

# Build features as plugins on native primitives, not as built-ins

## Context and Problem Statement

Valet started with built-in sources for apps, clipboard history and browser
tabs. Each built-in is Rust code that only Valet's maintainers can change. A
user who wants to change what it shows or does has nothing to edit.
[ADR-0004](0004-json-lines-plugin-protocol.md) and
[ADR-0005](0005-layered-configuration.md) already make plugins, which are
executables speaking JSON Lines, the extension mechanism. The browser tabs
built-in was then rebuilt as a short script using only that protocol.

So which features belong in Valet itself, and which should be plugins?

## Decision Drivers

* Everything is plain text and code the user owns and can change.
* The built-in features prove that the protocol is enough: whatever Valet does
  for itself, a user can do too.
* Some work only the running app can do. It holds the Accessibility
  permission, watches the clipboard continuously, and renders app icons.
* Root search ranks on every keystroke, so it cannot wait for a process to
  start.

## Considered Options

* Keep adding built-in features
* Everything is a plugin, with no native code beyond the protocol
* Native primitives plus features built as plugins

## Decision Outcome

Chosen option: "Native primitives plus features built as plugins", because
it keeps everything a user sees changeable as plain text. It also keeps the
work that only the app can do, or that must be instant, in native code.

Valet is a framework. Its native code provides **primitives**:

* **Actions** any plugin can run, such as `open`, `copy`, `clipboard.set`,
  `clipboard.paste` and `reload-environment`.
* **Data** that only the app can collect, such as the clipboard history and
  the app index, exposed in the plugin protocol's own format.
* **The protocol and engine:** sources, actions, directives, ranking and
  frecency.

**Features** are built on those primitives as plugins, either in a user's
config or shipped as cookbook recipes.

Two rules follow from this:

1. **Every built-in feature must be reproducible as a cookbook recipe.** If one
   is not, the protocol has a gap. The fix is to close that gap, for example
   with a new directive, not to add another built-in.
2. **When native code is unavoidable, expose it as a primitive or as data**
   (an action, or protocol JSON Lines from the CLI), not only as a finished
   feature.

A built-in source is kept only when a plugin would be clearly worse, as with
apps in root search, which must be instant. Even then, its data is
available to plugins.

### Consequences

* Good, because every user-visible feature can be read, copied and changed as
  plain text.
* Good, because rebuilding built-ins as recipes finds the protocol's gaps,
  such as an action not being able to refresh its list.
* Good, because the Rust code shrinks to the parts that need it.
* Bad, because a plugin starts a process, which is slower than calling Rust in
  the same process. This matters only for sources that are re-run often.
* Bad, because a script copied into a user's config does not get fixes from
  new Valet releases.

### Confirmation

* Each built-in source in `valet list sources` has an equivalent recipe in
  `docs/cookbook.md`, or a stated reason why it cannot have one.
* Proposals that add a built-in source or feature-level action explain why a
  plugin on existing primitives cannot do it.

## Pros and Cons of the Options

### Keep adding built-in features

* Good, because built-ins are fast and work without any setup.
* Bad, because users cannot change them, and the protocol's gaps go unnoticed.

### Everything is a plugin

* Good, because there is a single mechanism.
* Bad, because a plugin cannot hold Valet's Accessibility permission or watch
  the clipboard, and root search would wait on processes.

### Native primitives plus features built as plugins

* Good, because native code is used only where a plugin cannot do the work.
* Neutral, because primitives need the same care as a public API: they are one.
