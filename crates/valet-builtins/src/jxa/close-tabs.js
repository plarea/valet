// JavaScript for Automation, run by `osascript -l JavaScript` (see tabs.rs).
// biome-ignore lint/correctness/noUnusedVariables: osascript calls run(argv).
function run(argv) {
  const app = Application(argv[0]);
  const wanted = argv.slice(1);
  const windows = app.windows();
  for (let w = 0; w < windows.length; w++) {
    windows[w].tabs
      .id()
      .map(String)
      .forEach((id) => {
        if (wanted.includes(id)) windows[w].tabs.byId(Number(id)).close();
      });
  }
  return "";
}
