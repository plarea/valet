// A stand-in for Tauri in a browser: serves the "Native — core flow" and
// "Split pane" screens of the design canvas as engine views, so the frontend
// can be checked without the app (launcher-ui design D5). Open ui/dev.html
// over HTTP; `?screen=error&theme=light` picks a screen and theme.

const commands = [
  ["Clipboard history", "builtin:clipboard", null, ["⌘", "⇧", "V"], [0, 1]],
  ["Plarea repos", "plarea-repos", "gh", [], []],
  ["Brave tabs", "browser-tabs", "tab", ["⌥", "T"], []],
  ["Reload environment", "builtin:reload-environment", null, [], []],
  ["Calculator", "qalc", "=", [], []],
];

const commandRow = ([title, subtitle, keyword, keys, positions]) => ({
  id: title,
  title,
  subtitle,
  positions,
  keyword,
  keys,
  icon: null,
});

const repo = (title, subtitle, positions = []) => ({
  id: `https://github.com/plarea/${title}`,
  title,
  subtitle,
  positions,
  keyword: null,
  keys: [],
  icon: { symbol: "repo" },
});

const repoActions = [
  { index: 0, name: "Open in browser", keys: ["↵"], push: false, positions: [] },
  { index: 1, name: "Copy SSH clone URL", keys: ["⌘", "C"], push: false, positions: [] },
  { index: 2, name: "Pull requests", keys: ["⌘", "P"], push: true, positions: [] },
];

const results = [
  repo("valet", "A plain-text launcher for macOS", [0, 1, 2]),
  repo("valet-cookbook", "Example commands and plugins", [0, 1, 2]),
  repo("eval-harness", "Benchmarks for the ranking model", [1, 2, 3]),
  repo("intervals", "Interval trees in Rust", [5, 6, 7]),
];

const base = {
  crumbs: [],
  query: "",
  placeholder: "Search commands and apps…",
  escape: "esc",
  sections: [],
  selected: 0,
  matched: 0,
  total: 0,
  state: { kind: "idle" },
  busy: false,
  status: [],
  primary: null,
  actions: [],
  palette: null,
  banner: null,
  notice: null,
  preview: null,
  can_preview: false,
};

// ----- split pane (preview-pane spec) -----------------------------------------

/** A stand-in screenshot for the image preview (the app serves real files). */
const SHOT = `data:image/svg+xml,${encodeURIComponent(
  `<svg xmlns="http://www.w3.org/2000/svg" width="336" height="210" viewBox="0 0 336 210">
<rect width="336" height="210" fill="#eceef2"/><rect width="336" height="16" fill="#d6d9df"/>
<circle cx="9" cy="8" r="3" fill="#b7bcc5"/><circle cx="19" cy="8" r="3" fill="#b7bcc5"/><circle cx="29" cy="8" r="3" fill="#b7bcc5"/>
<rect y="16" width="72" height="194" fill="#e0e3e8"/>
<rect x="8" y="26" width="45" height="6" rx="3" fill="#c6cad2"/><rect x="8" y="38" width="34" height="6" rx="3" fill="#c6cad2"/><rect x="8" y="50" width="39" height="6" rx="3" fill="#c6cad2"/>
<rect x="86" y="30" width="106" height="10" rx="3" fill="#b9bec7"/><rect x="86" y="48" width="212" height="6" rx="3" fill="#d2d6dc"/>
<rect x="86" y="62" width="193" height="6" rx="3" fill="#d2d6dc"/><rect x="86" y="76" width="236" height="120" rx="4" fill="#d9dce2"/></svg>`,
)}`;

/** @param {[string, string, string | null, string]} row */
const splitRow = ([symbol, title, subtitle, id]) => ({
  id: id ?? title,
  title,
  subtitle,
  positions: [],
  keyword: null,
  keys: [],
  icon: { symbol },
});

const clips = [
  ["file", '[[command]]  id = "clipboard"  name = "Clipboard history"', "2 min ago"],
  ["globe", "https://github.com/plarea/valet/pull/48", "14 min ago"],
  ["file", "Image · 1440 × 900", "1 h ago"],
  ["file", "cargo nextest run --workspace", "3 h ago"],
  ["file", "Preview pane should not shift the list on selection change", "5 h ago"],
  ["file", "gh pr checkout 48", "6 h ago"],
  ["globe", "git@github.com:plarea/valet.git", "7 h ago"],
].map(splitRow);

const splitRepos = [
  ["valet", "Keyboard launcher with plain-text config"],
  ["valet-cookbook", "Recipes for Valet sources and actions"],
  ["eval-harness", "Model evaluation scripts"],
  ["intervals", "Scheduling utilities"],
  ["plarea.dev", "Company site"],
  ["design-notes", "Working notes and sketches"],
  ["dotfiles", "Shell and editor config"],
].map(([title, subtitle]) => splitRow(["repo", title, subtitle]));

