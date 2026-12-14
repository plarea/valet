// A stand-in for Tauri in a browser: serves the six "Native — core flow"
// screens of the design canvas as engine views, so the frontend can be
// checked without the app (launcher-ui design D5). Open ui/dev.html over
// HTTP; `?screen=error&theme=light` picks a screen and theme.

const commands = [
  ["Clipboard history", "builtin:clipboard", null, ["⌘", "⇧", "V"], [0, 1]],
  ["Plarea repos", "plarea-repos", "gh", [], []],
  ["Brave tabs", "builtin:browser-tabs", "tab", ["⌥", "T"], []],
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
