// Fathom as the default file browser: "Show in Finder" requests from other
// apps (and folders dropped on the Dock icon / Open With) arrive here
// (see src-tauri/src/viewer.rs).
//   A folder opens in a tab: the one already showing it, else a new tab.
//   A file (or a reveal) is selected in its folder the same way.
// Preferences → General → Default file browser switches it on and off.

import { app, invoke, listen } from "./core.js";
import { openTab, switchTo, setActive } from "./tabs.js";
import { parentOf } from "./loc.js";

/** Bring each requested folder / file into view. */
async function handle(reqs) {
  for (const r of reqs || []) {
    const dir = r.reveal ? parentOf(r.path) || "/" : r.path;
    let P = null;
    for (const t of app.tabs) {
      const shown = t.view === "twin" ? t.panes : [t.panes[0]];
      const p = shown.find((x) => x.cwd === dir && x.mode === "browse");
      if (p) { switchTo(t); setActive(p); P = p; break; }
    }
    if (!P) P = (await openTab(dir)).panes[0];
    if (r.reveal) {
      // A file made just now may not be in the list yet: reload first.
      if (!P.entries.some((e) => e.path === r.path)) await P.navigate(dir);
      P.selectPaths([r.path]);
    }
  }
}

/** Call once the session is restored: takes requests that launched Fathom, then listens. */
export async function initViewer() {
  if (!invoke) return;
  if (listen) await listen("open-request", (e) => handle(e.payload));
  handle(await invoke("viewer_take").catch(() => []));
}

export const viewerStatus = () => invoke("viewer_status");
export const setViewer = (on) => invoke("viewer_set", { on });
