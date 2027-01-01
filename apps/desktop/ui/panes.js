// General, Languages, Keys and Words.
import { app, button, buttons, cased, change, check, dialog, group, h, invoke, language, megabytes, plain, primary, radios, row, toggle } from "./dom.js";
import { ACCESS, accessSteps, errorLine, keyButton } from "./keys.js";
import { WAYLAND } from "./setup.js";

const { listen } = window.__TAURI__.event;

/** Redraws the open pane. */
let redraw = () => {};
export const onRedraw = (draw) => (redraw = draw);

const LOOKS = [
  ["system", { macos: "System", windows: "Use system setting", linux: "Follow System" }],
  ["light", "Light"],
  ["dark", "Dark"],
];

/** What the update row says while something is going on, or after it failed. */
let updating = null;
let updatingText = null;

async function update(text, command) {
  updating = { text, busy: true };
  redraw();
  try {
    await invoke(command);
    updating = null;
    // Unless there is one, in which case the row says so.
    if (!(await invoke("snapshot")).update) updating = { text: "You have the newest version" };
  } catch (error) {
    updating = { text: error };
  }
  redraw();
}

listen("update", ({ payload: [done, total] }) => {
  if (!updating?.busy) return;
  updating.text = done === total ? "Installing…" : `Downloading${total ? `, ${Math.floor((done / total) * 100)}%` : "…"}`;
  if (updatingText) updatingText.textContent = updating.text;
});

export const leaveGeneral = () => {
  if (!updating?.busy) updating = null;
};

function updateRow() {
  const { version, canUpdate, update: found, system } = app.state;
  if (!canUpdate) return row(`Yapadoo ${version}`);
  // The permission belongs to one exact build, as long as Yapadoo isn't signed by Apple.
  const news = system === "macos" ? `You may have to allow Yapadoo under ${ACCESS()} again` : "Yapadoo restarts by itself";
  updatingText = h("span", { role: "status" }, updating?.text ?? (found ? news : ""));
  const busy = Boolean(updating?.busy);
  return row(
    found ? `Yapadoo ${found} is out` : `Yapadoo ${version}`,
    updatingText.textContent && updatingText,
    found
      ? primary(cased("Update Now"), () => update("Downloading…", "install_update"), { disabled: busy })
      : button(cased("Check for Updates"), () => update("Checking…", "check_for_update"), { disabled: busy }),
  );
}

export function general() {
  const { settings, startAtLogin, system } = app.state;
  const set = (changes) => change(changes).catch(fail);
  const error = h("p", { class: "note error", role: "alert" });
  const fail = (text) => (error.textContent = text);
  const login = { macos: "Open at login", windows: "Start with Windows" }[system] ?? "Start when I log in";
  const tray = { macos: "Show in menu bar", windows: "Show in the taskbar corner" }[system] ?? "Show in the top bar";
  const looks = LOOKS.map(([value, name]) => [name[system] ?? name, value]);
  const look =
    system === "macos"
      ? radios(
          "Appearance",
          { class: "segments" },
          looks.map(([name, value]) => [name, settings.look === value, () => set({ look: value })]),
        )
      : h(
          "select",
          { "aria-label": "Appearance", onchange: (event) => set({ look: event.target.value }) },
          ...looks.map(([name, value]) => h("option", { value, selected: settings.look === value }, name)),
        );
  return [
    group(
      row(
        login,
        null,
        toggle(login, startAtLogin, (enabled) => invoke("set_start_at_login", { enabled }).then(redraw, fail)),
      ),
      row(tray, system === "linux" && "GNOME needs the AppIndicator extension for this", toggle(tray, settings.tray, (on) => set({ tray: on }))),
      row("Play a sound when listening starts and stops", null, toggle("Play sounds", settings.sounds, (on) => set({ sounds: on }))),
      row("Levels", "Level up as you dictate more words", toggle("Levels", settings.levels, (on) => set({ levels: on }))),
    ),
    group(
      updateRow(),
      app.state.canUpdate &&
        row("Check for updates every day", null, toggle("Check for updates every day", settings.check_updates, (on) => set({ check_updates: on }))),
    ),
    group(
      row("Appearance", null, look),
      // Without the icon there is no menu to quit from.
      (system === "linux" || !settings.tray) &&
        row("Quit Yapadoo", "Stops listening until you open it again", button("Quit", () => invoke("quit"))),
    ),
    error,
  ];
}

