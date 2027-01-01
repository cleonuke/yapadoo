// The listening icon: a y whose mouth moves while it listens and whose eyes close while it types.
const NS = "http://www.w3.org/2000/svg";
const MOUTH = "M94 190H178A78 78 0 0 0 334 190H418V290A162 162 0 0 1 256 452V352A162 162 0 0 1 94 190Z";

function shape(name, attributes) {
  const node = document.createElementNS(NS, name);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  return node;
}

/** The logo, with eyes that CSS can close. */
export function logo() {
  const svg = shape("svg", { viewBox: "84 60 344 400", "aria-hidden": "true" });
  for (const x of [136, 376]) {
    svg.append(shape("circle", { cx: x, cy: 110, r: 42, class: "open" }));
    svg.append(shape("rect", { x: x - 42, y: 98, width: 84, height: 26, rx: 13, class: "closed" }));
  }
  svg.append(shape("path", { d: MOUTH, class: "mouth" }));
  return svg;
}

/** Turns `pill` into the icon for one of the states of a dictation. */
export function showState(pill, state) {
  pill.className = `pill icon ${state}`;
  pill.setAttribute("aria-label", state === "finishing" ? "Typing your words" : "Listening");
  if (!pill.querySelector("svg") || pill.childElementCount > 1) pill.replaceChildren(logo());
}

export const LOGO_PATH = MOUTH;
