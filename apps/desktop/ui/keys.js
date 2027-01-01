// Showing and choosing the keys that start a dictation.
import { app, button, h, invoke } from "./dom.js";

const MODIFIERS = {
  Control: "Ctrl",
  Alt: "Alt",
  Shift: "Shift",
  Meta: "Super",
};
const NAMES = {
  macos: { Ctrl: ["⌃", "Control"], Alt: ["⌥", "Option"], Shift: ["⇧", "Shift"], Super: ["⌘", "Command"] },
  windows: { Ctrl: ["", "Ctrl"], Alt: ["", "Alt"], Shift: ["", "Shift"], Super: ["", "Win"] },
};

/** "AltRight" as "⌥ Right Option", "Ctrl+Super" as "Ctrl + Win". Without `glyphs`, for use in a sentence. */
export function readable(keys, glyphs = true) {
  const mac = app.state.system === "macos";
  const names = NAMES[app.state.system] ?? { ...NAMES.windows, Super: ["", "Super"] };
  const parts = keys.split("+").map((part) => {
    const [, name, side] = /^(Control|Alt|Shift|Meta)(Left|Right)$/.exec(part) ?? [];
    if (name) {
      const [glyph, full] = names[MODIFIERS[name]];
      return `${glyphs && glyph ? `${glyph} ` : ""}${side} ${full}`;
    }
    if (names[part]) return mac && glyphs ? names[part][0] : names[part][1];
    return part.replace(/^(Key|Digit|Arrow)/, "").replace(/([a-z])([A-Z])/g, "$1 $2");
  });
  return parts.join(mac && glyphs ? " " : " + ");
}

let stopRecording = null;

/** A button that shows the keys of `language`, or the main ones, and lets the user press others. */
export function keyButton(language, name, { onchange, onerror, text }) {
  const { settings, defaultShortcut } = app.state;
  const keys = language ? settings.language_shortcuts[language] : settings.shortcut;
  const shown = text ?? (keys ? readable(keys) : app.state.system === "windows" ? "Set key" : "Set Key");
  const node = button(shown, () => record(), {
    class: text ? "quiet" : "key",
    "aria-label": `${name}, ${keys ? readable(keys, false) : "no key set"}`,
  });

  async function record() {
    if (stopRecording) return stopRecording();
    await invoke("pause_shortcuts", { paused: true });
    onerror("");
    node.textContent = "Press a key";
    /** The modifiers that are down, and all that were down together. */
    let down = new Set();
    let together = new Set();

    const stop = async () => {
      stopRecording = null;
      removeEventListener("keydown", onDown, true);
      removeEventListener("keyup", onUp, true);
      removeEventListener("blur", stop);
      node.textContent = shown;
      await invoke("pause_shortcuts", { paused: false }).catch(() => {});
      onchange();
    };
    const save = async (chosen) => {
      let error = "";
      await invoke("set_shortcut", { language, keys: chosen }).catch((e) => (error = e));
      await stop();
      onerror(error);
    };
    const onDown = (event) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.repeat) return;
      // AltGr on Windows also reports a left Ctrl that nobody pressed.
      if (event.key === "AltGraph") {
        down = new Set(["AltRight"]);
        together = new Set(down);
        return;
      }
      if (event.key in MODIFIERS) {
        down.add(event.code);
        together = new Set(down);
        return;
      }
      if (["CapsLock", "Fn", "Dead", "Unidentified"].includes(event.key)) return;
      const held = Object.keys(MODIFIERS).filter((name) => event.getModifierState(name));
      if (!held.length && event.key === "Escape") return stop();
      if (!held.length && ["Backspace", "Delete"].includes(event.key)) return save(null);
      together.clear();
      // A normal key, alone or with Shift, would be taken away from every app.
      if (!/^F\d+$/.test(event.code) && !held.some((name) => name !== "Shift")) {
        onerror(`Add ${app.state.system === "macos" ? "Command, Option or Control" : "Ctrl or Alt"} to that key, or use a function key.`);
        return;
      }
      save([...held.map((name) => MODIFIERS[name]), event.code].join("+"));
    };
    // Modifiers alone count once they come up without another key.
    const onUp = (event) => {
      event.preventDefault();
      event.stopPropagation();
      down.delete(event.code);
      const codes = [...together];
      together.clear();
      if (!codes.length) return;
      if (app.state.system === "linux") return onerror("Add a letter, Space or a function key to that.");
      if (codes.length > 1) {
        const names = codes.map((code) => MODIFIERS[code.replace(/(Left|Right)$/, "")]);
        return save([...new Set(names)].join("+"));
      }
      if (!codes[0].endsWith("Right") || codes[0] === "ShiftRight") {
        return onerror("You need that key for typing. Try the one on the right, or two keys together.");
      }
      save(codes[0]);
    };
    stopRecording = stop;
    addEventListener("keydown", onDown, true);
    addEventListener("keyup", onUp, true);
    addEventListener("blur", stop);
  }
  node.title = keys === defaultShortcut || language ? "" : "Press Delete to go back to the default";
  return node;
}

/** What to do about macOS's question which apps Yapadoo may control. */
export function accessSteps() {
  const { appChoice, accessibility } = app.state;
  if (!appChoice || accessibility === "granted") return null;
  const partial = accessibility === "partial";
  return h(
    "div",
    { class: "steps", role: "status" },
    partial && h("p", {}, "You allowed only some apps. macOS then hides your key from Yapadoo, even in those apps."),
    h(
      "ol",
      {},
      partial && h("li", {}, "Select Yapadoo in the list and click − to remove it."),
      h("li", {}, "Click + and add Yapadoo."),
      h("li", {}, "Click Override System Protections, not Choose Apps, and confirm."),
    ),
    h("p", {}, "macOS warns that this gives full control of your Mac. Yapadoo uses it to notice your keys and to paste."),
  );
}

export const ACCESS = () => (app.state.appChoice ? "System & App Protection Override" : "Accessibility");

export const isRecording = () => stopRecording !== null;
export const errorLine = () => h("p", { class: "note error", role: "alert" });
