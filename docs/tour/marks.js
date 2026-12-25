// Parts of the wordless scenes for the website's articles: the desk with its
// computers, icons, and small cards that travel along a line.
import { easeOut, el, pulse, ramp, svg } from "./lib.js";

/** The wall and the desk of `hero`; `line` is where the desk begins. */
export function room(stage, line) {
  el(stage, "", { inset: 0, background: "linear-gradient(#1b4a6c, #153c59)" });
  if (line) el(stage, "", { left: 0, right: 0, top: line, bottom: 0, background: "linear-gradient(#12364f, #0c283d)", borderTop: "3px solid #2f6187" });
}

/**
 * A computer that stands at `foot`. The numbers are those of its case; the
 * picture is 8 pixels smaller on each side. `active(0..1)` lights its frame.
 */
export function computer(stage, { x, y, w, h, image, laptop, foot = y + h + 24, bar = "menu", position = "50% 50%" }) {
  if (laptop) {
    el(stage, "", { left: x - 14, top: y + h - 2, width: w + 28, height: 13, borderRadius: "3px 3px 11px 11px", background: "linear-gradient(#d3dbdf, #a9b4ba)",
      boxShadow: "0 13px 18px rgb(3 14 24 / .5)" });
    el(stage, "", { left: x + w / 2 - 28, top: y + h - 2, width: 56, height: 5, borderRadius: "0 0 5px 5px", background: "#9fabb1" });
  } else {
    el(stage, "", { left: x + w / 2 - 24, top: y + h - 4, width: 48, height: foot - y - h - 2, background: "linear-gradient(#89969d, #b5bfc5)" });
    el(stage, "", { left: x + w / 2 - 62, top: foot - 8, width: 124, height: 10, borderRadius: 5, background: "#c5ced3", boxShadow: "0 11px 16px rgb(3 14 24 / .55)" });
  }
  const node = el(stage, "screen", { left: x, top: y, width: w, height: h, boxShadow: "0 16px 30px rgb(3 14 24 / .32)" });
  const ring = el(node, "ring", { opacity: 0 });
  const glass = el(node, "glass", { inset: 8, backgroundImage: `url(/wallpapers/${image}.svg)`, backgroundPosition: position });
  if (bar === "menu") {
    const strip = el(glass, "menubar", { height: 13 });
    [[8, 9], [23, 15], [44, 19]].forEach(([left, width]) =>
      el(strip, "", { left, top: 5, width, height: 3, borderRadius: 2, background: "#14283a", opacity: 0.6 }));
  } else if (bar === "task") {
    const strip = el(glass, "taskbar", { height: 18 });
    ["#6cc3bd", "#f2dfb8", "#ffb020", "#dfe7ea"].forEach((background, i) =>
      el(strip, "", { left: `calc(50% + ${(i - 2) * 19 + 4}px)`, top: 4, width: 10, height: 10, borderRadius: 3, background }));
  }
  return { node, glass, active: (a) => (ring.style.opacity = a) };
}

/** A small window without words. */
export function pane(parent, { x, y, w, h, bar = 16, square = false }) {
  const win = el(parent, square ? "win square" : "win", { left: x, top: y, width: w, height: h, borderRadius: square ? 4 : 8 });
  el(win, "bar", { height: bar });
  const dot = bar * 0.34;
  if (square) {
    svg(win, bar * 2, bar, `<path d="M${bar * 0.2} ${bar / 2}h${dot * 1.4} M${bar * 1.2} ${bar / 2 - dot * 0.7}l${dot * 1.4} ${dot * 1.4}m0 ${-dot * 1.4}l${-dot * 1.4} ${dot * 1.4}" stroke="#6b7c88" stroke-width="1.6"/>`)
      .setAttribute("style", "position:absolute;right:2px;top:0");
  } else {
    [0, 1, 2].forEach((i) => el(win, "", { left: dot * 1.4 + i * dot * 1.7, top: (bar - dot) / 2, width: dot, height: dot, borderRadius: dot, background: "#b6c0c5" }));
  }
  return win;
}

/** A line of writing, as a bar. */
export const words = (parent, left, top, width, height = 7, background = "#c3ced5") =>
  el(parent, "", { left, top, width, height, borderRadius: height / 2, background });

