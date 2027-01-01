// The Progress pane.
import { app, button, buttons, cased, check, dialog, group, h, invoke, logo, number, primary } from "./dom.js";
import { LOGO_PATH } from "./pill.js";

const TYPING = 40;
const SPEAKING = 150;

export async function progress() {
  const { words, days, level, favoriteWords } = await invoke("progress");
  const { levels, settings } = app.state;
  const [name, from] = levels[level];
  const next = levels[level + 1];
  const part = next ? (words - from) / (next[1] - from) : 1;
  const left = next ? `${number(words)} words, ${number(next[1] - words)} to ${next[0]}` : `${number(words)} words, the top level`;

  const full = logo();
  full.style.clipPath = `inset(${Math.round(100 - part * 100)}% 0 0 0)`;
  const towards = next ? `, ${Math.round(part * 100)} percent of the way to the next one` : "";
  const card = h(
    "div",
    { class: "level" },
    h("div", { class: "fill", role: "img", "aria-label": `Level ${level + 1}${towards}` }, logo(), full),
    h("div", { class: "grow" }, h("div", { class: "soft" }, `Level ${level + 1}`), h("div", { class: "rank" }, name), h("div", { class: "soft" }, left)),
    h(
      "div",
      { class: "buttons" },
      button("Share…", () => share(name, words, favoriteWords)),
      button(cased("All Levels"), () => showLevels(level)),
    ),
  );
  const stat = (value, label) => h("div", {}, h("strong", {}, value), label);
  const best = Math.max(0, ...Object.values(days));
  const why = settings.keep_history ? "They show up here after a few dictations." : "These come from your history, which is off.";
  const saved = "Time saved is an estimate that assumes you type 40 words a minute.";
  return [
    settings.levels && card,
    group(
      h(
        "div",
        { class: "stats" },
        stat(number(thisWeek(days)), "words this week"),
        stat(duration(words / TYPING - words / SPEAKING), "estimated time saved"),
        stat(number(best), "words on your best day"),
      ),
    ),
    h("h2", { class: "used" }, "Most used words"),
    favoriteWords.length
      ? group(h("div", { class: "words" }, ...favoriteWords.map(([word, count]) => h("div", {}, h("span", {}, word), h("span", { class: "soft" }, number(count))))))
      : h("p", { class: "soft" }, why),
    h("p", { class: "note" }, favoriteWords.length ? `Common words like “the” and “and” are left out. ${saved}` : saved),
  ].filter(Boolean);
}

function duration(minutes) {
  const all = Math.round(minutes);
  return all < 60 ? `${all} min` : `${number(Math.floor(all / 60))} h ${all % 60} min`;
}

/** The first day of the week differs by country. */
function thisWeek(days) {
  const locale = new Intl.Locale(navigator.language);
  const first = (locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 1;
  const today = new Date();
  let sum = 0;
  for (let back = (today.getDay() - first + 7) % 7; back >= 0; back--) {
    const day = new Date(today.getFullYear(), today.getMonth(), today.getDate() - back);
    const two = (n) => String(n).padStart(2, "0");
    sum += days[`${day.getFullYear()}-${two(day.getMonth() + 1)}-${two(day.getDate())}`] ?? 0;
  }
  return sum;
}

function showLevels(current) {
  dialog(
    "All levels",
    (close) => [
      h(
        "div",
        { class: "all" },
        ...app.state.levels.map(([name, from], i) =>
          h(
            "div",
            { class: `${i <= current ? "reached" : ""}${i === current ? " current" : ""}`, "aria-current": i === current ? "true" : undefined },
            h("span", {}, String(i + 1)),
            h("span", { class: "grow" }, name),
            h("span", {}, i ? `${number(from)} words` : "0"),
          ),
        ),
      ),
      buttons(primary("Done", close)),
    ],
    340,
  );
}

function share(name, words, favoriteWords) {
  dialog(
    "Share your level",
    (close) => {
      const picture = h("canvas", { role: "img", "aria-label": `${name}, ${number(words)} words, spoken` });
      let include = favoriteWords.length > 0;
      const label = cased("Copy Image");
      const draw = () => {
        drawCard(picture, name, words, include ? favoriteWords.slice(0, 3).map(([word]) => word) : []);
        copy.textContent = label;
      };
      const copy = primary(label, async () => {
        const { width, height } = picture;
        const pixels = picture.getContext("2d").getImageData(0, 0, width, height).data;
        await invoke("copy_picture", new Uint8Array(pixels.buffer), { headers: { width: String(width) } });
        copy.textContent = "Copied";
      });
      draw();
      const box = check(
        include,
        (on) => {
          include = on;
          draw();
        },
        "Include my most used words",
      );
      return [picture, favoriteWords.length > 0 && box, buttons(button("Cancel", close), copy)].filter(Boolean);
    },
    380,
  );
}

/** Draws the card at three times its size on screen, so that it stays sharp wherever it is pasted. */
function drawCard(canvas, name, words, favorites) {
  const SCALE = 3;
  const [width, height] = [338, 125];
  canvas.width = width * SCALE;
  canvas.height = height * SCALE;
  const paint = canvas.getContext("2d");
  const style = getComputedStyle(document.documentElement);
  const [lilac, plum] = ["--lilac", "--plum"].map((color) => style.getPropertyValue(color).trim());
  paint.scale(SCALE, SCALE);
  paint.fillStyle = lilac;
  paint.fillRect(0, 0, width, height);
  paint.fillStyle = plum;

  paint.save();
  paint.translate(20, 20);
  paint.scale(0.2122, 0.2122);
  paint.translate(-84, -60);
  const y = new Path2D(LOGO_PATH);
  for (const x of [136, 376]) {
    y.moveTo(x + 42, 110);
    y.arc(x, 110, 42, 0, 7);
  }
  paint.fill(y);
  paint.restore();

  const font = getComputedStyle(document.body).fontFamily;
  const left = 111;
  const room = width - left - 16;
  const write = (text, top, size, weight) => {
    paint.font = `${weight} ${size}px ${font}`;
    paint.fillText(text, left, top, room);
  };
  const top = favorites.length ? 48 : 60;
  write(name, top, 26, 600);
  write(`${number(words)} words, spoken`, top + 22, 14, 400);
  if (favorites.length) write(`Says “${favorites.join("”, “")}” a lot`, top + 50, 14, 400);
}
