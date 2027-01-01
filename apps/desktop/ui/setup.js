// The three steps before the first dictation.
import { TICK, app, button, cased, change, check, h, icon, invoke, language, megabytes, plural, primary, refresh } from "./dom.js";
import { ACCESS, accessSteps, errorLine, keyButton, readable } from "./keys.js";
import { showState } from "./pill.js";

const { listen } = window.__TAURI__.event;

/** Shown first in the list, after the ones this computer uses. */
const COMMON = "en bn ar zh-Hans fr de hi id ja ko pt es ta tr ur vi".split(" ");

let step = 1;
let ticked = null;
/** What the download is up to: { done, total } in bytes, or { error }. */
let download = null;
let microphoneOk = false;
let microphoneError = "";
let said = false;
let words = "";
/** Redraws the parts that change by themselves. */
let update = () => {};
let finished = () => {};

export function drawSetup(onDone) {
  finished = onDone;
  const { settings, systemLanguages, ready } = app.state;
  ticked ??= settings.languages.length ? [...settings.languages] : [...systemLanguages];
  if (ready && step > 1) download = null;
  update = () => {};
  const title = app.state.system === "macos" && h("div", { class: "title", "data-tauri-drag-region": "" }, "Set Up Yapadoo");
  document.body.replaceChildren(h("div", { id: "setup" }, title, ...[languages, permissions, practice][step - 1]()));
}

function go(to) {
  step = to;
  drawSetup(finished);
}

const footer = (left, right) => h("footer", {}, h("span", {}, left), h("span", {}, `Step ${step} of 3`), right);
const back = () => button("Back", () => go(step - 1));

function languages() {
  const rank = (code) => {
    if (ticked.includes(code)) return ticked.indexOf(code) - ticked.length;
    const common = COMMON.indexOf(code);
    return common < 0 ? 100 : common + 1;
  };
  const summary = h("span", { role: "status" });
  const next = primary("Download", start);
  const draw = () => {
    const packs = new Map(ticked.map(language).map((l) => [l.pack, l.missing]));
    const bytes = [...packs.values()].reduce((a, b) => a + b, app.state.sharedBytes);
    summary.textContent = ticked.length ? plural(ticked.length, "language") + (bytes ? `, ${megabytes(bytes)} MB` : "") : "Choose at least one";
    next.textContent = bytes ? "Download" : "Continue";
    next.disabled = !ticked.length;
  };
  const boxes = [...app.state.allLanguages]
    .sort((a, b) => rank(a.code) - rank(b.code))
    .map((l) => {
      const pick = (on) => {
        ticked = ticked.filter((code) => code !== l.code);
        if (on) ticked.push(l.code);
        draw();
      };
      const box = check(
        ticked.includes(l.code),
        pick,
        h("span", { class: "grow", lang: l.code }, l.native),
        l.native !== l.name && h("small", {}, l.name),
      );
      box.dataset.search = `${l.name} ${l.native}`.toLowerCase();
      return box;
    });
  const none = h("p", { class: "soft", hidden: true }, "No match. Check the spelling, or try the English name.");
  const search = h("input", { type: "search", class: "search", placeholder: "Search", "aria-label": "Search languages", autocomplete: "off", spellcheck: false });
  search.oninput = () => {
    const wanted = search.value.trim().toLowerCase();
    for (const box of boxes) box.hidden = !box.dataset.search.includes(wanted);
    none.hidden = boxes.some((box) => !box.hidden);
  };
  draw();
  return [
    h(
      "div",
      { class: "step" },
      h(
        "div",
        { class: "head" },
        h("div", {}, h("h1", {}, "Which languages do you speak?"), h("p", {}, "Picked from your computer’s settings. Only these are downloaded.")),
        search,
      ),
      h("div", { class: "languages", role: "group", "aria-label": "Languages" }, ...boxes, none),
    ),
    footer(summary, next),
  ];
}

async function start() {
  if (step === 1) go(2);
  // Going back and forth while it downloads changes nothing.
  if (download && !download.error) return;
  const codes = [...ticked];
  download = { done: 0, total: 0 };
  update();
  try {
    await invoke("choose_languages", { codes });
    await refresh();
    download = null;
    // The choice changed while the last one was downloading.
    if (codes.join() !== ticked.join()) return start();
  } catch (error) {
    download = { error };
  }
  update();
}

listen("download", ({ payload: [done, total] }) => {
  if (!download || download.error) return;
  download = { done, total };
  update();
});

