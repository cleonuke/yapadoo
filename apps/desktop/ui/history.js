// The History pane.
import { app, button, buttons, cased, change, dialog, group, h, invoke, language, number, plain, plural, primary, row, toggle } from "./dom.js";

const PAGE = 50;
let search = "";
let limit = PAGE;
/** The entry that was just deleted. */
let deleted = null;
let shown = null;
/** The entry being corrected, with its new text. */
let editing = null;
/** What to say after a correction. */
let news = "";

/** While true, redrawing would disturb what the user is typing or dictating. */
export const isEditing = () => editing !== null;

export function leaveHistory() {
  search = "";
  limit = PAGE;
  deleted = null;
  editing = null;
  news = "";
}

export async function history() {
  const results = await invoke("history", { search, limit });
  const keep = app.state.settings.keep_history;
  const setKeep = (on) => (on || !results.total ? change({ keep_history: on }) : askToTurnOff());
  const setting = group(row("Save my history", "Everything you dictate, only on this computer.", toggle("Save my history", keep, setKeep)));
  if (!results.total && !deleted) {
    const why = keep
      ? "Nothing yet. Your next dictation shows up here."
      : "History is off. Your words are typed and then forgotten. Only the word count is kept, for your level.";
    return [setting, h("p", { class: "empty" }, why)];
  }
  const field = h("input", { type: "search", class: "search", placeholder: "Search", "aria-label": "Search history", value: search, spellcheck: false, autocomplete: "off" });
  field.oninput = () => {
    search = field.value;
    limit = PAGE;
    deleted = null;
    news = "";
    update();
  };
  shown = {
    status: h("span", { class: "soft grow", role: "status" }),
    undo: plain("Undo", undo, { class: "plain strong" }),
    list: h("div"),
  };
  fill(results);
  return [setting, h("div", { class: "line" }, field, shown.status, shown.undo, button(cased("Clear History…"), askToClear)), shown.list];
}

async function update() {
  const wanted = search;
  const results = await invoke("history", { search, limit });
  // Someone who types fast has already asked for something else.
  if (wanted === search) fill(results);
}

function fill({ entries, found, total }) {
  shown.status.textContent = news || (deleted ? "Deleted" : search.trim() ? `${number(found)} found` : plural(total, "dictation"));
  shown.undo.hidden = !deleted;
  let lastDay = null;
  const rows = entries.flatMap((entry) => {
    const day = dayOf(new Date(entry.at * 1000));
    const heading = day !== lastDay && h("h2", { class: "day" }, day);
    lastDay = day;
    return [heading, same(editing?.entry, entry) ? editor() : entryRow(entry)].filter(Boolean);
  });
  if (!entries.length) rows.push(h("p", { class: "empty" }, search.trim() ? "No dictations match your search." : "Nothing here anymore."));
  if (found > entries.length) {
    const more = () => {
      limit += PAGE;
      update();
    };
    rows.push(h("div", { class: "line end" }, button(cased("Show More"), more)));
  }
  shown.list.replaceChildren(...rows);
}

function entryRow(entry) {
  const time = new Date(entry.at * 1000).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  const copy = button("Copy", async () => {
    await invoke("copy_text", { text: entry.text });
    copy.textContent = "Copied";
    setTimeout(() => (copy.textContent = "Copy"), 1500);
  });
  const remove = async () => {
    await invoke("remove_entry", { entry });
    deleted = entry;
    news = "";
    await update();
    shown.undo.focus();
  };
  const edit = async () => {
    editing = { entry, text: entry.text };
    deleted = null;
    news = "";
    await update();
    const field = document.querySelector("textarea");
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
  };
  return h(
    "div",
    { class: "entry" },
    h("div", { class: "grow" }, h("p", { lang: entry.language }, entry.text), h("small", { class: "soft" }, `${time}, ${language(entry.language)?.native ?? entry.language}`)),
    plain("Edit", edit, { "aria-label": `Edit ${entry.text}` }),
    plain("Delete", remove, { "aria-label": `Delete ${entry.text}` }),
    copy,
  );
}

const same = (a, b) => a?.at === b.at && a.text === b.text && a.language === b.language;

/** Corrects an entry in place. */
function editor() {
  const { entry } = editing;
  const field = h("textarea", { "aria-label": "Corrected text", lang: entry.language, spellcheck: false }, editing.text);
  const fit = () => {
    field.style.height = "auto";
    field.style.height = `${field.scrollHeight + 2}px`;
  };
  const error = h("small", { class: "error", role: "alert" });
  const close = async () => {
    editing = null;
    await update();
    document.querySelector(`[aria-label="${CSS.escape(`Edit ${field.value.trim()}`)}"]`)?.focus();
  };
  const save = async () => {
    const text = field.value.trim();
    if (!text) return;
    try {
      const learned = text === entry.text ? [] : await invoke("correct_entry", { entry, text });
      news = learned.length ? `Learned ${learned.join(", ")}` : text === entry.text ? "" : "Corrected";
    } catch (text) {
      error.textContent = text;
      return;
    }
    await close();
  };
  const cancel = () => {
    field.value = entry.text;
    close();
  };
  const go = primary("Save", save, { disabled: !editing.text.trim() });
  field.oninput = () => {
    editing.text = field.value;
    go.disabled = !field.value.trim();
    fit();
  };
  field.onkeydown = (event) => {
    if (event.isComposing) return;
    if (event.key === "Escape") cancel();
    else if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      save();
    }
  };
  requestAnimationFrame(fit);
  return h(
    "div",
    { class: "editor" },
    field,
    h("div", { class: "line" }, h("small", { class: "soft grow" }, "Fix what Yapadoo misheard, and it learns the right words.", error), button("Cancel", cancel), go),
  );
}

async function undo() {
  await invoke("restore_entry", { entry: deleted });
  deleted = null;
  update();
}

function dayOf(date) {
  const midnight = (d) => new Date(d.getFullYear(), d.getMonth(), d.getDate());
  const ago = Math.round((midnight(new Date()) - midnight(date)) / 864e5);
  if (ago <= 0) return "Today";
  if (ago === 1) return "Yesterday";
  if (ago < 7) return date.toLocaleDateString([], { weekday: "long" });
  const year = date.getFullYear() === new Date().getFullYear() ? undefined : "numeric";
  return date.toLocaleDateString([], { day: "numeric", month: "long", year });
}

async function clear() {
  await invoke("delete_history");
  leaveHistory();
}

function askToClear() {
  dialog(
    cased("Clear Your History?"),
    (close) => [
      h("p", {}, "This deletes every saved dictation and your most used words. You can’t undo it. Your level stays."),
      buttons(
        button("Cancel", close),
        button(
          cased("Clear History"),
          async () => {
            close();
            await clear();
            // Nothing in the settings changed, but the pane has to know.
            await change({});
          },
          { class: "quiet danger" },
        ),
      ),
    ],
    380,
  );
}

function askToTurnOff() {
  const turnOff = (close, wipe) => async () => {
    close();
    if (wipe) await clear();
    await change({ keep_history: false });
  };
  dialog(cased("Turn Off History?"), (close) => [
    h("p", {}, "New dictations won’t be saved. What should happen to the ones you already have?"),
    buttons(
      button("Cancel", close),
      button(cased("Delete Them"), turnOff(close, true), { class: "quiet danger" }),
      primary(cased("Keep Them"), turnOff(close, false)),
    ),
  ]);
}
