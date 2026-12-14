// JavaScript for Automation, run by `osascript -l JavaScript` (see tabs.rs).
// biome-ignore lint/correctness/noUnusedVariables: osascript calls run(argv).
function run(argv) {
  const app = Application(argv[0]);
  if (!app.running()) return "[]";
  const windows = app.windows.id();
  const ids = app.windows.tabs.id();
  const titles = app.windows.tabs.title();
  const urls = app.windows.tabs.url();
  const tabs = [];
  windows.forEach((window, w) => {
    ids[w].forEach((tab, t) => {
      tabs.push({ window: window, tab: tab, title: titles[w][t], url: urls[w][t] });
    });
  });
  return JSON.stringify(tabs);
}