const tabRows = [
  ["Pull request #48 · plarea/valet", "github.com"],
  ["Command in std::process - Rust", "doc.rust-lang.org"],
  ["NSPasteboard | Apple Developer Documentation", "developer.apple.com"],
  ["OpenSpec", "github.com"],
  ["Markdown Architectural Decision Records", "adr.github.io"],
  ["mise-en-place", "mise.jdx.dev"],
  ["cargo-nextest", "nexte.st"],
].map(([title, subtitle]) => splitRow(["globe", title, subtitle]));

const meta = (pairs) => pairs.map(([label, value]) => ({ label, value }));

const inSplitRepos = (selected, preview) => ({
  crumbs: ["Plarea repos"],
  placeholder: "Search Plarea repos",
  sections: [{ label: "Repositories", dimmed: false, rows: splitRepos }],
  selected,
  matched: 7,
  total: 37,
  state: { kind: "ready", cached_at: null },
  status: [
    { key: null, text: "Plarea repos" },
    { key: null, text: "37 items" },
  ],
  primary: "Open in browser",
  actions: repoActions,
  preview,
  can_preview: true,
});

const README = [
  "<h2>valet</h2>",
  "<p>A free, keyboard-driven launcher whose configuration lives entirely in plain text. Every workflow is a small pipeline: a source produces items, you search them, and an action does something with the selection.</p>",
  "<h3>Quick start</h3>",
  "<pre><code>valet init\nvalet validate\nvalet run clipboard --json\n</code></pre>",
].join("\n");

const SPLIT_SCREENS = {
  splitImage: {
    crumbs: ["Clipboard history"],
    placeholder: "Search Clipboard history",
    sections: [{ label: "Today", dimmed: false, rows: clips }],
    selected: 2,
    matched: 7,
    total: 128,
    state: { kind: "ready", cached_at: null },
    status: [
      { key: null, text: "Clipboard history" },
      { key: null, text: "128 items" },
    ],
    primary: "Copy",
    actions: [{ index: 0, name: "Copy", keys: ["↵"], push: false, positions: [] }],
    preview: {
      kind: "ready",
      header: null,
      body: { kind: "image", url: SHOT },
      meta: meta([
        ["Source", "Screenshot"],
        ["Dimensions", "1440 × 900"],
        ["Size", "412 KB"],
        ["Copied", "An hour ago"],
      ]),
    },
    can_preview: true,
  },
  splitMarkdown: inSplitRepos(0, {
    kind: "ready",
    header: null,
    body: { kind: "markdown", html: README },
    meta: meta([
      ["Repository", "plarea/valet"],
      ["Branch", "main"],
      ["Language", "Rust"],
    ]),
  }),
  splitTab: {
    crumbs: ["Brave tabs"],
    placeholder: "Search Brave tabs",
    sections: [{ label: "Window 1", dimmed: false, rows: tabRows }],
    selected: 2,
    matched: 7,
    total: 12,
    state: { kind: "ready", cached_at: null },
    status: [
      { key: null, text: "Brave tabs" },
      { key: null, text: "12 items" },
    ],
    primary: "Focus tab",
    actions: [{ index: 0, name: "Focus tab", keys: ["↵"], push: false, positions: [] }],
    preview: {
      kind: "ready",
      header: {
        title: "NSPasteboard | Apple Developer Documentation",
        url: "https://developer.apple.com/documentation/appkit/nspasteboard",
        icon: { symbol: "globe" },
      },
      body: null,
      meta: meta([
        ["Browser", "Brave"],
        ["Window", "Window 1"],
        ["Tab", "3 of 12"],
      ]),
    },
    can_preview: true,
  },
  splitLoading: inSplitRepos(1, { kind: "loading", program: "readme-preview" }),
  splitEmpty: inSplitRepos(3, {
    kind: "empty",
    message: "intervals doesn’t have a README.",
    meta: meta([["Repository", "plarea/intervals"]]),
  }),
  splitError: inSplitRepos(2, {
    kind: "failed",
    title: "Preview failed",
    message: "readme-preview exited with status 1.",
    detail: "gh: Not Found (HTTP 404)",
    log: "gh: Not Found (HTTP 404)\n",
    meta: meta([["Repository", "plarea/eval-harness"]]),
  }),
};

const inRepos = {
  crumbs: ["Plarea repos"],
  query: "val",
  placeholder: "Search Plarea repos",
  sections: [{ label: "Results", dimmed: false, rows: results }],
  matched: 4,
  total: 37,
  state: { kind: "refreshing", cached_at: 0 },
  busy: true,
  status: [
    { key: null, text: "Plarea repos" },
    { key: null, text: "4 of 37" },
    { key: null, text: "Refreshing…" },
  ],
  primary: "Open in browser",
  actions: repoActions,
};

