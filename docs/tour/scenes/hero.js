// One keyboard and mouse, three computers. Everything here is an
// illustration; no RoamKey window is shown.
import { clamp, easeOut, el, mix, path, pointer, pulse, ramp, svg } from "../lib.js";

const TEXT = {
  en: { title: "One keyboard and mouse. All your computers.", ask: "Lunch at noon?", reply: "On my way!",
    keys: [["O"], ["N"], [" "], ["M"], ["Y"], [" "], ["W"], ["A"], ["Y"], ["1", "⇧"]],
    notes: "Today", items: ["Sketch the poster", "Send the invoice", "Call the printer"], song: "Slow Morning" },
  zh: { title: "一套键鼠，控制你所有的电脑", ask: "中午一起吃饭？", reply: "好，马上来",
    // Typed with pinyin: hao , ma shang lai
    keys: [["H", "A", "O"], [","], ["M", "A"], ["S", "H", "A", "N", "G"], ["L", "A", "I"]],
    notes: "今天", items: ["画海报草图", "把账单发出去", "给打印店打电话"], song: "慢慢的早晨" },
};

const DURATION = 11.4;
const HOME = [700, 292];
const FIELD = [1030, 340];
const PLAY = [156, 360];
const CLICK_FIELD = 2.15;
const TYPE = [2.6, 4.5];
const ENTER = 4.85;
const CLICK_PLAY = 7.35;
const move = path([
  [0, ...HOME], [0.7, ...HOME], [2.0, ...FIELD, -26], [2.45, ...FIELD], [2.9, FIELD[0] + 112, FIELD[1] + 6, 4],
  [5.4, FIELD[0] + 112, FIELD[1] + 6], [7.2, ...PLAY, 34], [9.6, ...PLAY], [DURATION - 0.25, ...HOME, -22], [DURATION, ...HOME],
]);

const SCREENS = [
  { name: "MacBook", x: 52, y: 190, w: 344, h: 222, image: "macbook", laptop: true },
  { name: "Studio Mac", x: 414, y: 126, w: 452, h: 286, image: "studio" },
  { name: "Office PC", x: 884, y: 176, w: 344, h: 226, image: "office" },
];
const EDGES = [405, 875];

const ROWS = [
  [["`"], ["1"], ["2"], ["3"], ["4"], ["5"], ["6"], ["7"], ["8"], ["9"], ["0"], ["-"], ["="], ["⌫", 1.6]],
  [["⇥", 1.6], ..."QWERTYUIOP[]\\".split("").map((k) => [k])],
  [["⇪", 1.9], ..."ASDFGHJKL;'".split("").map((k) => [k]), ["⏎", 1.7]],
  [["⇧", 2.4], ..."ZXCVBNM,./".split("").map((k) => [k]), ["⇧r", 2.2]],
  [["fn"], ["ctrl"], ["opt"], ["cmd", 1.3], [" ", 6.3], ["cmdr", 1.3], ["optr"], ["←"], ["→"]],
];

function drawKeyboard(stage) {
  const [x, y, w, h] = [330, 530, 540, 168];
  const body = el(stage, "", { left: x, top: y, width: w, height: h, borderRadius: 16, background: "#d9dfe2",
    boxShadow: "0 5px 0 #a9b4ba, 0 22px 34px rgb(3 14 24 / .5)" });
  const keys = new Map();
  const [pad, gap, height] = [12, 5, 24.8];
  ROWS.forEach((row, r) => {
    const units = row.reduce((sum, [, size = 1]) => sum + size, 0);
    const unit = (w - 2 * pad - gap * (row.length - 1)) / units;
    let left = pad;
    for (const [name, size = 1] of row) {
      keys.set(name, el(body, "", { left, top: pad + r * (height + gap), width: unit * size, height, borderRadius: 5,
        display: "grid", placeItems: "center", fontSize: 12, fontWeight: 600, color: "#7d8e99" }, /^[A-Z0-9]$/.test(name) ? name : ""));
      left += unit * size + gap;
    }
  });
  return (down) => {
    for (const [name, node] of keys) {
      const on = down(name);
      node.style.background = on ? "#ffb020" : "#fbfbf9";
      node.style.boxShadow = on ? "0 0 14px rgb(255 176 32 / .8)" : "0 2px 0 #b6c0c5";
      node.style.transform = on ? "translateY(2px)" : "none";
    }
  };
}

