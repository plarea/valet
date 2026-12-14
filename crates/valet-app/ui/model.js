// The frontend's decisions, kept apart from the DOM so they can be tested
// with Node (ADR-0015): which input a key sends, which characters of a title
// are bold, and which parts the details pane shows. Nothing here may use
// `document` or `window`.

import { symbols } from "./keys.js";

/** The preview pane kinds the frontend draws (`PreviewPane` in Rust). */
export const PANE_KINDS = ["ready", "loading", "empty", "failed"];

/** The preview body kinds the frontend draws (`PreviewBody` in Rust). */
export const BODY_KINDS = ["markdown", "text", "image"];

/**
 * The input a key chord sends to the engine, or `null` to let the key do
 * what it does in a text field.
 * @param {string} text A chord such as `cmd+c` (`keys.js`).
 * @param {{actions: {keys: string[]}[], can_preview: boolean} | null} view
 * @returns {Record<string, unknown> | null}
 */
export function inputFor(text, view) {
  switch (text) {
    case "up":
    case "ctrl+p":
      return { type: "move", delta: -1 };
    case "down":
    case "ctrl+n":
      return { type: "move", delta: 1 };
    case "enter":
      return { type: "enter" };
    case "tab":
      return { type: "tab" };
    case "escape":
      return { type: "escape" };
    case "cmd+k":
      return { type: "palette" };
    case "cmd+r":
      return { type: "retry" };
    case "cmd+y":
      return view?.can_preview ? { type: "toggle_preview" } : null;
    default:
      // Chords with ⌘, ⌃ or ⌥ run their action; unbound ones keep their
      // text-editing meaning (⌘A, ⌘V, …).
      return /^(cmd|ctrl|alt)\+/.test(text) && bound(text, view) ? { type: "key", chord: text } : null;
  }
}

/**
 * Whether `text` is the key of one of the view's actions.
 * @param {string} text
 * @param {{actions: {keys: string[]}[]} | null} view
 */
function bound(text, view) {
  const wanted = symbols(text).join("");
  return (view?.actions ?? []).some((action) => action.keys.join("") === wanted);
}

/**
 * `text` split into runs, bold where a character's index (in code points)
 * is in `positions`.
 * @param {string} text
 * @param {number[]} positions
 * @returns {{text: string, bold: boolean}[]}
 */
export function segments(text, positions) {
  const hits = new Set(positions);
  /** @type {{text: string, bold: boolean}[]} */
  const runs = [];
  [...text].forEach((char, index) => {
    const bold = hits.has(index);
    const last = runs.at(-1);
    if (last && last.bold === bold) last.text += char;
    else runs.push({ text: char, bold });
  });
  return runs;
}

/**
 * The parts of the details pane, top to bottom: `header`, `body`, `fill`
 * (empty space), `loading`, `failed` (the warning card), `empty` ("No
 * preview") and `meta` (details rows). An unknown kind is drawn as "No
 * preview".
 * @param {{kind: string, header?: unknown, body?: unknown, meta?: unknown[]}} pane
 * @returns {string[]}
 */
export function paneParts(pane) {
  /** @type {string[]} */
  let parts;
  switch (pane.kind) {
    case "ready":
      parts = [...(pane.header ? ["header"] : []), pane.body ? "body" : "fill"];
      break;
    case "loading":
      return ["loading"];
    case "failed":
      parts = ["failed", "fill"];
      break;
    default:
      parts = ["empty"];
  }
  return pane.meta?.length ? [...parts, "meta"] : parts;
}
