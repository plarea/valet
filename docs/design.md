# Valet design

Valet is a free, keyboard-driven launcher (an Alfred/Raycast replacement) whose
configuration lives entirely in plain text. Every workflow is a small pipeline:

> **a source produces items → you search them → an action does something with the selected item**

This document explains the shape of Valet and why: the model, the
architecture and the non-functional requirements. It is an overview, not the
source of truth for details:

- **Behavior** is specified in [`openspec/specs/`](../openspec/specs/) and
  changed only through OpenSpec changes.
- **Formats and commands** are documented in [`reference/`](reference/):
  configuration, items, plugin protocol, environment, CLI and launcher. When
  this document and a reference page disagree, the reference page wins.
- **Decisions** are ADRs in [`decisions/`](decisions/README.md).
- Status: living overview; Milestones 0–3 are implemented
- Last updated: 2026-12-14

## Table of contents

1. [Goals and non-goals](#1-goals-and-non-goals)
2. [Motivating examples](#2-motivating-examples)
3. [Core model](#3-core-model)
4. [Plugin protocol](#4-plugin-protocol)
5. [Configuration](#5-configuration)
6. [Environment and command resolution](#6-environment-and-command-resolution)
7. [Architecture](#7-architecture)
8. [Platform integration (macOS)](#8-platform-integration-macos)
9. [CLI](#9-cli)
10. [Agent-friendly documentation](#10-agent-friendly-documentation)
11. [Security and trust](#11-security-and-trust)
12. [Engineering process](#12-engineering-process)
13. [Tooling and determinism](#13-tooling-and-determinism)
14. [Roadmap](#14-roadmap)
15. [Open questions](#15-open-questions)

---

## 1. Goals and non-goals

### Goals

- **Free and local.** No accounts, no paid tier, no telemetry.
- **Configuration is plain text.** It can be checked into version control,
  diffed, and shared. There is no hidden GUI-only state.
- **Composable.** Sources, actions and drill-down lists combine freely, and a
  user-defined source can use every built-in action.
- **Extensible in any language.** Anything that can read and write JSON lines
  can be a source or an action.
- **Agent-friendly.** An AI agent can configure, test and debug Valet for its
  human without touching the GUI.
- **Fast.** The launcher feels instant: the panel appears in under 50 ms, and
  cached results are shown before fresh ones arrive.
- **macOS first, Linux possible.** Only macOS is required, but nothing
  OS-specific leaks out of the platform layer.

### Non-goals (for now)

- A plugin marketplace or extension store.
- Windows support.
- A GUI settings editor. Config is edited as text, possibly by an agent.
- Compatibility with Raycast or Alfred extensions.

### Success test

> Someone can add a useful new source in roughly 20–40 lines of understandable
> code, without modifying Valet.

---

## 2. Motivating examples

| Workflow | Source | Default action (Enter) | Alternate actions |
| --- | --- | --- | --- |
| Clipboard | Clipboard history | Put the entry on the clipboard (then `cmd+v` works) | Paste directly, pin, delete |
| Browser tabs | Tabs in Brave (any Chromium browser) | Focus the browser and that tab | Copy URL, close tab |
| GitHub repos | Repos in a GitHub org | Open in browser | Copy SSH clone URL, browse PRs → open PR |
| Apps | Installed applications | Open the app, or focus it if running | Reveal in Finder, quit, copy bundle ID |

These four exercise four different integration styles: local storage, browser
automation, a remote API, and OS application management. They are the
validation set for the core model.

---

## 3. Core model

### 3.1 Item

Everything passed between stages is a structured **item**, never a bare
string, so that the selected item still carries its source-specific data
(window/tab IDs, clipboard representations, repo URLs, …).

```jsonc
{
  "id": "https://github.com/plarea/valet",   // required, stable within the source
  "title": "valet",                          // required, displayed and searched
  "subtitle": "Launcher",                    // optional, displayed and searched
  "keywords": ["launcher", "rust"],          // optional, searched but not displayed
  "icon": { "path": "…" },                   // optional: path, app bundle, SF Symbol, or emoji
  "preview": { "markdown": "…" },            // optional, shown in the details pane
  "data": { "url": "…", "sshUrl": "…" }      // optional, arbitrary JSON passed to actions
}
```

- The full format, including icons and error handling, is in
  [`reference/items.md`](reference/items.md).
- `id` is **required**. It keeps the selection stable while results stream in,
  and it is used for deduplication, caching, and frecency ranking.
- Ranking and filtering wrap items; they never rewrite them.

### 3.2 Source

A source produces a stream of items. There are two kinds:

- **List sources** (apps, repos, tabs, clipboard) produce a list once (or from
  cache), and Valet fuzzy-filters it locally.
- **Query sources** (calculator, web search, GitHub code search) receive the
  typed query and return their own results. Valet debounces keystrokes and
  cancels the previous run when the query changes.

All sources are asynchronous and cancellable, report per-source loading and
error states, and may be cached with **stale-while-revalidate**: cached
results are shown immediately while a refresh runs in the background.

### 3.3 Action

An action consumes the selected item(s) and does one of the following:

- **finishes**: performs a side effect and closes the launcher (the default);
- **pushes** a new list of items onto the navigation stack (drill-down), e.g.
  repo → "Pull requests" → PR list. Esc pops back.
- **reports** an error or notification and stays open.

Actions receive a **list** of items, so multi-select (e.g. close five tabs)
needs no separate API. A single selection is a list of one.

Each command has a default action (Enter), alternate actions bound to
modifier keys, and an action palette (`cmd+k`) listing all of them.

### 3.4 Command

A **command** is the user-facing unit: a name, an optional hotkey and/or
keyword, one source, and its actions. Commands are what appear in root
search when Valet opens.

### 3.5 Pipeline definition vs. launcher state

The pipeline definition (source → actions) is kept strictly separate from
interactive UI state (query, results, selection, navigation stack). This makes
the engine usable without a GUI, from the CLI, tests and agents, and is the
reason `valet run` (see §9) is possible.

### 3.6 Ranking

Fuzzy match score combined with **frecency** (how often and how recently an
item's `id` was chosen in that command). Frecency data is stored locally and
is the only runtime state Valet keeps besides caches and clipboard history.

---

## 4. Plugin protocol

The core extensibility idea: **a source or action is any executable**, and
Valet talks to it only through stdin, stdout, environment variables and the
exit code. See [ADR-0004](decisions/0004-json-lines-plugin-protocol.md).

### 4.1 Sources

Valet runs the program; the program prints **one JSON item per line** (JSON
Lines) to stdout. Valet reads lines as they arrive, so results stream in.

```sh
#!/bin/sh
# ~/.config/valet/bin/plarea-repos
gh repo list plarea --limit 500 --json name,url,sshUrl,description \
  | jq -c '.[] | {id: .url, title: .name, subtitle: .description, data: .}'
```

### 4.2 Actions

Valet runs the program with the selected items as a JSON array on stdin.

```sh
#!/bin/sh
# ~/.config/valet/bin/copy-ssh-url
jq -r '.[0].data.sshUrl' | pbcopy
```

If an action prints items to stdout, Valet **pushes them as a new list**
(drill-down). If it prints nothing and exits 0, the launcher closes.

### 4.3 Context passed to plugins

| Variable | Meaning |
| --- | --- |
| `VALET_PROTOCOL` | Protocol version, e.g. `1` |
| `VALET_QUERY` | Current query text (query sources) |
| `VALET_ARGS` | JSON object of the command's configured arguments |
| `VALET_COMMAND` | ID of the command being run |
| `VALET_CACHE_DIR` | A per-command directory the plugin may use for its own caching |

The complete list is in [`reference/protocol.md`](reference/protocol.md).

### 4.4 Rules

The full rules are in the `plugin-protocol` spec; plugin authors should read
[`reference/protocol.md`](reference/protocol.md). In summary:

- Exit code 0 means success; non-zero shows stderr in the launcher as an error.
- stderr is always captured into Valet's log, never parsed.
- Each run has a timeout (configurable, default 10 s for sources, 30 s for actions).
- Cancelled runs are terminated, along with their whole process group.
- Lines that are not valid items are reported (with line number) by
  `valet run` and `valet doctor`, and skipped by the launcher.
- Directives are lines with a `"$valet"` key, e.g.
  `{"$valet": "notify", "message": "Copied"}`. The vocabulary (`notify`,
  `set-query`, `stay`, `reload`) is listed in the protocol reference.
- A command may also name a **preview program**, which gets the selected item
  on stdin and prints one preview object for the details pane.

### 4.5 Built-ins

Built-in sources and actions (apps, clipboard, open URL, copy, paste, …) are
implemented natively for speed but **use the same item model**, so built-in
and user-defined pieces mix freely. They are named `builtin:<name>`.

Valet is a framework: native code provides **primitives** (actions such as
open, copy and paste; data only the app can collect, such as clipboard
history and the app index; the protocol and engine), and **features are
plugins** built on them
([ADR-0013](decisions/0013-primitives-over-built-in-features.md)). Every
built-in feature must be reproducible as a cookbook recipe. Browser tabs are
the first-party `browser-tabs` plugin, which `valet init` writes to `bin/`.

---

## 5. Configuration

See [ADR-0005](decisions/0005-layered-configuration.md); the full format is in
[`reference/configuration.md`](reference/configuration.md). Configuration has
three layers:

1. **Protocol**: anything that speaks §4 works, in any language.
2. **Declarative TOML** wires things together: hotkeys, keywords, commands,
   which source feeds which actions. This covers the common cases with no code.
3. **Optional SDKs** (TypeScript and/or Lua, later) are a convenience for
   writing protocol-speaking plugins. They are never required.

### 5.1 Location

`$XDG_CONFIG_HOME/valet/` if set, otherwise `~/.config/valet/`, on macOS too,
so the config sits with other dotfiles and is easy to version.

```text
~/.config/valet/
├── valet.toml        # settings, environment, commands
├── commands/         # optional: one *.toml file per command, merged in
├── bin/              # user plugins; on Valet's PATH automatically
└── AGENTS.md         # written on first run: how to configure Valet (see §10)
```

### 5.2 Example

```toml
#:schema ./schema.json

[settings]
hotkey = "alt+space"

[env]
PATH = ["~/.local/share/mise/shims", "$PATH"]

[[command]]
id      = "clipboard"
name    = "Clipboard history"
hotkey  = "cmd+shift+v"
source  = "builtin:clipboard"
actions = [
  { key = "enter",     run = "builtin:clipboard.set" },
  { key = "cmd+enter", run = "builtin:clipboard.paste" },
]

[[command]]
id      = "plarea-repos"
name    = "Plarea repos"
keyword = "gh"
source  = { exec = ["plarea-repos"], cache = "1h" }
actions = [
  { key = "enter", run = "builtin:open",  with = "{{data.url}}" },
  { key = "cmd+c", run = "builtin:copy",  with = "{{data.sshUrl}}" },
  { key = "cmd+p", name = "Pull requests", push = "repo-prs",
    args = { repo = "plarea/{{title}}" } },
]

[[source]]   # reusable, parameterized source, used by "push"
id   = "repo-prs"
exec = ["gh", "pr", "list", "-R", "{{args.repo}}", "--json", "number,title,url"]
item = { id = "{{url}}", title = "#{{number}} {{title}}" }   # map raw JSON → items
```

Notes:

- `exec` is **always an argument array**, never a shell string (see §11).
  Template values are substituted into individual arguments only.
- `item` maps arbitrary JSON output (one object per line or a top-level array)
  into items, so tools like `gh --json` can be used without `jq`.
- The config is described by a **JSON Schema** (`valet schema`; `valet init`
  writes it next to the config as `schema.json`) for editor validation.
  `valet validate` checks the same rules and more.
- Config is **hot-reloaded**. Errors appear in the launcher and in
  `valet validate`; they are never silently ignored.

---

## 6. Environment and command resolution

See [ADR-0006](decisions/0006-resolve-login-shell-environment.md); details
are in [`reference/environment.md`](reference/environment.md).

**Problem:** macOS GUI apps launched from Finder, the Dock or a login item do
not load the user's shell config. Their `PATH` is just
`/usr/bin:/bin:/usr/sbin:/sbin`, so Homebrew (`/opt/homebrew/bin`), cargo,
mise/asdf shims and anything set up in `.zshrc` are invisible. "Works in my
terminal but not in Valet" must not become the first bug report.

**Resolution order** (later wins):

1. **Defaults** that are always appended: `/opt/homebrew/bin`, `/usr/local/bin`,
   `~/.local/bin`, `~/.cargo/bin`, `~/.config/valet/bin`.
2. **Login shell environment**, captured at startup by running the user's
   `$SHELL` as a login, interactive shell and printing the environment after a
   unique marker (shells may print banners). Timeout ~3 s; on failure, fall
   back to defaults and report it in `valet doctor`.
3. **`[env]` in config**, which overrides everything. `$PATH` and `~` are expanded.

The resolved environment is used for every plugin run. It is re-resolved on
config reload and through a "Reload environment" command, so a fresh
`brew install` doesn't require restarting Valet.

**Commands are resolved only via the resolved `PATH` or an absolute path.**
Valet never scans arbitrary directories for plugins.

`valet doctor` prints the resolved `PATH`, where each entry came from
(default, shell, or config), and whether every executable referenced in the
config can be found.

---

## 7. Architecture

See [ADR-0003](decisions/0003-rust-with-platform-abstraction.md).

Rust, as a Cargo workspace. Only one layer is per-platform.

```text
crates/
├── valet-core       # item model, protocol, engine, fuzzy matching, ranking,
│                    # config + schema, env resolution, caching. No OS code.
├── valet-platform   # traits: hotkeys, panel window, clipboard, apps, focus, paste
│   └── macos        #   AppKit / CoreGraphics / AppleScript implementation
│   └── (linux)      #   later: X11/Wayland, .desktop files
├── valet-builtins   # built-in sources/actions on top of the platform traits
├── valet-cli        # `valet` binary: validate, doctor, run, list, docs
└── valet-app        # the launcher UI and background daemon
```

```text
            ┌──────────────┐     JSON lines      ┌─────────────────┐
 hotkey ──▶ │  valet-app   │ ◀──────────────────▶ │ user executables│
            │  (UI state)  │                      └─────────────────┘
            └──────┬───────┘
                   │ queries / selections
            ┌──────▼───────┐       traits        ┌─────────────────┐
 valet ───▶ │  valet-core  │ ──────────────────▶ │ valet-platform  │
 (CLI)      │   (engine)   │                     │  macos | linux  │
            └──────────────┘                     └─────────────────┘
```

- **Process model:** a single background app owns the hotkey, the panel, the
  clipboard watcher and caches. The CLI uses `valet-core` directly for
  `validate`/`run`/`doctor` and does not need the app running.
- **Async runtime:** source runs, cancellation and timeouts are handled in
  `valet-core` on an async runtime; the UI thread never blocks on a plugin.
- **UI toolkit:** Tauri, hosted in `valet-app`; see
  [ADR-0008](decisions/0008-launcher-ui-toolkit.md). The web UI only renders
  launcher state and forwards input; matching, ranking and navigation live in
  `valet-core`.
- **Visual design:** the "Native — core flow" screens of the
  [Valet launcher design canvas](https://claude.ai/code/artifact/01bae888-e8f8-4652-8a52-c62cb8c0f9d6) (root, typing, command results,
  ⌘K actions, drill-down, refresh error; dark and light) and its split-screen
  details pane. The other directions
  on that canvas (Terminal, Brass) are explorations, not targets.

---

## 8. Platform integration (macOS)

| Concern | Approach | Notes |
| --- | --- | --- |
| Global hotkey | Carbon/AppKit hotkey registration | Configurable in `[settings]` and per command |
| Launcher panel | Non-activating floating panel that shows over full-screen apps and on all Spaces | The make-or-break UX piece; prototyped first |
| Focus return | Remember the frontmost app on open, re-activate it on close | Required for paste-into-app flows |
| Clipboard history | Background watcher polling `NSPasteboard.changeCount` (no change notifications exist); stored in SQLite | Skip entries marked `org.nspasteboard.ConcealedType` / `TransientType` (password managers) |
| Auto-paste | Restore focus, then synthesize `cmd+v` | Requires **Accessibility** permission; guided onboarding |
| Browser tabs | The `browser-tabs` plugin: JXA against Chromium's scripting dictionary (Brave, Chrome, Arc, Edge) | Requires **Automation** permission per browser, attributed to Valet (the plugin is its child); browser is a parameter |
| Installed apps | Spotlight query for app bundles, plus scanning the Applications folders as a fallback | Open/focus via `NSWorkspace` |
| Secrets | macOS Keychain | Referenced from config, never stored in it (§11) |

Permissions are requested only when a feature that needs them is first used,
with an explanation of why.

---

## 9. CLI

The `valet` CLI is a first-class interface for humans, scripts and agents.
It works on the configuration directly and does not need the app running. The
main loop is `validate` (errors with `file:line:column` and a hint), `run`
(a command's ranked results, or an action, with `--dry-run`), `doctor` (the
resolved environment) and `list` (introspection). The full command list is
in [`reference/cli.md`](reference/cli.md).

All machine-readable output is stable JSON.

---

## 10. Agent-friendly documentation

A non-functional requirement: **an AI agent must be able to configure, test and
debug Valet for its human without the GUI.** The loop is:

```text
edit config  →  valet validate  →  valet run <cmd> --json  →  valet doctor (if something is missing)
```

Deliverables:

- **JSON Schema** for config, with descriptions and examples on every field.
  It is the single source for editor validation, `valet validate` and the
  generated reference docs.
- **Actionable errors**: every error names the file and line, says what was
  expected, and suggests a fix where possible.
- **`AGENTS.md` in the config folder**, written by `valet init`, so an agent
  that opens `~/.config/valet/` finds instructions next to the files it edits.
- **`valet docs`** and a single-page reference published as **`llms.txt`**.
- **A cookbook** of short, copyable recipes (GitHub, browser tabs, clipboard,
  "run a script on the selected file", …). Agents copy examples better than
  they read prose.
- **Introspection** with `valet list … --json`, so agents never guess names.
- Docs are tested: cookbook examples are validated in CI (§13).

The repository itself is also agent-friendly: [`AGENTS.md`](../AGENTS.md) at
the root explains the workflow (OpenSpec, ADRs, `just` recipes).

---

## 11. Security and trust

- **Config is code.** Commands run executables with the user's privileges.
  This is stated plainly in the docs; Valet only runs what the config names.
- **No shell interpolation.** `exec` is an argument array; template values
  are substituted into single arguments, so a repo named `x; rm -rf ~` stays
  one argument. Running a shell is explicit: `exec = ["sh", "-c", "…"]`.
- **Secrets stay out of the config.** Prefer existing tool auth (e.g.
  `gh`'s). Keychain references in `[env]` are planned, not implemented (see
  Later in §14).
- **Clipboard privacy**: concealed/transient pasteboard entries are never
  stored; history size and retention are configurable; history can be cleared.
- **No network access** by Valet itself, other than what user plugins do.

---

## 12. Engineering process

### 12.1 Spec-driven development with OpenSpec

See [ADR-0002](decisions/0002-use-openspec-for-spec-driven-development.md).

- `openspec/specs/<capability>/spec.md` describes how Valet behaves **today**.
- Every feature or behavior change starts as an OpenSpec change in
  `openspec/changes/<name>/` (proposal, spec deltas, design, tasks), is
  reviewed before code is written, implemented, then archived into the specs.
- The current capabilities are the directories of `openspec/specs/`.
- `openspec validate --all` runs in `just check` and CI.

### 12.2 Architecture decisions with MADR

See [ADR-0001](decisions/0001-use-madr-for-architecture-decisions.md).

- ADRs live in `docs/decisions/NNNN-title-with-dashes.md`, using MADR 4.
- **OpenSpec vs. ADR:** OpenSpec specifies *what the system does*; ADRs record
  *why a technical choice was made* among alternatives. An OpenSpec change's
  `design.md` links to any ADR it creates or relies on.

### 12.3 Documentation layout

```text
docs/
├── design.md          # this document: overview and rationale
├── install.md         # installing Valet.app and the CLI
├── cookbook.md        # copyable recipes, validated by tests
├── cookbook/bin/      # the recipes' plugin scripts
├── reference/         # configuration, items, protocol, environment, CLI, launcher
├── llms.txt           # generated: `valet docs all`
├── decisions/         # ADRs (MADR)
└── notes/             # informal notes and brainstorms; not authoritative
```

Add subdirectories when a category has several documents; don't pre-create empty ones.

### 12.4 Commits

Conventional Commits (`feat(core): …`, `fix(macos): …`), enforced by a
commit-msg hook and in CI, so changelogs can be generated.

---

## 13. Tooling and determinism

See [ADR-0007](decisions/0007-deterministic-tooling.md). Goal: **everything that
can be checked by a machine is, with the same result locally and in CI, from
one command.**

### 13.1 Pinned toolchains

| File | Pins |
| --- | --- |
| `rust-toolchain.toml` | Exact Rust version plus `rustfmt`, `clippy` and `llvm-tools-preview` (managed by rustup) |
| `mise.toml` | Every other dev CLI below, with explicit backends; mise does not manage Rust. Node runs the OpenSpec CLI and the frontend tests |
| `Cargo.lock` | Committed; cargo commands in `just` recipes run with `--locked` |

### 13.2 Checks

| Concern | Tool | Notes |
| --- | --- | --- |
| Rust formatting | `rustfmt` (`rustfmt.toml`) | `cargo fmt --check` |
| Rust lints | `clippy` | Lints configured once in `[workspace.lints]`; warnings are errors in CI |
| Tests | `cargo-nextest` | Faster, isolated test runner; doc tests via `cargo test --doc` |
| Frontend tests | `node --test` | DOM-free frontend logic against engine-generated views ([ADR-0015](decisions/0015-test-frontend-logic-with-node.md)) |
| Coverage | `cargo-llvm-cov` | Reported in CI; threshold decided later |
| Dependency policy | `cargo-deny` | Licenses, security advisories, banned/duplicate crates, allowed sources |
| Unused dependencies | `cargo-machete` | Keeps the dependency tree clean |
| TOML formatting | `taplo` | `Cargo.toml`, `valet.toml` examples, configs |
| Spelling | `typos` | Code, docs and comments |
| Markdown lint/format | `rumdl` | Native binary; no Node needed for linting. Line length (MD013) is not enforced |
| Doc links | `lychee` | Local links and anchors only, offline |
| Shell scripts | `shellcheck` + `shfmt` | Plugin examples and cookbook recipes are shell scripts |
| CI workflows | `actionlint` | GitHub Actions workflow files |
| Whitespace/encoding | `editorconfig-checker` | Enforces `.editorconfig` across all files |
| Specs | `openspec validate --all --strict` | Specs and changes are well formed |
| Commit messages | `committed` | commit-msg hook and CI |
| Architecture | `scripts/check-core-deps.sh` | `valet-core` must not depend on platform crates |

### 13.3 One entry point

A `justfile` is the single interface for humans, agents and CI:

| Recipe | Does |
| --- | --- |
| `just setup` | Same as `./scripts/setup.sh`: Rust toolchain, mise tools, advisory database, git hooks |
| `just fmt` | Apply all formatters (Rust, TOML, Markdown, shell) |
| `just fmt-check` | Check formatting without changing files |
| `just lint` | clippy, deny, machete, core-deps check, typos, rumdl, shellcheck, actionlint, editorconfig |
| `just test` | nextest, doc tests and frontend tests |
| `just docs` | lychee + `openspec validate --all --strict` |
| `just check` | `fmt-check` + `lint` + `test` + `docs`; runs offline |
| `just ci` | Refresh advisory database, `check`, commit messages since the base, coverage |

`./scripts/just <recipe>` runs the pinned `just` through mise for shells where
mise is not activated. Setup, recipes and hooks read only the project's
`mise.toml`, never global mise or asdf configs.

Git hooks (via `lefthook`) run a fast subset on commit (`fmt-check`, `typos`,
`committed`) and `just check` on push. CI (GitHub Actions) runs `just ci`
on macOS, with a Linux job for `valet-core`/`valet-cli` to keep the
portability promise honest.

### 13.4 Dependency hygiene

- Prefer the standard library and small, well-maintained crates.
- New dependencies require a reason in the PR (or the OpenSpec change's design).
- `cargo-deny` enforces the license allowlist and advisory checks.

---

## 14. Roadmap

Each item is planned as an **OpenSpec change** (`openspec/changes/<name>`).
The order is chosen to prove the riskiest parts (window UX, protocol) first.

**Status (2026-12-14):** Milestones 0–3 are implemented; each change is
archived under `openspec/changes/archive/`. Additions along the way:
`root-apps` (apps in root search) and `builtin-paste` (split out of
`builtin-clipboard`). In `builtin-core-actions`, "shell run" is an `exec`
action and "notify" is the `notify` directive (plugin protocol), so neither
needed a built-in. The schema-generated reference became `valet docs
builtins` (generated from the catalog) plus `valet schema`.

Distribution (`macos-distribution`, ADR-0012): `just bundle` builds
`Valet.app` (`com.plarea.valet`) with the CLI inside; `scripts/release.sh`
and the Release workflow build signed, notarized universal releases and the
Homebrew cask ([`install.md`](install.md)). The app reports its permissions
in `status.json`, which `valet setup` and `valet doctor` read; launch at
login is a setting. Releases need the maintainer's Developer ID certificate
and notarization key, which do not exist yet. Verified only by
tests and fakes, not by hand: pasting into another app, listing and
controlling a running browser's tabs, clipboard recording in the running
app, and the launcher's new rows and default keys.

### Milestone 0: foundation

1. **`bootstrap-workspace`**: Cargo workspace skeleton, `rust-toolchain.toml`,
   `mise.toml`, `justfile`, lints, `cargo-deny`, `typos`, `taplo`, markdown
   lint, lefthook, CI. Done when `just check` passes on an empty workspace.
2. ~~`spike-launcher-window`~~: not needed. Tauri was chosen directly
   ([ADR-0008](decisions/0008-launcher-ui-toolkit.md)); the spike's window and
   focus checks are acceptance criteria of `launcher-ui`.

### Milestone 1: core engine (headless)

3. **`core-item-model`**: item types, JSON (de)serialization, validation.
4. **`plugin-protocol`**: exec sources/actions, streaming, timeouts,
   cancellation, process groups, directives.
5. **`configuration`**: TOML loading, `commands/` merging, JSON Schema,
   templating into argv, `valet validate`.
6. **`environment-resolution`**: login-shell capture, defaults, `[env]`,
   `valet doctor`.
7. **`engine-and-ranking`**: fuzzy matching, frecency store, navigation stack,
   stale-while-revalidate cache, `valet run`, `valet list`.

### Milestone 2: the launcher (macOS)

8. **`launcher-ui`**: the Tauri app implementing the
   [design canvas](https://claude.ai/code/artifact/01bae888-e8f8-4652-8a52-c62cb8c0f9d6)'s Native core flow: panel, results list with
   match highlighting, action palette, modifiers, drill-down breadcrumbs,
   error banner with cached results, status bar, hot reload. Also adds the web
   frontend's tooling to `just check` (ADR-0007).
9. **`builtin-apps`**: installed apps source; open/focus/reveal/quit actions.
10. **`builtin-clipboard`**: watcher daemon, SQLite history, set/paste/pin/delete,
    concealed-type filtering, Accessibility onboarding.
11. **`builtin-core-actions`**: open URL, copy, paste, reveal, shell run, notify.

### Milestone 3: integrations and docs

12. **`builtin-browser-tabs`**: Chromium tabs source, focus/close actions
    (later retired for the `browser-tabs` plugin, ADR-0013).
13. **`agent-docs`**: `AGENTS.md` template, `valet init`, `valet docs`,
    `llms.txt`, generated reference from the schema.
14. **`cookbook`**: GitHub repos/PRs, clone URLs, and other recipes, all
    validated in CI.

Since then: root search ordered by use, quicklinks (web searches), `valet
source`, the `reload` directive, and the details pane with previews.

### Later

- Multi-select UI.
- TypeScript and/or Lua SDK packages.
- A calculator query source (web searches are quicklinks).
- Keychain references for secrets in `[env]`.
- Linux platform implementation.

---

## 15. Open questions

| Question | Where it gets decided |
| --- | --- |
| ~~Web frontend toolchain for the Tauri UI~~ | Decided: [ADR-0011](decisions/0011-launcher-frontend-toolchain.md) |
| ~~Directive vocabulary and exact protocol error semantics~~ | Decided: `plugin-protocol` spec and [`reference/protocol.md`](reference/protocol.md) |
| Should sources stream live updates while the panel is open (e.g. tabs changing)? | Open. A source runs when its list opens; the `reload` directive and ⌘R run it again |
| TypeScript vs. Lua for the optional SDK (or both) | Later ADR |
| Coverage threshold | Open; coverage is reported in CI without a threshold |