function drawMouse(stage) {
  const mat = el(stage, "", { left: 916, top: 524, width: 214, height: 178, borderRadius: 18, background: "#0d2c44" });
  const body = el(mat, "", { width: 62, height: 100, borderRadius: "31px 31px 34px 34px", background: "#fbfbf9", overflow: "hidden",
    boxShadow: "0 5px 0 #a9b4ba, 0 16px 22px rgb(3 14 24 / .55)" });
  const left = el(body, "", { left: 0, top: 0, width: 30, height: 42 });
  el(body, "", { left: 30, top: 0, width: 2, height: 42, background: "#c3ccd0" });
  el(body, "", { left: 0, top: 42, width: 62, height: 2, background: "#c3ccd0" });
  el(body, "", { left: 27, top: 12, width: 8, height: 18, borderRadius: 4, background: "#17466b" });
  return ([x, y], click) => {
    body.style.transform = `translate(${76 + (x - 640) * 0.12}px, ${38 + (y - 320) * 0.16}px)`;
    left.style.background = click ? "#ffb020" : "transparent";
  };
}

function drawScreen(stage, s) {
  if (s.laptop) {
    el(stage, "", { left: s.x - 17, top: s.y + s.h - 2, width: s.w + 34, height: 15, borderRadius: "3px 3px 12px 12px", background: "#c5ced3",
      boxShadow: "0 14px 20px rgb(3 14 24 / .5)" });
    el(stage, "", { left: s.x + s.w / 2 - 34, top: s.y + s.h - 2, width: 68, height: 5, borderRadius: "0 0 5px 5px", background: "#9fabb1" });
  } else {
    el(stage, "", { left: s.x + s.w / 2 - 28, top: s.y + s.h - 4, width: 56, height: 446 - s.y - s.h, background: "#a9b4ba" });
    el(stage, "", { left: s.x + s.w / 2 - 76, top: 436, width: 152, height: 11, borderRadius: 6, background: "#c5ced3",
      boxShadow: "0 12px 18px rgb(3 14 24 / .5)" });
  }
  const screen = el(stage, "screen", { left: s.x, top: s.y, width: s.w, height: s.h });
  const ring = el(screen, "ring");
  const glass = el(screen, "glass", { backgroundImage: `url(/wallpapers/${s.image}.svg)` });
  const plate = el(stage, "", { left: s.x + s.w / 2 - 110, top: 462, width: 220, height: 40, borderRadius: 12, display: "grid", placeItems: "center",
    fontSize: 23, fontWeight: 700 }, s.name);
  return { glass, active(a) {
    ring.style.opacity = a;
    plate.style.background = `rgb(255 176 32 / ${a})`;
    plate.style.color = a > 0.5 ? "#0b2a43" : "#cfdde6";
  } };
}

function drawNotes(glass, text) {
  const bar = el(glass, "menubar", { height: 18 });
  [12, 34, 62].forEach((left, i) => el(bar, "", { left, top: 7, width: [12, 20, 26][i], height: 4, borderRadius: 2, background: "#14283a", opacity: 0.6 }));
  el(bar, "", { right: 12, top: 7, width: 30, height: 4, borderRadius: 2, background: "#14283a", opacity: 0.6 });
  const win = el(glass, "win", { left: 34, top: 44, width: 234, height: 192 });
  el(win, "bar", { height: 26 });
  [0, 1, 2].forEach((i) => el(win, "", { left: 11 + i * 14, top: 9, width: 8, height: 8, borderRadius: 4, background: "#b6c0c5" }));
  el(win, "", { left: 18, top: 38, fontSize: 21, fontWeight: 750 }, text.notes);
  text.items.forEach((item, i) => {
    el(win, "", { left: 18, top: 78 + i * 36, width: 18, height: 18, borderRadius: 5, border: i ? "2px solid #9fb0bc" : "none", background: i ? "none" : "#17466b" });
    if (!i) svg(win, 18, 18, `<path d="M4.5 9.5 L8 13 L13.5 6" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`)
      .setAttribute("style", "position:absolute;left:18px;top:78px");
    el(win, "", { left: 46, top: 76 + i * 36, fontSize: 17, whiteSpace: "nowrap", opacity: i ? 1 : 0.5 }, item);
  });
}