/** The keyboard of `hero` from above; `draw(down)` asks for each key by name. */
const ROWS = [
  [["`"], ..."1234567890-=".split("").map((k) => [k]), ["⌫", 1.6]],
  [["⇥", 1.6], ..."QWERTYUIOP[]\\".split("").map((k) => [k])],
  [["⇪", 1.9], ..."ASDFGHJKL;'".split("").map((k) => [k]), ["⏎", 1.7]],
  [["⇧", 2.4], ..."ZXCVBNM,./".split("").map((k) => [k]), ["⇧r", 2.2]],
  [["fn"], ["ctrl"], ["opt"], ["cmd", 1.3], [" ", 6.3], ["cmdr", 1.3], ["optr"], ["←"], ["→"]],
];
export function keyboard(stage, { x, y, w, h, letters = 0 }) {
  const [pad, gap] = [w * 0.022, Math.max(2, w * 0.0095)];
  const body = el(stage, "", { left: x, top: y, width: w, height: h, borderRadius: w * 0.028, background: "linear-gradient(#e0e6e8, #cfd7db)",
    boxShadow: `0 ${w * 0.009}px 0 #a3afb6, 0 ${w * 0.036}px ${w * 0.06}px rgb(3 14 24 / .5)` });
  const height = (h - 2 * pad - 4 * gap) / 5;
  const keys = new Map();
  ROWS.forEach((row, r) => {
    const unit = (w - 2 * pad - gap * (row.length - 1)) / row.reduce((sum, [, size = 1]) => sum + size, 0);
    let left = pad;
    for (const [name, size = 1] of row) {
      const plain = letters && (/^[A-Z0-9]$/.test(name) || name === "-");
      keys.set(name, el(body, "", { left, top: pad + r * (height + gap), width: unit * size, height, borderRadius: Math.min(6, height * 0.2),
        display: "grid", placeItems: "center", fontSize: letters || 1, fontWeight: 650 }, plain ? name : ""));
      left += unit * size + gap;
    }
  });
  return (down = () => false) => {
    for (const [name, node] of keys) {
      const on = down(name);
      node.style.background = on ? "#ffb020" : "#fbfbf9";
      node.style.color = on ? "#0b2a43" : "#7d8e99";
      node.style.boxShadow = on ? "0 0 14px rgb(255 176 32 / .8)" : `0 ${Math.max(1, height * 0.08)}px 0 #b6c0c5`;
      node.style.transform = on ? `translateY(${height * 0.07}px)` : "none";
    }
  };
}

/** The mouse on its mat. `draw([x, y], pressed)`: how far it is moved, -1 to 1. */
export function mouse(stage, { x, y, w, h, size = 74 }) {
  const mat = el(stage, "", { left: x, top: y, width: w, height: h, borderRadius: 14, background: "#0a2438", boxShadow: "inset 0 0 0 1.5px rgb(120 170 200 / .12)" });
  const wide = size * 0.62;
  const body = el(mat, "", { left: (w - wide) / 2, top: (h - size) / 2, width: wide, height: size, borderRadius: `${wide / 2}px ${wide / 2}px ${wide * 0.54}px ${wide * 0.54}px`,
    background: "linear-gradient(#fff, #eceff0)", overflow: "hidden", boxShadow: "0 4px 0 #a3afb6, 0 13px 18px rgb(3 14 24 / .6)" });
  const left = el(body, "", { left: 0, top: 0, width: wide / 2 - 1, height: size * 0.42 });
  el(body, "", { left: wide / 2 - 1, top: 0, width: 2, height: size * 0.42, background: "#c3ccd0" });
  el(body, "", { left: 0, top: size * 0.42, width: wide, height: 2, background: "#c3ccd0" });
  el(body, "", { left: wide / 2 - 3.5, top: size * 0.13, width: 7, height: size * 0.18, borderRadius: 4, background: "#17466b" });
  return ([dx, dy], pressed) => {
    body.style.transform = `translate(${dx * (w - wide - 16) / 2}px, ${dy * (h - size - 10) / 2}px)`;
    left.style.background = pressed ? "#ffb020" : "transparent";
  };
}

