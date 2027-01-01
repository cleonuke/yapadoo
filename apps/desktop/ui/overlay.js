import { logo, showState } from "./pill.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const pill = document.getElementById("pill");

if (/Linux/.test(navigator.userAgent)) document.documentElement.classList.add("linux");
showState(pill, "starting");

// The words go straight to the app being dictated into, so they never show here.
listen("dictation", ({ payload }) => showState(pill, payload.state));

// Windows keeps drawing the animations of a hidden window, so they have to end with the dictation.
listen("hidden", () => showState(pill, "starting"));

listen("notice", ({ payload: { text, action, cheerful } }) => {
  pill.className = "pill";
  pill.removeAttribute("aria-label");
  const words = document.createElement("span");
  words.textContent = text;
  pill.replaceChildren(...(cheerful ? [logo()] : []), words);
  if (action) {
    const [label, what] = action;
    const button = document.createElement("button");
    button.textContent = label;
    button.onclick = () => invoke("act", { action: what });
    pill.append(button);
  }
});