function drawChat(glass, text) {
  const bar = el(glass, "taskbar", { height: 24 });
  [0, 1, 2, 3].forEach((i) => el(bar, "", { left: 116 + i * 25, top: 6, width: 13, height: 13, borderRadius: 3, background: ["#6cc3bd", "#f2dfb8", "#ffb020", "#dfe7ea"][i] }));
  const win = el(glass, "win square", { left: 14, top: 6, width: 296, height: 170 });
  el(win, "bar", { height: 22 });
  svg(win, 40, 22, `<path d="M8 11h8 M24 7l8 8M32 7l-8 8" stroke="#6b7c88" stroke-width="1.6"/>`).setAttribute("style", "position:absolute;right:4px;top:0");
  el(win, "", { left: 12, top: 29, padding: "4px 12px 6px", borderRadius: "12px 12px 12px 3px", background: "#e7ecef", fontSize: 21 }, text.ask);
  const sent = el(win, "", { right: 12, top: 73, padding: "4px 12px 6px", borderRadius: "12px 12px 3px 12px", background: "#17466b", color: "#fff", fontSize: 21 }, text.reply);
  const field = el(win, "", { left: 12, right: 12, bottom: 8, height: 40, borderRadius: 8, background: "#fff" });
  const typed = el(field, "", { left: 11, top: 6, fontSize: 23, lineHeight: 1.2, whiteSpace: "pre" });
  const caret = el(field, "", { top: 8, width: 2.5, height: 24, background: "#17466b" });
  return (t, count) => {
    const focus = t >= CLICK_FIELD && t < 5.6;
    field.style.boxShadow = focus ? "inset 0 0 0 2.5px #ffb020" : "inset 0 0 0 1.5px #c3ccd0";
    typed.textContent = t < ENTER ? text.reply.slice(0, count) : "";
    caret.style.left = `${11 + typed.offsetWidth + 1}px`;
    caret.style.opacity = focus && (t < TYPE[0] || t > TYPE[1] + 0.3 ? (t * 1.6) % 1 < 0.6 : true) ? 1 : 0;
    const shown = easeOut(ramp(t, ENTER, 0.25)) * (1 - ramp(t, DURATION - 0.9, 0.5));
    sent.style.opacity = shown;
    sent.style.transform = `translateY(${(1 - shown) * 14}px)`;
  };
}

function drawPlayer(glass, text) {
  const bar = el(glass, "menubar", { height: 14 });
  [10, 28].forEach((left) => el(bar, "", { left, top: 5, width: 14, height: 4, borderRadius: 2, background: "#14283a", opacity: 0.6 }));
  const win = el(glass, "win", { left: 52, top: 62, width: 224, height: 118 });
  const cover = el(win, "", { left: 14, top: 14, width: 44, height: 44, borderRadius: 7, backgroundImage: "url(/wallpapers/studio.svg)", backgroundSize: "cover" });
  cover.style.backgroundPosition = "75% 50%";
  el(win, "", { left: 70, top: 14, fontSize: 17, fontWeight: 700, whiteSpace: "nowrap" }, text.song);
  const bars = [...Array(12).keys()].map((i) => el(win, "", { left: 70 + i * 11, top: 40, width: 6, height: 16, borderRadius: 3, background: "#3a725f", transformOrigin: "50% 100%" }));
  const track = el(win, "", { left: 66, right: 16, top: 88, height: 5, borderRadius: 3, background: "#dbe2e5" });
  const done = el(track, "", { left: 0, top: 0, height: 5, borderRadius: 3, background: "#3a725f" });
  const button = el(win, "", { left: 14, top: 70, width: 40, height: 40, borderRadius: 20, background: "#1c4a42" });
  const icons = [`<path d="M16 12.5 L28.5 20 L16 27.5Z" fill="#fff"/>`, `<path d="M15.5 13v14M24.5 13v14" stroke="#fff" stroke-width="4.5" stroke-linecap="round"/>`].map((d) => svg(button, 40, 40, d));
  icons.forEach((i) => (i.style.position = "absolute"));
  return (t) => {
    const on = t >= CLICK_PLAY + 0.08 ? 1 - ramp(t, DURATION - 0.9, 0.4) : 0;
    icons[0].style.opacity = 1 - on;
    icons[1].style.opacity = on;
    done.style.width = `${18 + (t >= CLICK_PLAY ? (t - CLICK_PLAY) * 9 : 0) * on}px`;
    bars.forEach((b, i) => {
      const beat = 0.55 + 0.45 * Math.sin(t * (7 + (i % 4) * 1.7) + i * 1.9);
      b.style.transform = `scaleY(${mix(0.22, beat, on)})`;
    });
  };
}