const SCREENS = {
  root: {
    sections: [{ label: "Commands", dimmed: false, rows: commands.map((c) => commandRow([...c.slice(0, 4), []])) }],
    status: [
      { key: null, text: "valet.toml" },
      { key: null, text: "5 commands" },
    ],
    primary: "Open command",
  },
  typing: {
    query: "cl",
    sections: [
      { label: "Commands", dimmed: false, rows: [commandRow(commands[0])] },
      {
        label: "Applications",
        dimmed: false,
        rows: [
          {
            id: "clock",
            title: "Clock",
            subtitle: "/System/Applications",
            positions: [0, 1],
            keyword: null,
            keys: [],
            icon: { symbol: "clock" },
          },
          {
            id: "calc",
            title: "Calculator",
            subtitle: "/System/Applications",
            positions: [0, 2],
            keyword: null,
            keys: [],
            icon: { app: "com.apple.calculator" },
          },
        ],
      },
    ],
    status: [{ key: "⇥", text: "Search in Clipboard history" }],
    primary: "Open command",
  },
  results: inRepos,
  actions: {
    ...inRepos,
    palette: { query: "", selected: 0, actions: repoActions },
  },
  pullRequests: {
    crumbs: ["Plarea repos", "valet", "Pull requests"],
    placeholder: "Filter pull requests",
    escape: "esc back",
    sections: [
      {
        label: "Open",
        dimmed: false,
        rows: [
          {
            id: "48",
            title: "#48 Stream source results",
            subtitle: "ada · 2 h ago",
            positions: [],
            keyword: null,
            keys: [],
            icon: { symbol: "pr" },
          },
          {
            id: "47",
            title: "#47 Return focus on hide",
            subtitle: "lin · yesterday",
            positions: [],
            keyword: null,
            keys: [],
            icon: { symbol: "pr" },
          },
        ],
      },
    ],
    state: { kind: "streaming" },
    busy: true,
    status: [
      { key: "esc", text: "Back to valet" },
      { key: null, text: "Loading…" },
    ],
    primary: "Open in browser",
    actions: repoActions.slice(0, 2),
  },
  error: {
    ...inRepos,
    query: "",
    sections: [{ label: "Cached results", dimmed: true, rows: results.map((row) => ({ ...row, positions: [] })) }],
    selected: null,
    state: { kind: "failed" },
    busy: false,
    banner: {
      title: "Couldn’t refresh Plarea repos",
      message: "plarea-repos exited with status 1. Showing results cached 2 h ago.",
      detail: "To get started with GitHub CLI, please run:  gh auth login",
      log: "To get started with GitHub CLI, please run:  gh auth login\n",
    },
    status: [
      { key: null, text: "Plarea repos" },
      { key: null, text: "37 cached" },
      { key: null, text: "Refresh failed" },
    ],
  },
  ...SPLIT_SCREENS,
};

const params = new URLSearchParams(location.search);
let screen = params.get("screen") ?? "root";
const listeners = [];
const current = () => ({ ...base, ...SCREENS[screen] });

window.__TAURI__ = {
  core: {
    invoke: async (command, args) => {
      if (command === "view") return current();
      console.info("input", args?.input);
      return null;
    },
  },
  event: {
    listen: async (name, callback) => {
      if (name === "view") listeners.push(callback);
      return () => {};
    },
  },
};

function show(name) {
  screen = name;
  for (const callback of listeners) callback({ payload: current() });
  for (const button of document.querySelectorAll("[data-screen]"))
    button.classList.toggle("on", button.dataset.screen === name);
}

/** Copies the light (or dark) palette onto `:root[data-theme]` so the preview can switch themes. */
function setTheme(theme) {
  document.documentElement.dataset.desk = theme;
  document.documentElement.dataset.theme = theme;
  if (document.getElementById("dev-theme")) return;
  const sheet = [...document.styleSheets].find((s) => s.href?.endsWith("styles.css"));
  const rules = [...(sheet?.cssRules ?? [])];
  const dark = rules.find((r) => r instanceof CSSStyleRule && r.selectorText === ":root");
  const light = rules.find((r) => r instanceof CSSMediaRule && r.conditionText.includes("light"))?.cssRules[0];
  const style = document.createElement("style");
  style.id = "dev-theme";
  style.textContent = [
    `:root[data-theme="dark"] { ${dark?.style.cssText ?? ""} color-scheme: dark; }`,
    `:root[data-theme="light"] { ${light?.style.cssText ?? ""} color-scheme: light; }`,
  ].join("\n");
  document.head.append(style);
}

window.addEventListener("DOMContentLoaded", () => {
  const controls = document.createElement("div");
  controls.className = "dev-controls";
  for (const name of Object.keys(SCREENS)) {
    const button = document.createElement("button");
    button.textContent = name;
    button.dataset.screen = name;
    button.addEventListener("click", () => show(name));
    controls.append(button);
  }
  for (const theme of ["dark", "light"]) {
    const button = document.createElement("button");
    button.textContent = theme;
    button.addEventListener("click", () => setTheme(theme));
    controls.append(button);
  }
  document.documentElement.append(controls);
  setTheme(params.get("theme") ?? "dark");
  show(screen);
});
