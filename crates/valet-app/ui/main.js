// The launcher panel. It renders the engine's view snapshots and forwards
// input to the engine; all searching, ranking and navigation happen in Rust
// (docs/design.md §7, launcher-ui design D1–D2).

import { rowIcon, svgIcon } from "./icons.js";
import { chord, symbols } from "./keys.js";

/**
 * @typedef {{key: string | null, text: string}} StatusPart
 * @typedef {{id: string, title: string, subtitle: string | null, positions: number[], keyword: string | null, keys: string[], icon: Record<string, string> | null}} Row
 * @typedef {{label: string, dimmed: boolean, rows: Row[]}} Section
 * @typedef {{index: number, name: string, keys: string[], push: boolean, positions: number[]}} PaletteAction
 * @typedef {{query: string, selected: number, actions: PaletteAction[]}} PaletteView
 * @typedef {{title: string, message: string, detail: string | null, log: string}} Banner
 * @typedef {{label: string, value: string}} Meta
 * @typedef {{kind: "markdown", html: string} | {kind: "text", text: string} | {kind: "image", url: string}} PreviewBody
 * @typedef {{title: string, url: string, icon: Record<string, string> | null}} PreviewHeader
 * @typedef {{kind: "ready", header: PreviewHeader | null, body: PreviewBody | null, meta: Meta[]}
 *   | {kind: "loading", program: string}
 *   | {kind: "empty", message: string | null, meta: Meta[]}
 *   | ({kind: "failed"} & Banner)} PreviewPane
 * @typedef {{kind: "info" | "error", message: string}} Notice
 * @typedef {{
 *   crumbs: string[], query: string, placeholder: string, escape: string,
 *   sections: Section[], selected: number | null, matched: number, total: number,
 *   state: {kind: string}, busy: boolean, status: StatusPart[], primary: string | null,
 *   actions: PaletteAction[], palette: PaletteView | null, banner: Banner | null,
 *   notice: Notice | null, preview: PreviewPane | null, can_preview: boolean
 * }} View
 */

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const TEMPLATE = `
<div class="panel">
  <div class="search">
    <span class="magnifier"></span>
    <div class="crumbs"></div>
    <input class="query" autocomplete="off" autocorrect="off" spellcheck="false" />
    <kbd class="escape">esc</kbd>
  </div>
  <div class="divider"><div class="activity"></div></div>
  <div class="main">
  <div class="body">
    <div class="banner" hidden>
      <span class="banner-icon"></span>
      <div class="banner-text">
        <div class="banner-title"></div>
        <div class="banner-message"></div>
        <code class="banner-detail"></code>
        <div class="banner-buttons">
          <button type="button" class="retry">Retry <kbd>⌘R</kbd></button>
          <button type="button" class="open-log">Open log</button>
        </div>
      </div>
    </div>
    <div class="sections"></div>
    <div class="empty" hidden>No results</div>
  </div>
  <section class="pane" aria-label="Preview" hidden></section>
  </div>
  <div class="notice" hidden></div>
  <footer>
    <div class="status"></div>
    <div class="footer-buttons">
      <button type="button" class="primary"></button>
      <span class="footer-divider"></span>
      <button type="button" class="toggle-preview" hidden>Preview <kbd>⌘</kbd><kbd>Y</kbd></button>
      <button type="button" class="actions">Actions <kbd>⌘</kbd><kbd>K</kbd></button>
    </div>
  </footer>
  <div class="palette" hidden>
    <div class="palette-header">Actions</div>
    <div class="palette-rows"></div>
    <div class="palette-divider"></div>
    <input class="palette-query" placeholder="Search actions…" autocomplete="off" spellcheck="false" />
  </div>
</div>`;

document.body.innerHTML = TEMPLATE;

/** @param {string} selector */
const $ = (selector) => /** @type {HTMLElement} */ (document.querySelector(selector));

const ui = {
  crumbs: $(".crumbs"),
  query: /** @type {HTMLInputElement} */ ($(".query")),
  escape: $(".escape"),
  activity: $(".activity"),
  panel: $(".panel"),
  body: $(".body"),
  pane: $(".pane"),
  togglePreview: $(".toggle-preview"),
  banner: $(".banner"),
  bannerTitle: $(".banner-title"),
  bannerMessage: $(".banner-message"),
  bannerDetail: $(".banner-detail"),
  sections: $(".sections"),
  empty: $(".empty"),
  notice: $(".notice"),
  status: $(".status"),
  primary: $(".primary"),
  actions: $(".actions"),
  palette: $(".palette"),
  paletteRows: $(".palette-rows"),
  paletteQuery: /** @type {HTMLInputElement} */ ($(".palette-query")),
};