export default async function ({ stage, lang }) {
  const text = TEXT[lang];
  el(stage, "", { left: 0, right: 0, top: 0, height: 446, background: "#17405e" });
  el(stage, "", { left: 0, right: 0, top: 440, bottom: 0, background: "#0f3049", borderTop: "3px solid #2a587a" });
  el(stage, "", { left: 0, right: 0, top: 30, textAlign: "center", fontSize: lang === "zh" ? 48 : 46, fontWeight: 750, letterSpacing: "-.015em" }, text.title);
  const screens = SCREENS.map((s) => drawScreen(stage, s));
  const player = drawPlayer(screens[0].glass, text);
  drawNotes(screens[1].glass, text);
  const chat = drawChat(screens[2].glass, text);
  const edges = EDGES.map((x) => el(stage, "", { left: x - 3, top: 200, width: 6, height: 200, borderRadius: 3, background: "#ffb020", boxShadow: "0 0 22px #ffb020" }));
  const keyboard = drawKeyboard(stage);
  const mouse = drawMouse(stage);
  const arrow = pointer(stage, 50);

  // When each key goes down, and after which one a character appears.
  const strokes = [];
  const total = text.keys.flat().filter((k) => k !== "⇧").length;
  const shown = [];
  let n = 0;
  for (const keys of text.keys) {
    for (const key of keys) {
      strokes.push([mix(...TYPE, (key === "⇧" ? n - 1 : n) / total), key]);
      if (key !== "⇧") n++;
    }
    shown.push(mix(...TYPE, (n - 1) / total) + 0.04);
  }
  strokes.push([ENTER - 0.05, "⏎"]);
  const press = Math.max(0.13, (TYPE[1] - TYPE[0]) / total);

  // Which screen the pointer is on, eased while it crosses an edge.
  const where = (t) => { const [x] = move(t); return x < EDGES[0] ? 0 : x < EDGES[1] ? 1 : 2; };
  const crossings = [];
  for (let t = 0.02; t < DURATION; t += 0.01) if (where(t) !== where(t - 0.01)) crossings.push([t, Math.min(where(t), where(t - 0.01))]);

  return {
    duration: DURATION, poster: 4.7, seamless: true,
    render(t) {
      const at = move(t);
      const clicks = [CLICK_FIELD, CLICK_PLAY];
      const clicking = clicks.some((c) => t >= c && t < c + 0.16);
      screens.forEach((s, i) => {
        const since = Math.max(-9, ...crossings.filter(([c]) => c <= t).map(([c]) => c));
        const before = where(Math.max(0, since - 0.02));
        const now = where(t);
        const k = since < 0 ? 1 : ramp(t, since, 0.2);
        s.active(i === now ? k : i === before ? 1 - k : 0);
      });
      edges.forEach((edge, i) => {
        const near = crossings.filter(([, e]) => e === i).map(([c]) => pulse(t, c - 0.12, c + 0.5, 0.15));
        edge.style.opacity = clamp(Math.max(0, ...near));
      });
      player(t);
      chat(t, shown.filter((s) => s <= t).length);
      keyboard((name) => strokes.some(([s, key]) => key === name && t >= s && t < s + press));
      mouse(at, clicking);
      arrow.draw(t, at, { clicks });
    },
  };
}
