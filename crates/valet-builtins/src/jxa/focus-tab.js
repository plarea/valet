// JavaScript for Automation, run by `osascript -l JavaScript` (see tabs.rs).
// biome-ignore lint/correctness/noUnusedVariables: osascript calls run(argv).
function run(argv) {
  const app = Application(argv[0]);
  const wanted = argv[1];
  const windows = app.windows();
  for (let w = 0; w < windows.length; w++) {
    const index = windows[w].tabs.id().map(String).indexOf(wanted);
    if (index >= 0) {
      windows[w].activeTabIndex = index + 1;
      windows[w].index = 1;
      app.activate();
      return "";
    }
  }
  throw new Error("the tab is no longer open");
}