$(".magnifier").append(svgIcon("search", 20));
$(".banner-icon").append(svgIcon("warning", 18));

/** @type {View | null} */
let view = null;
/** Queries sent and not yet answered; while any are, the field keeps what the user typed. */
let pending = 0;

/**
 * Sends one input to the engine.
 * @param {Record<string, unknown>} input
 */
async function send(input) {
  try {
    await invoke("input", { input });
  } catch (error) {
    console.error("input failed", input, error);
  }
}

/** @param {string} text */
async function sendQuery(text) {
  pending += 1;
  try {
    await send({ type: "query", text });
  } finally {
    pending -= 1;
  }
}

// ----- rendering -------------------------------------------------------------

/**
 * An element with a class and optional text.
 * @param {string} tag
 * @param {string} className
 * @param {string} [text]
 */
function el(tag, className, text) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/**
 * `text` with the characters at `positions` (char indices) in bold.
 * @param {string} text
 * @param {number[]} positions
 */
function highlighted(text, positions) {
  const span = el("span", "title");
  const hits = new Set(positions);
  let run = "";
  let bold = false;
  const flush = () => {
    if (!run) return;
    span.append(bold ? el("b", "", run) : document.createTextNode(run));
    run = "";
  };
  [...text].forEach((char, index) => {
    const hit = hits.has(index);
    if (hit !== bold) {
      flush();
      bold = hit;
    }
    run += char;
  });
  flush();
  return span;
}

/** @param {string[]} keys */
function keyCaps(keys) {
  const caps = el("span", "keys");
  for (const key of keys) caps.append(el("kbd", "", key));
  return caps;
}

/** @param {View} v */
function renderSearch(v) {
  ui.crumbs.replaceChildren();
  v.crumbs.forEach((crumb, index) => {
    if (index > 0) {
      const chevron = el("span", "crumb-chevron");
      chevron.append(svgIcon("chevron", 12));
      ui.crumbs.append(chevron);
    }
    ui.crumbs.append(el("span", "crumb", crumb));
  });
  ui.query.placeholder = v.placeholder;
  if (pending === 0 && ui.query.value !== v.query) ui.query.value = v.query;
  ui.escape.textContent = v.escape;
  ui.activity.classList.toggle("running", v.busy);
}

/** @param {View} v */
function renderBanner(v) {
  ui.banner.hidden = !v.banner;
  if (!v.banner) return;
  ui.bannerTitle.textContent = v.banner.title;
  ui.bannerMessage.textContent = v.banner.message;
  ui.bannerDetail.textContent = v.banner.detail ?? "";
  ui.bannerDetail.hidden = !v.banner.detail;
}

/** @param {View} v */
function renderSections(v) {
  ui.sections.replaceChildren();
  let index = 0;
  for (const section of v.sections) {
    const group = el("div", section.dimmed ? "section dimmed" : "section");
    group.append(el("div", "section-label", section.label));
    for (const row of section.rows) {
      group.append(renderRow(row, index, index === v.selected));
      index += 1;
    }
    ui.sections.append(group);
  }
  ui.empty.hidden = index > 0 || v.busy || Boolean(v.banner);
  ui.sections.querySelector(".row.selected")?.scrollIntoView({ block: "nearest" });
}

/**
 * @param {Row} row
 * @param {number} index
 * @param {boolean} selected
 */
function renderRow(row, index, selected) {
  const node = el("div", selected ? "row selected" : "row");
  node.dataset.index = String(index);
  const icon = el("span", "icon");
  icon.append(rowIcon(row));
  const text = el("span", "text");
  text.append(highlighted(row.title, row.positions), el("span", "subtitle", row.subtitle ?? ""));
  node.append(icon, text);
  if (row.keyword) node.append(el("span", "pill", row.keyword));
  if (row.keys.length) node.append(keyCaps(row.keys));
  return node;
}

/** @param {View} v */
function renderFooter(v) {
  ui.status.replaceChildren();
  v.status.forEach((part, index) => {
    if (index > 0) ui.status.append(el("span", "dot", "·"));
    if (part.key) ui.status.append(el("kbd", "", part.key));
    ui.status.append(el("span", "", part.text));
  });
  ui.primary.hidden = !v.primary;
  ui.primary.replaceChildren(document.createTextNode(v.primary ?? ""), el("kbd", "", "↵"));
  ui.togglePreview.hidden = !v.can_preview;
  ui.togglePreview.classList.toggle("on", Boolean(v.preview));
  ui.actions.classList.toggle("on", Boolean(v.palette));
  ui.actions.disabled = v.actions.length === 0;
  ui.notice.hidden = !v.notice;
  if (v.notice) {
    ui.notice.textContent = v.notice.message;
    ui.notice.className = `notice ${v.notice.kind}`;
  }
}

