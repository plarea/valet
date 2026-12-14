// Line icons on a 24×24 grid, drawn with a 1.8 stroke. Each is a list of
// SVG path data strings.

const circle = (x, y, r) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`;

/** @type {Record<string, string[]>} */
export const ICONS = {
  command: ["M4 5h16v14H4z", "M7.5 10l3 2.5-3 2.5", "M12.5 15.5h4"],
  repo: ["M6 4h11a2 2 0 0 1 2 2v14H8a2 2 0 0 1-2-2z", "M6 17a2 2 0 0 1 2-2h11", "M10 4v6l2-1.5 2 1.5V4"],
  clipboard: ["M9 3.5h6v3H9z", "M7.5 5H5v15.5h14V5h-2.5", "M8.5 11h7", "M8.5 15h5"],
  tabs: ["M3.5 6h17v13h-17z", "M3.5 10h17", "M9 6v4", "M14.5 6v4"],
  apps: ["M4 4h6.5v6.5H4z", "M13.5 4H20v6.5h-6.5z", "M4 13.5h6.5V20H4z", "M13.5 13.5H20V20h-6.5z"],
  reload: ["M19.5 12a7.5 7.5 0 1 1-2.2-5.3", "M19.5 4v4.5H15"],
  pr: [
    circle(6, 5.5, 2),
    circle(6, 18.5, 2),
    "M6 7.5v9",
    circle(18, 18.5, 2),
    "M18 16.5V9a3 3 0 0 0-3-3h-4",
    "M13 3.5L10.5 6 13 8.5",
  ],
  folder: [
    "M3.5 6.5a1.5 1.5 0 0 1 1.5-1.5h4.5l2 2.5h7.5a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H5a1.5 1.5 0 0 1-1.5-1.5z",
  ],
  globe: [circle(12, 12, 8.5), "M3.5 12h17", "M12 3.5c-3 3.5-3 13.5 0 17", "M12 3.5c3 3.5 3 13.5 0 17"],
  file: ["M6.5 3.5h7l4 4v13h-11z", "M13.5 3.5v4h4"],
  clock: [circle(12, 12, 8.5), "M12 7.5V12l3 2"],
  app: ["M5 5h14v14H5z", "M5 9h14"],
  warning: ["M12 4l9 16H3z", "M12 10v4.5", "M12 17.2v.1"],
  search: [circle(11, 11, 7), "M20 20l-3.5-3.5"],
  chevron: ["M9 6l6 6-6 6"],
  spinner: ["M21 12a9 9 0 1 1-3-6.7"],
  "eye-off": [
    "M3 3l18 18",
    "M10.6 6.1A9.8 9.8 0 0 1 12 6c5 0 9 6 9 6a17 17 0 0 1-2.6 3.2M6.6 6.6C4.4 8.1 3 12 3 12s4 6 9 6c1.6 0 3-.4 4.3-1.1",
  ],
};

/** Built-in sources and their icons, for command rows without one. */
const BUILTIN_ICONS = {
  "builtin:clipboard": "clipboard",
  "builtin:clipboard.clear": "clipboard",
  "builtin:apps": "apps",
  "builtin:files": "folder",
  "builtin:reload-environment": "reload",
};

const SVG = "http://www.w3.org/2000/svg";

/**
 * An SVG element for icon `name` (`command` when unknown).
 * @param {string} name
 * @param {number} size
 */
export function svgIcon(name, size = 16) {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("aria-hidden", "true");
  for (const d of ICONS[name] ?? ICONS.command) {
    const path = document.createElementNS(SVG, "path");
    path.setAttribute("d", d);
    svg.append(path);
  }
  return svg;
}

/**
 * An application's icon, served by the app (`valeticon:`); the generic app
 * glyph if it cannot be found.
 * @param {string} app A path or bundle identifier.
 */
function appIcon(app) {
  const img = document.createElement("img");
  img.className = "app-icon";
  img.alt = "";
  img.decoding = "async";
  img.src = `valeticon://localhost/${encodeURIComponent(app)}`;
  img.addEventListener("error", () => img.replaceWith(svgIcon("app")), { once: true });
  return img;
}

/**
 * The icon for a row: its own symbol or emoji, else one for its source.
 * @param {{icon?: Record<string, string> | null, subtitle?: string | null}} row
 */
export function rowIcon(row) {
  const icon = row.icon ?? {};
  if (icon.emoji) {
    const span = document.createElement("span");
    span.className = "emoji";
    span.textContent = icon.emoji;
    return span;
  }
  if (icon.symbol && icon.symbol in ICONS) return svgIcon(icon.symbol);
  if (icon.app) return appIcon(icon.app);
  if (icon.path) return svgIcon("file");
  return svgIcon(BUILTIN_ICONS[row.subtitle ?? ""] ?? "command");
}
