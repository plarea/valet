// Tests of the frontend's decisions (ui/model.js, ui/keys.js) against the
// engine's real views (fixtures/views.json), with Node's built-in runner
// (ADR-0015). No DOM, timers or network: every test is a pure function call.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { symbols } from "../ui/keys.js";
import { BODY_KINDS, inputFor, PANE_KINDS, paneParts, segments } from "../ui/model.js";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

/** @type {Record<string, any>} */
const views = Object.fromEntries(JSON.parse(read("../fixtures/views.json")).map(({ name, view }) => [name, view]));

const rows = (view) => view.sections.flatMap((section) => section.rows);

test("every view has exactly the fields of the View typedef in main.js", () => {
  const source = read("../ui/main.js");
  const typedef = source.match(/@typedef \{\{\n([\s\S]*?)\}\} View\b/);
  assert.ok(typedef, "View typedef not found in main.js");
  // Top-level fields follow a space or comma; nested ones (`{kind: …}`) a brace.
  const fields = [...typedef[1].matchAll(/(?<=[\s,])(\w+):/g)].map((match) => match[1]).sort();
  for (const [name, view] of Object.entries(views)) {
    assert.deepEqual(Object.keys(view).sort(), fields, name);
  }
});

test("nested view objects have the fields the frontend reads", () => {
  // Literal lists of what main.js reads; a renamed field in Rust fails here.
  const keys = (object) => Object.keys(object).sort();
  const row = ["icon", "id", "keys", "keyword", "positions", "subtitle", "title"];
  const banner = ["detail", "log", "message", "title"];
  const panes = {
    ready: ["body", "header", "kind", "meta"],
    loading: ["kind", "program"],
    empty: ["kind", "message", "meta"],
    failed: ["detail", "kind", "log", "message", "meta", "title"],
  };
  for (const [name, view] of Object.entries(views)) {
    for (const each of rows(view)) assert.deepEqual(keys(each), row, name);
    if (view.banner) assert.deepEqual(keys(view.banner), banner, name);
    if (view.preview) assert.deepEqual(keys(view.preview), panes[view.preview.kind], name);
    if (view.preview?.header) assert.deepEqual(keys(view.preview.header), ["icon", "title", "url"], name);
    for (const action of view.actions) assert.deepEqual(keys(action), ["index", "keys", "name", "positions", "push"]);
  }
  assert.ok(
    Object.values(views).some((view) => view.banner),
    "no fixture has a banner",
  );
});

test("the frontend draws every preview kind the engine sends", () => {
  const kinds = new Set();
  for (const view of Object.values(views)) {
    if (!view.preview) continue;
    kinds.add(view.preview.kind);
    assert.ok(PANE_KINDS.includes(view.preview.kind), view.preview.kind);
    if (view.preview.body) assert.ok(BODY_KINDS.includes(view.preview.body.kind), view.preview.body.kind);
  }
  // The fixtures cover every kind, so a new one in Rust shows up here.
  assert.deepEqual([...kinds].sort(), [...PANE_KINDS].sort());
});

test("pane parts for each split screen", () => {
  const parts = (name) => paneParts(views[name].preview);
  assert.deepEqual(parts("splitMarkdown"), ["body", "meta"]);
  assert.deepEqual(parts("splitImage"), ["body", "meta"]);
  assert.deepEqual(parts("splitTab"), ["header", "fill", "meta"]);
  assert.deepEqual(parts("splitLoading"), ["loading"]);
  assert.deepEqual(parts("splitEmpty"), ["empty", "meta"]);
  assert.deepEqual(parts("splitError"), ["failed", "fill", "meta"]);
  assert.deepEqual(paneParts({ kind: "something-new", meta: [] }), ["empty"]);
});

test("highlight segments rebuild the title with the engine's positions in bold", () => {
  let checked = 0;
  for (const [name, view] of Object.entries(views)) {
    for (const row of rows(view)) {
      const runs = segments(row.title, row.positions);
      assert.equal(runs.map((run) => run.text).join(""), row.title, name);
      const bold = [];
      let index = 0;
      for (const run of runs) {
        for (const _ of run.text) {
          if (run.bold) bold.push(index);
          index += 1;
        }
      }
      assert.deepEqual(bold, row.positions, `${name}: ${row.title}`);
      checked += row.positions.length;
    }
  }
  assert.ok(checked > 0, "no fixture highlights anything");
});

test("positions after an emoji are counted in code points", () => {
  const row = rows(views.highlights).find((row) => row.title.startsWith("🎉"));
  const bold = segments(row.title, row.positions)
    .filter((run) => run.bold)
    .map((run) => run.text)
    .join("");
  assert.equal(bold, "no");
});

test("key symbols match the engine's", () => {
  const actions = views.actions.palette.actions;
  const copy = actions.find((action) => action.name === "Copy SSH clone URL");
  assert.deepEqual(copy.keys, symbols("cmd+c"));
  const prs = actions.find((action) => action.name === "Pull requests");
  assert.deepEqual(prs.keys, symbols("cmd+p"));
  assert.deepEqual(symbols("cmd+shift+;"), ["⌘", "⇧", ";"]);
});

test("navigation keys send their input", () => {
  const view = views.results;
  assert.deepEqual(inputFor("up", view), { type: "move", delta: -1 });
  assert.deepEqual(inputFor("ctrl+n", view), { type: "move", delta: 1 });
  assert.deepEqual(inputFor("enter", view), { type: "enter" });
  assert.deepEqual(inputFor("tab", view), { type: "tab" });
  assert.deepEqual(inputFor("escape", view), { type: "escape" });
  assert.deepEqual(inputFor("cmd+k", view), { type: "palette" });
  assert.deepEqual(inputFor("cmd+r", view), { type: "retry" });
});

test("a bound chord runs its action; an unbound one keeps its text meaning", () => {
  const view = views.results;
  assert.deepEqual(inputFor("cmd+c", view), { type: "key", chord: "cmd+c" });
  assert.equal(inputFor("cmd+a", view), null);
  assert.equal(inputFor("cmd+v", view), null);
  assert.equal(inputFor("a", view), null);
  assert.equal(inputFor("cmd+c", null), null);
});

test("⌘Y toggles the pane only where the list can preview", () => {
  assert.equal(views.root.can_preview, false);
  assert.equal(inputFor("cmd+y", views.root), null);
  assert.equal(views.splitMarkdown.can_preview, true);
  assert.deepEqual(inputFor("cmd+y", views.splitMarkdown), { type: "toggle_preview" });
});
