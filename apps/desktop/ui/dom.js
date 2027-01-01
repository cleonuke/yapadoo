// Small helpers for building the window.
import { logo } from "./pill.js";

const { invoke } = window.__TAURI__.core;
export { invoke, logo };

/** What the app last told us about itself. */
export const app = { state: null };

export async function refresh() {
  app.state = await invoke("snapshot");
  const dark = { dark: true, light: false }[app.state.settings.look] ?? matchMedia("(prefers-color-scheme: dark)").matches;
  document.documentElement.className = `${app.state.system}${dark ? " dark" : ""}`;
}

export const change = (changes) => invoke("change", { changes });
export const language = (code) => app.state.allLanguages.find((l) => l.code === code);
export const number = (n) => n.toLocaleString();
export const megabytes = (bytes) => Math.max(1, Math.round(bytes / 1e6));
export const plural = (n, word) => `${number(n)} ${word}${n === 1 ? "" : "s"}`;

/** Labels are written like Mac and GNOME ones. Windows only capitalizes the first word. */
export function cased(label) {
  if (app.state.system !== "windows") return label;
  const [first, ...rest] = label.split(" ");
  return [first, ...rest.map((word) => word.toLowerCase())].join(" ");
}

export function h(tag, properties = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(properties)) {
    if (value === undefined || value === null) continue;
    if (key in node && typeof value !== "string") node[key] = value;
    else if (key === "value") node.value = value;
    else node.setAttribute(key, value);
  }
  node.append(...children.flat().filter((child) => child !== null && child !== undefined && child !== false));
  return node;
}

export function icon(path, box = 16) {
  const holder = h("span");
  holder.innerHTML = `<svg viewBox="0 0 ${box} ${box}" aria-hidden="true"><path d="${path}"/></svg>`;
  return holder.firstChild;
}

export const button = (text, onclick, more = {}) => h("button", { type: "button", class: "quiet", onclick, ...more }, text);
export const primary = (text, onclick, more = {}) => button(text, onclick, { class: "primary", ...more });
export const plain = (text, onclick, more = {}) => button(text, onclick, { class: "plain", ...more });

export const group = (...rows) => h("div", { class: "group" }, ...rows);
export const row = (title, sub, ...controls) =>
  h("div", { class: "row" }, h("div", { class: "grow" }, h("div", {}, title), sub && h("div", { class: "sub" }, sub)), ...controls);

export const toggle = (label, on, set, disabled = false) =>
  h(
    "button",
    { type: "button", class: "switch", role: "switch", "aria-checked": String(on), "aria-label": label, disabled, onclick: () => set(!on) },
    h("span"),
  );

/** A checkbox that keeps its own state and reports changes. */
export function check(on, set, ...label) {
  const node = h(
    "button",
    { type: "button", class: "check", role: "checkbox", "aria-checked": String(on) },
    h("span", { class: "box" }, icon("M3 7.5l3 3 5.5-6.5", 14)),
    ...label,
  );
  node.onclick = () => {
    on = !on;
    node.setAttribute("aria-checked", String(on));
    set(on);
  };
  return node;
}

export function radios(label, properties, options) {
  const buttons = options.map(([name, on, pick], i) =>
    h(
      "button",
      { type: "button", role: "radio", "aria-checked": String(on), tabIndex: on ? 0 : -1, onclick: pick, ...properties.button, "data-i": String(i) },
      name,
    ),
  );
  const onkeydown = (event) => {
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[event.key];
    const at = buttons.indexOf(document.activeElement);
    if (!step || at < 0) return;
    event.preventDefault();
    const next = buttons[(at + step + buttons.length) % buttons.length];
    next.focus();
    next.click();
  };
  return h("div", { role: "radiogroup", "aria-label": label, class: properties.class, onkeydown }, ...buttons);
}

/** Shows a dialog. `build` gets a function that closes it, and returns its contents. */
export function dialog(title, build, width = 400) {
  const node = h("dialog", { "aria-label": title });
  node.style.width = `${width}px`;
  const close = () => node.close();
  node.append(h("h2", {}, title), ...build(close));
  node.onclose = () => node.remove();
  document.body.append(node);
  node.showModal();
}

export const buttons = (...children) => h("div", { class: "buttons" }, ...children);

export const TICK = "M2.5 8.5l3 3 6-7";