/** Icons on a 24 by 24 grid; `c` is the main colour. */
const ICONS = {
  lock: (c) => `<path d="M7.5 11V8a4.5 4.5 0 0 1 9 0v3" fill="none" stroke="${c}" stroke-width="2.6"/><rect x="4.5" y="10.5" width="15" height="11" rx="2.6" fill="${c}"/><path d="M12 14.6v3" stroke="#0b2a43" stroke-width="2.4" stroke-linecap="round"/>`,
  pointer: (c) => `<path d="M6 3.6 L20 9.6 L13.8 12.6 L10.6 19.6Z" fill="${c}" stroke="${c}" stroke-width="2" stroke-linejoin="round"/>`,
  clipboard: (c) => `<rect x="4" y="4.4" width="16" height="17.4" rx="2.6" fill="${c}"/><rect x="6.4" y="7.4" width="11.2" height="11.8" rx="1" fill="#fff"/><rect x="8.4" y="2.2" width="7.2" height="4.6" rx="1.6" fill="#8b9aa5"/><path d="M8.8 11h6.4M8.8 14h6.4M8.8 17h3.6" stroke="${c}" stroke-width="1.6" stroke-linecap="round"/>`,
  check: (c) => `<path d="M5 12.8 L10 17.6 L19.4 7" fill="none" stroke="${c}" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/>`,
  cross: (c) => `<path d="M7 7l10 10M17 7L7 17" fill="none" stroke="${c}" stroke-width="3.2" stroke-linecap="round"/>`,
};
export function icon(parent, name, size, colour, style = {}) {
  const node = svg(parent, size, size, ICONS[name](colour), "0 0 24 24");
  Object.assign(node.style, { position: "absolute", ...style });
  return node;
}

/**
 * A white card with something in the middle, `size` pixels wide. `put` moves
 * its middle to a point.
 */
export function card(stage, size, fill, { height = size, z = 20 } = {}) {
  const node = el(stage, "", { left: 0, top: 0, width: size, height, borderRadius: size * 0.24, background: "#fff", zIndex: z,
    boxShadow: "0 7px 16px rgb(3 14 24 / .42), 0 1px 3px rgb(3 14 24 / .3)" });
  fill(node, size);
  return { node, put([x, y], { scale = 1, opacity = 1 } = {}) {
    node.style.transform = `translate(${x - size / 2}px, ${y - height / 2}px) scale(${scale})`;
    node.style.opacity = opacity;
  } };
}

/** A keycap with a letter, filling a card. */
export function cap(node, size, letter) {
  Object.assign(node.style, { display: "grid", placeItems: "center", color: "#0b2a43", fontWeight: 750, fontSize: `${size * 0.56}px`,
    boxShadow: `0 ${size * 0.1}px 0 #b4c0c7, 0 ${size * 0.24}px 16px rgb(3 14 24 / .42)` });
  node.textContent = letter;
}

/** An svg line on the stage; `at(0..1)` is a point on it. */
export function wire(stage, d, { width = 6, colour = "#cfdde6", dash = "", glow = "", z = 5, opacity = 1 } = {}) {
  const layer = svg(stage, 960, 540, `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${width}" stroke-linecap="round" stroke-dasharray="${dash}"/>`);
  Object.assign(layer.style, { position: "absolute", left: 0, top: 0, zIndex: z, opacity, filter: glow });
  const line = layer.firstChild;
  const length = line.getTotalLength();
  return { layer, line, length, at(s) {
    const { x, y } = line.getPointAtLength(s * length);
    return [x, y];
  } };
}

/** An on/off switch; `draw(0..1)`. */
export function toggle(stage, { x, y, w = 104, h = 56 }) {
  const box = el(stage, "", { left: x - w / 2, top: y - h / 2, width: w, height: h, borderRadius: h / 2, zIndex: 18 });
  const tint = el(box, "", { inset: 0, borderRadius: h / 2, background: "#ffb020", boxShadow: "0 0 26px rgb(255 176 32 / .5)" });
  const tick = icon(box, "check", h * 0.6, "#0b2a43", { left: `${h * 0.24}px`, top: `${h * 0.2}px` });
  const no = icon(box, "cross", h * 0.56, "#c9d6de", { right: `${h * 0.24}px`, top: `${h * 0.22}px` });
  const knob = el(box, "", { left: 5, top: 5, width: h - 10, height: h - 10, borderRadius: h / 2, background: "#fff", boxShadow: "0 3px 7px rgb(3 14 24 / .45)" });
  return (on) => {
    box.style.background = "#4c6475";
    box.style.boxShadow = "0 8px 18px rgb(3 14 24 / .42), inset 0 2px 5px rgb(3 14 24 / .35)";
    tint.style.opacity = on;
    tick.style.opacity = on;
    no.style.opacity = 1 - on;
    knob.style.transform = `translateX(${(w - h) * on}px)`;
  };
}

