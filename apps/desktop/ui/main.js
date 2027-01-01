import { app, h, icon, refresh } from "./dom.js";
import { history, isEditing, leaveHistory } from "./history.js";
import { isRecording } from "./keys.js";
import { general, keys, languages, leaveGeneral, leaveKeys, leaveLanguages, onRedraw, words } from "./panes.js";
import { progress } from "./progress.js";
import { drawSetup } from "./setup.js";

const { listen } = window.__TAURI__.event;

/** Each pane with what draws it, what it forgets when the user goes elsewhere, and its icon. */
const PANES = {
  Progress: [progress, () => {}, "M3 13V9M8 13V3M13 13V6"],
  History: [history, leaveHistory, "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zM8 5v3.3l2 1.5"],
  Words: [words, () => {}, "M3 4h10M3 8h10M3 12h6"],
  General: [general, leaveGeneral, "M2 5h7M13 5h1M2 11h1M7 11h7M11 3v4M5 9v4"],
  Languages: [languages, leaveLanguages, "M8 2a6 6 0 1 0 0 12A6 6 0 0 0 8 2zM2 8h12M8 2c4 4 4 8 0 12M8 2c-4 4-4 8 0 12"],
  Keys: [keys, leaveKeys, "M2 4h12v8H2zM5 7h.01M8 7h.01M11 7h.01M5.5 9.5h5"],
};
const paneFrom = (name) => (name in PANES ? name : "Progress");

let open = paneFrom(location.hash.slice(1));
let drawn = 0;

/** Settles once no mouse button is down. A button replaced between press and release would miss its click. */
let released = Promise.resolve();
addEventListener(
  "pointerdown",
  () => {
    released = new Promise((done) => {
      for (const end of ["pointerup", "pointercancel", "blur"]) addEventListener(end, () => setTimeout(done), { once: true });
    });
  },
  true,
);

/** Draws the window from scratch, keeping the scroll position and the focus. */
async function draw() {
  const turn = ++drawn;
  await refresh();
  if (turn !== drawn || isRecording()) return;
  if (!app.state.settings.set_up) return drawSetup(draw);
  const settled = () => isEditing() && document.querySelector("main")?.dataset.pane === open;
  if (settled()) return;
  const contents = await PANES[open][0]();
  await released;
  if (turn !== drawn || isRecording() || settled()) return;

  const old = document.querySelector("main");
  const same = old?.dataset.pane === open;
  const focus = same || !old ? nameOf(document.activeElement) : null;
  const scroll = same ? old.scrollTop : 0;
  const main = h("main", { "data-pane": open }, h("h1", {}, open), ...contents);
  const tabs = Object.entries(PANES).map(([name, [, , path]]) =>
    h("button", { type: "button", "aria-current": name === open ? "page" : undefined, onclick: () => go(name) }, icon(path), name),
  );
  const oldTab = old && !same;
  for (const node of document.querySelectorAll("#setup, nav, main, .drag")) node.remove();
  document.body.prepend(h("nav", { "aria-label": "Yapadoo" }, ...tabs), main);
  if (app.state.system === "macos") document.body.prepend(h("div", { class: "drag", "data-tauri-drag-region": "" }));
  main.scrollTop = scroll;
  if (oldTab) tabs[Object.keys(PANES).indexOf(open)].focus({ focusVisible: false });
  else if (focus) [...document.querySelectorAll("button, input, select")].find((node) => nameOf(node) === focus)?.focus();
}

const nameOf = (node) => node?.getAttribute?.("aria-label") || (node?.matches?.("button") && node.textContent) || null;

function go(pane) {
  if (pane === open) return;
  PANES[open][1]();
  open = pane;
  draw();
}

onRedraw(draw);
listen("pane", ({ payload }) => (paneFrom(payload) === open ? draw() : go(paneFrom(payload))));
// In the setup, a redraw would take the focus out of the box the first dictation goes to.
const drawPanes = () => app.state?.settings.set_up && draw();
listen("settings", drawPanes);
listen("progress", () => ["Progress", "History"].includes(open) && drawPanes());
listen("permissions", draw);
// The user may come back from the system's settings, or from another day.
// The click that brought them back comes just after the focus.
addEventListener("focus", () => setTimeout(() => (app.state?.settings.set_up ? draw() : app.state && drawIfPermissionsChanged()), 100));
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", refresh);

async function drawIfPermissionsChanged() {
  const before = app.state.microphone + app.state.accessibility;
  await refresh();
  if (before !== app.state.microphone + app.state.accessibility) draw();
}
// System Settings can sit next to the setup window, so its answer may come without a change of focus.
setInterval(() => app.state?.system === "macos" && !app.state.settings.set_up && drawIfPermissionsChanged(), 1500);

await draw();
