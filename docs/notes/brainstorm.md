# A Programmable, Pipeline-Based Launcher

Yes—this idea fits **very well**. Most launcher workflows reduce to the same interaction:

> **Produce items → narrow them down → do something with the selected item.**

The strongest version of this idea is not merely “a free Raycast,” but:

> **A local-first, programmable launcher where every workflow is a composable pipeline of typed objects.**

Think **Raycast meets `fzf`**, with Raycast-style actions and previews.

## The Core Abstraction

Avoid passing plain strings between stages, as Unix pipes do. Strings lose important context, forcing later stages to parse titles or reconstruct IDs.

Instead, pass structured items:

```ts
type Item = {
  id: string;
  title: string;
  subtitle?: string;
  keywords?: string[];
  preview?: Preview;
  data: unknown; // Original source-specific object
};
```

Then define three main building blocks:

- **Source**: produces a collection or asynchronous stream of items.
- **Transform/filter**: searches, filters, sorts, enriches, or maps items.
- **Action**: consumes an item and performs an operation.

The initial examples become:

```text
clipboard.history | fuzzy-search | clipboard.set
brave.tabs        | fuzzy-search | brave.focus-tab
github.repos(org) | fuzzy-search | browser.open
installed-apps    | fuzzy-search | app.activate
```

The important detail is that selecting a clipboard item titled `"Some text"` still carries its original clipboard representations, and selecting a browser tab still carries its window/tab identifiers.

## Search and Selection Are UI Concerns

Internally, the engine can use pipelines, but interactively these are not quite one-shot terminal pipelines:

1. The source starts loading.
2. Results arrive incrementally.
3. Typing updates the search stage.
4. The highlighted item can show a preview.
5. Enter runs the default action.
6. An action palette exposes alternate actions.

Keep the **pipeline definition** separate from **launcher state**:

```text
Pipeline: source → transformations → available actions
UI state: query → matching results → selection → chosen action
```

That separation makes the engine reusable from a CLI, tests, or other interfaces.

## Where This Design Gets Especially Powerful

An item can lead into another pipeline instead of immediately performing an action.

For GitHub repositories:

```text
github.repos("plarea")
  → fuzzy-search
  → selected repository
      ├─ Open repository
      ├─ Copy SSH clone URI
      ├─ Copy HTTPS clone URI
      ├─ Search pull requests → open selected PR
      ├─ Search issues → open selected issue
      └─ Search actions/workflows
```

“Search pull requests” effectively pushes a new pipeline onto a navigation stack:

```text
github.pull-requests(selectedRepo) | fuzzy-search | browser.open
```

That provides hierarchical navigation without every source needing a custom UI.

## Configuration as Code

Use real code for pipeline definitions and a simple plain-text format for application settings:

```text
~/.config/valet/
├── config.toml          # Hotkeys, theme, enabled modules
└── pipelines/
    ├── clipboard.ts
    ├── brave.ts
    └── github.ts
```

An illustrative pipeline API could look like:

```ts
export default definePipeline({
  id: "github-repos",
  source: github.repos({ org: "plarea" }),
  search: fuzzy(["name", "description"]),

  actions: {
    open: ({ data }) => browser.open(data.url),
    copySsh: ({ data }) => clipboard.set(data.sshUrl),

    pullRequests: ({ data, navigation }) =>
      navigation.push(
        githubPullRequests({ repo: data.fullName })
      ),
  },
});
```

Then the entire configuration is:

- Version-controlled
- Inspectable
- Diffable
- Easy to share
- Capable of escaping the limitations of a declarative DSL

Avoid inventing a large custom pipeline language initially. A small SDK in an existing language provides conditionals, API calls, caching, and reusable functions for free.

## Design Properties Worth Establishing Early

### 1. Sources Should Be Asynchronous

GitHub requests, filesystem indexing, and browser-tab discovery have very different latencies. Support:

- Incremental results
- Cancellation when the query changes or the launcher closes
- Stale-while-revalidate caching
- Per-source loading and error states

### 2. Search Should Not Destroy the Original Item

Ranking and filtering should wrap or annotate items, not reduce them to display text. Local fuzzy search can be the default, while sources such as GitHub can optionally implement remote search.

### 3. Actions Should Be Reusable

A small action library goes a long way:

```text
clipboard.set
clipboard.paste
browser.open
browser.focus-tab
app.activate
app.open
filesystem.reveal
shell.run
navigation.push
```

Custom sources immediately become useful when they can use these actions.

### 4. Stable Identity Matters

Every item needs a stable source-specific ID. This handles duplicate titles, changing results, selection retention, caching, and actions correctly.

### 5. Extensions Need Clear Trust Boundaries

Configuration-as-code means extensions execute code. That is reasonable, but make it explicit. Keep credentials in the macOS Keychain rather than pipeline files, and invoke external programs with argument arrays instead of interpolated shell commands.

## How the Initial Examples Map to the Model

| Source | Item data | Default action | Useful alternate actions |
| --- | --- | --- | --- |
| Clipboard history | Text, rich text, image, timestamp | Copy to current clipboard | Paste directly, delete entry, pin |
| Brave tabs | Browser/window/tab IDs, URL | Focus tab | Copy URL, close tab, open in new window |
| GitHub repos | Repository metadata | Open repository | Copy clone URI, browse PRs/issues |
| Installed apps | Bundle ID and path | Open or activate | Reveal, quit, copy bundle ID |

These are a good validation set because they exercise four different integration styles: local storage, browser automation, remote APIs, and macOS application management.

## Main Risks

- **Over-generalizing too early:** Keep the common item protocol small. Let sources expose custom previews and actions when the generic list is insufficient.
- **Becoming only a thin wrapper:** The differentiator should be composition: selected items can feed new sources, actions can be shared, and workflows remain inspectable code.
- **Building a plugin ecosystem before proving the interaction:** Initially, a few modules using the same public interfaces are enough.
- **Native macOS complexity:** Global hotkeys, accessibility permissions, application activation, clipboard storage, and browser-tab focusing require platform work independent of the pipeline engine.

## Recommended First Milestone

Build:

1. Global hotkey and keyboard-driven result window.
2. Async source interface, fuzzy search, preview, and action palette.
3. Installed-apps source.
4. Clipboard-history source.
5. Reusable open/copy/activate actions.
6. One user-defined pipeline loaded from a local code file.

Then add Brave tabs and GitHub once the core interaction feels good.

A useful success test would be:

> Can someone add a useful new source in roughly 20–40 lines of understandable code without modifying the launcher?

If yes, the abstraction is working. Overall, this is a cohesive design—not just a collection of launcher features—and the pipeline model is the compelling part.