/** The bright strip between two screens; `draw(t, crossings)`. */
export function seam(stage, { x, y, h }) {
  const node = el(stage, "", { left: x - 3.5, top: y, width: 7, height: h, borderRadius: 4, background: "#ffb020", boxShadow: "0 0 24px #ffb020", zIndex: 12 });
  return (t, times) => (node.style.opacity = Math.max(0, ...times.map((c) => pulse(t, c - 0.14, c + 0.5, 0.15))));
}

/** The times at which `side(t)` changes, and how lit each side is at `t`. */
export function crossings(side, duration) {
  const times = [];
  for (let t = 0.01; t < duration; t += 0.01) if (side(t) !== side(t - 0.01)) times.push(t);
  return { times, lit(t, which) {
    const last = times.filter((c) => c <= t).at(-1);
    const now = side(t) === which;
    if (last === undefined) return now ? 1 : 0;
    const k = ramp(t, last, 0.2);
    return now ? k : side(last - 0.02) === which ? 1 - k : 0;
  } };
}

/** Grows from nothing a little beyond its size and settles. */
export const pop = (t, start, length = 0.4) => {
  const s = ramp(t, start, length);
  return s === 0 ? 0 : easeOut(s) + 0.22 * Math.sin(Math.PI * s) * (1 - s * 0.5);
};

/** Pictures of files, 72 by 78, without names. */
const FILES = {
  photo: () => `<rect x="1" y="10" width="70" height="58" rx="6" fill="#fff" stroke="#d3dade" stroke-width="2"/><svg x="6" y="15" width="60" height="48" viewBox="0 0 640 400" preserveAspectRatio="xMidYMid slice"><rect width="640" height="400" fill="#6cc3bd"/><circle cx="450" cy="115" r="56" fill="#fff8e2"/><path d="M0 230 Q200 170 380 260 T640 230 V400 H0Z" fill="#1f8597"/><path d="M0 300 Q220 250 420 330 T640 310 V400 H0Z" fill="#f2dfb8"/></svg>`,
  poster: () => `<rect x="8" y="2" width="56" height="74" rx="5" fill="#17466b"/><circle cx="36" cy="32" r="16" fill="#ffb020"/><path d="M8 54 Q26 44 40 52 T64 48 V71 a5 5 0 0 1 -5 5 H13 a5 5 0 0 1 -5 -5Z" fill="#d88700"/>`,
  text: () => sheet(`<path d="M18 30h36M18 42h36M18 54h22" stroke="#9fb0bc" stroke-width="4" stroke-linecap="round"/>`),
  table: () => sheet(`<path d="M17 28h38v32h-38z M17 44h38 M36 28v32" fill="none" stroke="#6e9f88" stroke-width="4"/>`),
};
const sheet = (inside) => `<path d="M13 2 H48 L64 18 V71 a5 5 0 0 1 -5 5 H13 a5 5 0 0 1 -5 -5 V7 a5 5 0 0 1 5 -5Z" fill="#fff" stroke="#c3ccd0" stroke-width="2"/>${inside}`;
export function file(parent, kind, width, style = {}) {
  const node = svg(parent, width, width * 78 / 72, FILES[kind](), "0 0 72 78");
  Object.assign(node.style, { position: "absolute", overflow: "visible", ...style });
  return node;
}

/** How far a card is on its way (`s`), fading in and out at the ends. */
export const travel = (t, start, length) => {
  const s = ramp(t, start, length);
  return { s, shown: s > 0 && s < 1 ? Math.min(1, s / 0.12, (1 - s) / 0.12) : 0 };
};