function permissions() {
  const mac = app.state.system === "macos";
  const hearing = mac ? app.state.microphone === "granted" : microphoneOk;
  const typing = app.state.accessibility === "granted";
  // With only some apps allowed, the button in the next step still works, and the text can be pasted by hand.
  const enough = app.state.accessibility !== "denied";
  const row = (name, why, on, label, ask) =>
    h(
      "div",
      { class: "permission" },
      h("div", {}, h("strong", {}, name), h("div", { class: "soft" }, why)),
      on ? h("span", { class: "done", role: "status" }, icon(TICK), "On") : button(cased(label), ask),
    );
  const askMicrophone = async () => {
    if (mac) return invoke("request_microphone");
    microphoneError = await invoke("check_microphone").then(
      () => "",
      (error) => error,
    );
    microphoneOk = !microphoneError;
    go(2);
  };
  const status = h("span", { role: "status" });
  const again = button(cased("Try Again"), start);
  const fill = h("div");
  update = () => {
    const { done, total, error } = download ?? {};
    status.textContent = error ?? (download ? `Downloading languages${total ? `, ${Math.floor(done / 1e6)} of ${megabytes(total)} MB` : ""}` : "Languages ready");
    status.className = error ? "error" : "";
    again.hidden = !error;
    fill.style.width = `${download ? (total ? (done / total) * 100 : 0) : 100}%`;
  };
  update();
  const keys = readable(app.state.settings.shortcut).includes(" + ") ? "keys" : "key";
  return [
    h(
      "div",
      { class: "step" },
      h("h1", {}, mac ? "Let Yapadoo hear and type" : "Let Yapadoo hear you"),
      h("p", {}, "Your voice never leaves this computer."),
      row("Microphone", `Hears you only while you hold the ${keys}`, hearing, "Turn On…", askMicrophone),
      microphoneError && h("p", { class: "note error", role: "alert" }, microphoneError),
      mac && row(ACCESS(), "Notices your key and puts your words in the app you’re using", typing, "Open System Settings…", () => invoke("request_accessibility")),
      mac && accessSteps(),
      app.state.wayland && h("p", { class: "note" }, WAYLAND),
      h("div", { class: "line download" }, h("div", { class: "grow" }, status), again),
      h("div", { class: "bar" }, fill),
    ),
    footer(back(), primary("Continue", () => go(3), { disabled: !(hearing && enough) })),
  ];
}

export const WAYLAND =
  "Your desktop uses Wayland, where the keys and typing only reach some apps for now. If your login screen offers an X11 or Xorg session, choose that one.";

function practice() {
  const { settings } = app.state;
  const name = readable(settings.shortcut, false);
  const heading = h("h1", {}, settings.toggle ? `Press ${name} and talk` : `Hold ${name} and talk`);
  const tip = h("p", { role: "status" });
  const box = h("textarea", { placeholder: "Say anything", "aria-label": "Your first dictation", spellcheck: false, value: words });
  box.oninput = () => (words = box.value);
  const error = errorLine();
  const changeKey = keyButton(null, "Change key", {
    text: cased("Change Key…"),
    onerror: (text) => (error.textContent = text),
    onchange: async () => {
      await refresh();
      const kept = error.textContent;
      go(3);
      document.querySelector(".step .error").textContent = kept;
    },
  });

  const pill = h("div", { class: "pill icon", role: "status", hidden: true });
  const hold = button("Hold to talk", null, { class: "key" });
  let talking = false;
  const talk = (on) => {
    if (on === talking) return;
    talking = on;
    invoke("talk", { on });
  };
  // The text goes to whatever has the focus, so that stays in the box.
  hold.onpointerdown = (event) => {
    event.preventDefault();
    box.focus();
    talk(true);
    addEventListener("pointerup", () => talk(false), { once: true });
  };
  hold.onkeydown = (event) => {
    if (![" ", "Enter"].includes(event.key) || event.repeat) return;
    event.preventDefault();
    box.focus();
    talk(true);
    addEventListener("keyup", () => talk(false), { once: true });
  };
  const done = primary("Done", async () => {
    await change({ set_up: true });
    finished();
  });
  update = (state) => {
    const ready = app.state.ready && !download;
    pill.hidden = !state;
    hold.hidden = Boolean(state);
    if (state) showState(pill, state);
    hold.disabled = !ready;
    done.disabled = !said;
    if (download?.error) tip.textContent = `${download.error}`;
    else if (!ready) tip.textContent = "Ready as soon as your languages finish downloading.";
    else if (words) tip.textContent = "That works in any app. You can change the key in Settings.";
    else tip.textContent = settings.toggle ? "Press again when you’re finished, and your words appear." : "Let go when you’re finished, and your words appear.";
  };
  update();
  const keep = check(settings.keep_history, (on) => change({ keep_history: on }), "Save my dictations on this computer, so I can find them later");
  keep.classList.add("keep");
  queueMicrotask(() => box.focus());
  return [
    h(
      "div",
      { class: "step" },
      h("div", { class: "head" }, h("div", {}, heading, tip), changeKey),
      error,
      box,
      h("div", { class: "practice" }, pill, hold),
      keep,
    ),
    footer(back(), done),
  ];
}

listen("dictation", ({ payload }) => step === 3 && update(payload.state));
listen("dictated", () => {
  // Even a try that heard nothing shows how it works, and nobody should get stuck here.
  if (step === 3) {
    said = true;
    update();
  }
});