/** The languages before the last removal, and the name of what was removed. */
let removed = null;
/** What is being added: { codes, done, total } or { codes, error }. */
let adding = null;
let addingText = null;

export function leaveLanguages() {
  if (removed) invoke("delete_unused_models");
  removed = null;
}

async function choose(codes) {
  await invoke("choose_languages", { codes });
}

async function add(codes) {
  const all = [...new Set([...app.state.settings.languages, ...codes])];
  adding = { codes, done: 0, total: 0 };
  redraw();
  try {
    await choose(all);
    adding = null;
  } catch (error) {
    adding = { codes, error };
  }
  redraw();
}

listen("download", ({ payload: [done, total] }) => {
  if (!adding || adding.error) return;
  Object.assign(adding, { done, total });
  if (addingText) addingText.textContent = addingStatus();
});
const addingStatus = () => adding.error ?? `Downloading${adding.total ? `, ${Math.floor(adding.done / 1e6)} of ${megabytes(adding.total)} MB` : "…"}`;

export function languages() {
  const { settings } = app.state;
  const chosen = settings.languages;
  const one = chosen.length < 2;
  const busy = adding !== null && !adding.error;
  const rows = chosen.map((code) => {
    const l = language(code);
    const remove = async () => {
      const before = [...chosen];
      await choose(chosen.filter((other) => other !== code));
      removed = { before, name: l.name };
      redraw();
    };
    const size = `${megabytes(l.bytes)} MB`;
    return row(l.native, l.native === l.name ? size : `${l.name}, ${size}`, button("Remove", remove, { disabled: one || busy, "aria-label": `Remove ${l.name}` }));
  });
  if (adding) {
    addingText = h("span", { role: "status", class: adding.error ? "error" : "" }, addingStatus());
    const names = adding.codes.map((code) => language(code).native).join(", ");
    rows.push(row(names, addingText, adding.error && button(cased("Try Again"), () => add(adding.codes))));
  }
  const detect = !one && settings.only === null;
  const note = one
    ? "Needs two or more languages"
    : detect
      ? "Best with two seconds of speech or more"
      : `Only listening for ${language(settings.only).native}. The Yapadoo menu can change that.`;
  const setDetect = (on) => change({ only: on ? "" : chosen[0] });
  const undo = async () => {
    const { before } = removed;
    removed = null;
    await choose(before);
    redraw();
  };
  return [
    group(...rows, row("Detect which one I’m speaking", note, toggle("Detect language", detect, setDetect, one))),
    h(
      "div",
      { class: "line end" },
      removed && h("span", { class: "soft", role: "status" }, `${removed.name} removed`),
      removed && plain("Undo", undo, { class: "plain strong" }),
      button(cased("Add Language…"), openPicker, { disabled: busy }),
    ),
  ];
}

function openPicker() {
  leaveLanguages();
  dialog("Add a language", (close) => {
    const chosen = app.state.settings.languages;
    let picked = [];
    const go = primary("Add", () => {
      close();
      add(picked);
    });
    const draw = () => {
      const packs = new Map(picked.map(language).map((l) => [l.pack, l.missing]));
      const bytes = [...packs.values()].reduce((a, b) => a + b, 0);
      go.textContent = bytes || !picked.length ? `Download${bytes ? ` ${megabytes(bytes)} MB` : ""}` : "Add";
      go.disabled = !picked.length;
    };
    draw();
    const boxes = app.state.allLanguages
      .filter((l) => !chosen.includes(l.code))
      .map((l) =>
        check(
          false,
          (on) => {
            picked = picked.filter((code) => code !== l.code);
            if (on) picked.push(l.code);
            draw();
          },
          h("span", { class: "grow", lang: l.code }, l.native),
          h("small", {}, [l.native !== l.name && l.name, l.missing && `${megabytes(l.missing)} MB`].filter(Boolean).join(", ")),
        ),
      );
    return [h("div", { class: "pick" }, ...boxes), buttons(button("Cancel", close), go)];
  });
}

