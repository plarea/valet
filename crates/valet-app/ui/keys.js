// Browser keyboard events as Valet key chords (`cmd+shift+v`) and the
// symbols the engine shows for them (`⌘⇧V`).

const NAMED = {
  Enter: "enter",
  Tab: "tab",
  " ": "space",
  Escape: "escape",
  Backspace: "backspace",
  Delete: "delete",
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Home: "home",
  End: "end",
  PageUp: "pageup",
  PageDown: "pagedown",
};

const PUNCTUATION = {
  Comma: ",",
  Period: ".",
  Slash: "/",
  Semicolon: ";",
  Quote: "'",
  BracketLeft: "[",
  BracketRight: "]",
  Minus: "-",
  Equal: "=",
  Backquote: "`",
  Backslash: "\\",
};

const SYMBOLS = {
  enter: "↵",
  tab: "⇥",
  space: "Space",
  escape: "esc",
  backspace: "⌫",
  delete: "⌦",
  up: "↑",
  down: "↓",
  left: "←",
  right: "→",
  home: "Home",
  end: "End",
  pageup: "PgUp",
  pagedown: "PgDn",
};

/**
 * The key of `event` as a Valet key name, from the physical key so that
 * ⌥ and ⇧ don't change it. `null` for modifier keys.
 * @param {KeyboardEvent} event
 */
function keyName(event) {
  const { code, key } = event;
  if (code.startsWith("Key")) return code.slice(3).toLowerCase();
  if (code.startsWith("Digit")) return code.slice(5);
  if (/^F\d+$/.test(code)) return code.toLowerCase();
  if (code in PUNCTUATION) return PUNCTUATION[code];
  return NAMED[key] ?? null;
}

/**
 * `event` as a chord such as `cmd+shift+v`, or `null`.
 * @param {KeyboardEvent} event
 */
export function chord(event) {
  const key = keyName(event);
  if (!key) return null;
  const mods = [
    [event.metaKey, "cmd"],
    [event.ctrlKey, "ctrl"],
    [event.altKey, "alt"],
    [event.shiftKey, "shift"],
  ];
  return [...mods.filter(([held]) => held).map(([, name]) => name), key].join("+");
}

/**
 * The symbols of `text` (`cmd+c` → `["⌘", "C"]`), as the engine shows keys.
 * @param {string} text
 */
export function symbols(text) {
  const parts = text.split("+");
  const key = parts.pop() ?? "";
  const order = [
    ["cmd", "⌘"],
    ["ctrl", "⌃"],
    ["alt", "⌥"],
    ["shift", "⇧"],
  ];
  const mods = order.filter(([name]) => parts.includes(name)).map(([, symbol]) => symbol);
  return [...mods, SYMBOLS[key] ?? key.toUpperCase()];
}