/**
 * Details rows under a divider.
 * @param {Meta[]} meta
 */
function renderMeta(meta) {
  const list = el("dl", "meta");
  for (const { label, value } of meta) {
    const row = el("div", "meta-row");
    row.append(el("dt", "", label), el("dd", "", value));
    list.append(row);
  }
  return list;
}

/** @param {PreviewBody} body */
function renderBody(body) {
  switch (body.kind) {
    case "image": {
      const well = el("div", "preview-image");
      const img = document.createElement("img");
      img.alt = "Preview";
      img.decoding = "async";
      img.src = body.url;
      img.addEventListener("error", () => well.replaceChildren(el("div", "preview-missing", "Image not found")), {
        once: true,
      });
      well.append(img);
      return well;
    }
    case "markdown": {
      // The engine renders Markdown with raw HTML escaped, links reduced to
      // text and images to their alt text (ADR-0014).
      const article = el("article", "markdown");
      article.innerHTML = body.html;
      return article;
    }
    default:
      return el("pre", "preview-text", body.text);
  }
}

/** @param {PreviewHeader} header */
function renderHeader(header) {
  const node = el("div", "preview-header");
  const icon = el("span", "preview-icon");
  icon.append(header.icon ? rowIcon({ icon: header.icon }) : svgIcon("globe", 18));
  const text = el("div", "preview-heading");
  text.append(el("div", "preview-title", header.title), el("div", "preview-url", header.url));
  node.append(icon, text);
  return node;
}

/** @param {PreviewPane} pane */
function paneContent(pane) {
  /** @type {Node[]} */
  const nodes = [];
  switch (pane.kind) {
    case "ready":
      if (pane.header) nodes.push(renderHeader(pane.header));
      if (pane.body) nodes.push(renderBody(pane.body));
      else nodes.push(el("div", "preview-fill"));
      break;
    case "loading": {
      const line = el("div", "preview-loading");
      line.append(svgIcon("spinner", 12), el("span", "", `Loading preview · ${pane.program}`));
      const bars = el("div", "skeleton");
      bars.setAttribute("aria-hidden", "true");
      for (const name of ["heading", "line", "line short", "line shorter", "subheading", "block"]) {
        bars.append(el("div", `bar ${name}`));
      }
      nodes.push(line, bars);
      break;
    }
    case "failed": {
      const card = el("div", "banner");
      const icon = el("span", "banner-icon");
      icon.append(svgIcon("warning", 18));
      const text = el("div", "banner-text");
      text.append(el("div", "banner-title", pane.title), el("div", "banner-message", pane.message));
      if (pane.detail) text.append(el("code", "banner-detail", pane.detail));
      const buttons = el("div", "banner-buttons");
      const retry = el("button", "retry");
      retry.type = "button";
      retry.append("Retry ", el("kbd", "", "⌘R"));
      retry.addEventListener("click", () => send({ type: "retry" }));
      const log = el("button", "open-log", "Open log");
      log.type = "button";
      log.addEventListener("click", () => send({ type: "open_log" }));
      buttons.append(retry, log);
      text.append(buttons);
      card.append(icon, text);
      nodes.push(card, el("div", "preview-fill"));
      break;
    }
    default: {
      const empty = el("div", "preview-empty");
      empty.append(svgIcon("eye-off", 28), el("div", "preview-empty-title", "No preview"));
      if (pane.message) empty.append(el("div", "", pane.message));
      nodes.push(empty);
    }
  }
  if ((pane.kind === "ready" || pane.kind === "empty") && pane.meta.length) nodes.push(renderMeta(pane.meta));
  return nodes;
}

/** Last rendered pane, so an unchanged preview is not rebuilt (images would flicker). */
let shownPane = "";

/** @param {View} v */
function renderPane(v) {
  ui.panel.classList.toggle("split", Boolean(v.preview));
  ui.pane.hidden = !v.preview;
  const key = JSON.stringify(v.preview);
  if (key === shownPane) return;
  shownPane = key;
  ui.pane.replaceChildren(...(v.preview ? paneContent(v.preview) : []));
  ui.pane.scrollTop = 0;
}