/** Survives redrawing, which choosing a key does. */
let keyError = "";

export function keys() {
  const { settings, system, shortcutError } = app.state;
  const error = errorLine();
  error.textContent = keyError || shortcutError || "";
  const events = {
    onchange: () => redraw(),
    onerror: (text) => {
      keyError = text;
      document.querySelector("main [role=alert]").textContent = text;
    },
  };
  const names = settings.languages.length > 1 ? settings.languages : [];
  const pick = (toggle) => () => change({ toggle });
  const permission = (name, why, ask) => row(name, why, button(system === "macos" ? "Open System Settings…" : "Open", ask));
  const missing = [
    app.state.accessibility !== "granted" &&
      permission(app.state.accessibility === "partial" ? `${ACCESS()} is limited` : `${ACCESS()} is off`, "Without it, Yapadoo can’t notice your key or type for you", () => invoke("request_accessibility")),
    app.state.microphone !== "granted" && permission("Microphone is off", "Yapadoo can’t hear you", () => invoke("request_microphone")),
  ].filter(Boolean);
  const several = system !== "macos";
  return [
    missing.length && h("div", { class: "group warning" }, ...[...missing, accessSteps()].filter(Boolean)),
    app.state.wayland && h("p", { class: "note warning" }, WAYLAND),
    group(
      radios("How to talk", { button: { class: "radio" } }, [
        [several ? "Hold the keys while I talk" : "Hold the key while I talk", !settings.toggle, pick(false)],
        ["Press once to start, again to stop", settings.toggle, pick(true)],
      ]),
    ),
    group(
      row("Talk", null, keyButton(null, "Talk", events)),
      ...names.map((code) => {
        const name = `Talk in ${language(code).native}`;
        return row(name, null, keyButton(code, name, events));
      }),
      row("Cancel while talking", null, h("span", { class: "soft" }, system === "macos" ? "esc" : "Esc")),
    ),
    error,
    h(
      "p",
      { class: "note" },
      names.length > 0 && "A language’s own key skips detection, which helps with short phrases. ",
      `Click a key to change it. Press Delete to ${names.length ? "clear a language’s key or to " : ""}go back to the default.`,
    ),
  ].filter(Boolean);
}

export const leaveKeys = () => (keyError = "");

export async function words() {
  const learned = await invoke("learned");
  const list = app.state.settings.words;
  const draft = h("input", { type: "text", class: "grow", "aria-label": "New word", placeholder: "New word", spellcheck: false, autocomplete: "off" });
  const save = (words) => change({ words });
  const addWord = async () => {
    const word = draft.value.trim().replace(/\s+/g, " ");
    if (!word) return;
    draft.value = "";
    if (!list.includes(word)) await save([...list, word]);
    document.querySelector("main input")?.focus();
  };
  const go = primary("Add", addWord, { disabled: true });
  draft.oninput = () => (go.disabled = !draft.value.trim());
  // In braces, because a handler that returns false swallows the key.
  draft.onkeydown = (event) => {
    if (event.key === "Enter" && !event.isComposing) addWord();
  };
  return [
    h("p", { class: "soft intro" }, "Names and terms Yapadoo should listen for."),
    list.length > 0 &&
      group(
        ...list.map((word) =>
          row(
            word,
            null,
            plain("Remove", () => save(list.filter((other) => other !== word)), { "aria-label": `Remove ${word}` }),
          ),
        ),
      ),
    h("div", { class: "line" }, draft, go),
    h("h2", { class: "part" }, cased("Learned From You")),
    h("p", { class: "soft intro" }, "When a word comes out wrong, edit it in History and Yapadoo remembers it."),
    learned.length > 0 &&
      group(
        ...learned.map(({ lesson, replaces }) => {
          const forget = () => invoke("forget_lesson", { lesson }).then(redraw);
          const heard = `Heard as “${lesson.heard}” in ${language(lesson.language)?.native ?? lesson.language}`;
          const why = replaces ? heard : `Not replaced yet, because you also say “${lesson.heard}”`;
          return row(lesson.meant, why, plain("Remove", forget, { "aria-label": `Forget ${lesson.meant}, heard as ${lesson.heard}` }));
        }),
      ),
  ].filter(Boolean);
}