/** @param {View} v */
function renderPalette(v) {
  const palette = v.palette;
  const wasOpen = !ui.palette.hidden;
  ui.palette.hidden = !palette;
  if (!palette) {
    if (wasOpen) ui.query.focus();
    return;
  }
  ui.paletteRows.replaceChildren();
  palette.actions.forEach((action, index) => {
    const node = el("div", index === palette.selected ? "palette-row selected" : "palette-row");
    node.dataset.index = String(action.index);
    const label = highlighted(action.name, action.positions);
    label.className = "label";
    node.append(label);
    if (action.push) node.append(svgIcon("chevron", 12));
    node.append(keyCaps(action.keys));
    ui.paletteRows.append(node);
  });
  if (!palette.actions.length) ui.paletteRows.append(el("div", "palette-empty", "No matching actions"));
  if (pending === 0 && ui.paletteQuery.value !== palette.query) ui.paletteQuery.value = palette.query;
  if (!wasOpen) {
    ui.paletteQuery.value = palette.query;
    ui.paletteQuery.focus();
  }
}

/** @param {View} v */
function render(v) {
  view = v;
  renderSearch(v);
  renderBanner(v);
  renderSections(v);
  renderPane(v);
  renderFooter(v);
  renderPalette(v);
}

// ----- input -----------------------------------------------------------------

ui.query.addEventListener("input", () => sendQuery(ui.query.value));
ui.paletteQuery.addEventListener("input", () => sendQuery(ui.paletteQuery.value));

/**
 * Whether `text` (a chord) runs one of the current actions.
 * @param {string} text
 */
function bound(text) {
  const wanted = symbols(text).join("");
  return (view?.actions ?? []).some((action) => action.keys.join("") === wanted);
}

window.addEventListener(
  "keydown",
  (event) => {
    if (event.isComposing) return;
    const text = chord(event);
    if (!text) return;
    /** @type {Record<string, unknown> | null} */
    let input = null;
    switch (text) {
      case "up":
      case "ctrl+p":
        input = { type: "move", delta: -1 };
        break;
      case "down":
      case "ctrl+n":
        input = { type: "move", delta: 1 };
        break;
      case "enter":
        input = { type: "enter" };
        break;
      case "tab":
        input = { type: "tab" };
        break;
      case "escape":
        input = { type: "escape" };
        break;
      case "cmd+k":
        input = { type: "palette" };
        break;
      case "cmd+r":
        input = { type: "retry" };
        break;
      case "cmd+y":
        if (view?.can_preview) input = { type: "toggle_preview" };
        break;
      default:
        // Chords with ⌘, ⌃ or ⌥ run their action; unbound ones keep their
        // text-editing meaning (⌘A, ⌘V, …).
        if (/^(cmd|ctrl|alt)\+/.test(text) && bound(text)) input = { type: "key", chord: text };
    }
    if (!input) return;
    event.preventDefault();
    send(input);
  },
  true,
);

ui.sections.addEventListener("click", (event) => {
  const row = /** @type {HTMLElement} */ (event.target).closest(".row");
  if (row instanceof HTMLElement) send({ type: "select", index: Number(row.dataset.index) });
});

ui.sections.addEventListener("dblclick", (event) => {
  const row = /** @type {HTMLElement} */ (event.target).closest(".row");
  if (row instanceof HTMLElement) send({ type: "activate", index: Number(row.dataset.index) });
});

ui.paletteRows.addEventListener("click", (event) => {
  const row = /** @type {HTMLElement} */ (event.target).closest(".palette-row");
  if (row instanceof HTMLElement) send({ type: "action", index: Number(row.dataset.index) });
});

ui.primary.addEventListener("click", () => send({ type: "enter" }));
ui.actions.addEventListener("click", () => send({ type: "palette" }));
ui.togglePreview.addEventListener("click", () => send({ type: "toggle_preview" }));
$(".retry").addEventListener("click", () => send({ type: "retry" }));
$(".open-log").addEventListener("click", () => send({ type: "open_log" }));

// Keep typing in the search field (or the palette's) whatever was clicked.
document.addEventListener("mouseup", () => {
  if (window.getSelection()?.toString()) return;
  (ui.palette.hidden ? ui.query : ui.paletteQuery).focus();
});
window.addEventListener("focus", () => (ui.palette.hidden ? ui.query : ui.paletteQuery).focus());

await listen("view", (event) => render(/** @type {View} */ (event.payload)));
render(/** @type {View} */ (await invoke("view")));
ui.query.focus();
