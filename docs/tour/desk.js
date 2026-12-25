// The desk of the article animations: computers, keyboards and mice, and
// what is on the screens. There are no words in any of it, so one file
// serves every language. Everything is an illustration.
import { clamp, easeOut, el, mix, pulse, ramp, svg } from "./lib.js";

export const AMBER = "#ffb020";
export const NAVY = "#17466b";
const [STEEL, STEEL_LIGHT, GREY] = ["#a9b4ba", "#c5ced3", "#c3ccd0"];

/** stage.js waits for three wallpapers only. */
export async function wallpapers(...names) {
  const images = names.map((name) => Object.assign(new Image(), { src: `/wallpapers/${name}.svg` }));
  await Promise.all(images.map((image) => image.decode()));
  desk.images = images; // keeps them in the cache
}

/** The wall, and from `horizon` on the top of the desk. */
export function desk(stage, horizon) {
  el(stage, "", { inset: 0, background: "radial-gradient(90% 110% at 50% 10%, #24587f 0%, #17405e 60%, #113149 100%)" });
  if (horizon === undefined) return;
  el(stage, "", { left: 0, right: 0, top: horizon, bottom: 0, borderTop: "3px solid #34678c",
    background: "linear-gradient(#17415f 0, #113450 22%, #0b273d 100%)" });
}

/* ---- Movement ---- */

/** Sets off and stops softly, with an even speed in between. */
export function cruise(t, soft = 0.22) {
  const top = 1 / (1 - soft);
  if (t < soft) return (top * t * t) / (2 * soft);
  if (t > 1 - soft) return 1 - (top * (1 - t) ** 2) / (2 * soft);
  return top * (t - soft / 2);
}

/** A line through `points` with round corners; takes 0 to 1. */
export function trace(points, radius = 60) {
  const line = document.createElementNS("http://www.w3.org/2000/svg", "path");
  const near = ([x0, y0], [x1, y1]) => {
    const k = Math.min(radius / Math.hypot(x1 - x0, y1 - y0), 0.5);
    return [mix(x0, x1, k), mix(y0, y1, k)];
  };
  const middle = points.slice(1, -1).map((p, i) => `L${near(p, points[i])} Q${p} ${near(p, points[i + 2])}`);
  line.setAttribute("d", `M${points[0]} ${middle.join(" ")} L${points.at(-1)}`);
  const length = line.getTotalLength();
  return (s) => {
    const { x, y } = line.getPointAtLength(clamp(s) * length);
    return [x, y];
  };
}

/**
 * On which computer the pointer is. `which(x, y)` names it by number;
 * `level(i, t)` is how far computer `i` is lit, and `hops` are the
 * crossings as `[time, from, to]`.
 */
export function follow(move, which, duration) {
  const at = (t) => which(...move(t), t);
  const hops = [];
  for (let t = 0.01; t < duration; t += 0.01) if (at(t) !== at(t - 0.01)) hops.push([t, at(t - 0.01), at(t)]);
  return {
    hops,
    level(i, t) {
      const last = hops.findLast(([time]) => time <= t);
      if (!last) return i === at(0) ? 1 : 0;
      const k = ramp(t, last[0], 0.2);
      return i === last[2] ? k : i === last[1] ? 1 - k : 0;
    },
  };
}

/** The shared edge of computers `a` and `b`, which lights up at a crossing. */
export function seam(stage, { x, y, w, h, glow = 24 }, hops, a, b) {
  const node = el(stage, "", { left: x, top: y, width: w, height: h, borderRadius: 4, background: AMBER, boxShadow: `0 0 ${glow}px ${AMBER}`, zIndex: 20 });
  const times = hops.filter(([, from, to]) => (from === a && to === b) || (from === b && to === a)).map(([t]) => t);
  return (t) => (node.style.opacity = clamp(Math.max(0, ...times.map((c) => pulse(t, c - 0.14, c + 0.42, 0.14)))));
}

/* ---- Computers ---- */

/**
 * A computer whose screen is at `x, y`. `shape` is "laptop", "monitor" or
 * nothing for the bare screen, and `foot` the height at which it stands on
 * the desk. `system` decides what the desktop looks like: a bar
 * at the top ("mac"), at the bottom ("pc"), or a dark one ("linux").
 * `glow` is how far its light reaches when the pointer is on it.
 */
export function computer(stage, { x, y, w, h, image, system, shape, foot, frame = 9, glow = 34 }) {
  const root = el(stage, "", { left: x, top: y, width: w, height: h });
  const shadow = "0 14px 20px rgb(3 14 24 / .5)";
  if (shape === "laptop") {
    el(root, "", { left: -15, top: h - 2, width: w + 30, height: 14, borderRadius: "3px 3px 12px 12px", background: `linear-gradient(#dbe2e5, ${STEEL})`, boxShadow: shadow });
    el(root, "", { left: w / 2 - 30, top: h - 2, width: 60, height: 5, borderRadius: "0 0 5px 5px", background: "#93a0a7" });
  } else if (shape) {
    el(root, "", { left: w / 2 - 26, top: h - 4, width: 52, height: foot - y - h - 2, background: `linear-gradient(#7f8d95, ${STEEL})` });
    el(root, "", { left: w * 0.32, top: foot - y - 8, width: w * 0.36, height: 11, borderRadius: 6, background: `linear-gradient(#dbe2e5, ${STEEL_LIGHT})`, boxShadow: shadow });
  }
  const screen = el(root, "screen", { inset: 0, boxShadow: "0 10px 26px rgb(3 14 24 / .45), inset 0 0 0 1px rgb(255 255 255 / .1)" });
  const glass = el(screen, "glass", { inset: `${frame}px`, backgroundImage: `url(/wallpapers/${image}.svg)` });
  const ring = el(screen, "ring", { boxShadow: `0 0 ${glow}px rgb(255 176 32 / .45)` });
  bar(glass, system, w);
  return {
    root, glass, width: w - 2 * frame, height: h - 2 * frame,
    active(a) { ring.style.opacity = a; },
  };
}

function bar(glass, system, w) {
  const k = clamp(w / 440, 0.62, 1);
  if (system === "pc") {
    const row = el(glass, "taskbar", { height: 32 * k });
    ["#6cc3bd", "#f2dfb8", AMBER, "#dfe7ea"].forEach((background, i) =>
      el(row, "", { left: `calc(50% + ${(i - 2) * 32 * k + 7 * k}px)`, top: 7 * k, width: 18 * k, height: 18 * k, borderRadius: 4 * k, background }));
  } else if (system === "mac") {
    const row = el(glass, "menubar", { height: 22 * k });
    [[14, 14], [38, 28], [76, 36]].forEach(([left, width]) => dash(row, left * k, 9 * k, width * k, 5 * k));
    dash(row, `calc(100% - ${46 * k}px)`, 9 * k, 34 * k, 5 * k);
  } else if (system === "linux") {
    const row = el(glass, "", { left: 0, right: 0, top: 0, height: 22 * k, background: "rgb(16 14 32 / .82)" });
    [0, 1, 2, 3].forEach((i) => el(row, "", { left: (12 + i * 17) * k, top: 6.5 * k, width: 9 * k, height: 9 * k, borderRadius: 9, background: i ? "#6d6a8c" : "#8fe0b0" }));
    el(row, "", { right: 12 * k, top: 8.5 * k, width: 44 * k, height: 5 * k, borderRadius: 3, background: "#a9a6c4" });
  }
}

const dash = (parent, left, top, width, height) =>
  el(parent, "", { left, top, width, height, borderRadius: height / 2, background: "#14283a", opacity: 0.6 });

/* ---- Programs ---- */

/** A window; `system` decides where its buttons are. Without `head` it has none. */
export function windowOn(glass, { x, y, w, h, system = "mac", head = 24 }) {
  const dark = system === "linux";
  const win = el(glass, system === "mac" ? "win" : "win square", { left: x, top: y, width: w, height: h });
  if (dark) Object.assign(win.style, { background: "#171529", boxShadow: "0 0 0 1.5px #6f63b8, 0 8px 20px rgb(4 6 20 / .5)" });
  else if (head) {
    el(win, "bar", { height: head });
    const size = head * 0.36;
    if (system === "mac") [0, 1, 2].forEach((i) => el(win, "", { left: 10 + i * size * 1.6, top: (head - size) / 2, width: size, height: size, borderRadius: size, background: "#b6c0c5" }));
    else svg(win, 44, head, `<path d="M4 ${head / 2}h9 M25 ${head / 2 - 5}l10 10M35 ${head / 2 - 5}l-10 10" stroke="#6b7c88" stroke-width="2" stroke-linecap="round"/>`)
      .setAttribute("style", "position:absolute;right:2px;top:0");
  }
  return win;
}

/** A line of blocks in place of words. */
export function words(parent, { x, y, widths, size = 9, gap = 6, color = "#9fb0bc" }) {
  let left = x;
  return widths.map((width) => {
    const node = el(parent, "", { left, top: y, width, height: size, borderRadius: size / 2.4, background: color });
    left += width + gap;
    return node;
  });
}

/**
 * Blocks that grow while something is typed. `pattern` is the length of
 * each word; `draw(count)` shows that many characters, `caret` where the
 * next one goes.
 */
export function typed(parent, { x, y, pattern, size = 12, step = 9, gap = 7, color = NAVY }) {
  const blocks = pattern.map(() => el(parent, "", { top: y, height: size, borderRadius: size / 3, background: color }));
  const caret = el(parent, "", { top: y - 5, width: 2.5, height: size + 10, background: color });
  return (count, blink) => {
    let [left, rest] = [x, count];
    blocks.forEach((block, i) => {
      const n = clamp(rest, 0, pattern[i]);
      Object.assign(block.style, { left: `${left}px`, width: `${n * step}px`, opacity: n ? 1 : 0 });
      if (n) left += n * step + (rest > pattern[i] ? gap : 0);
      rest -= pattern[i] + 1; // the space after the word
    });
    caret.style.left = `${left + 3}px`;
    caret.style.opacity = blink ? 1 : 0;
  };
}

/** A list; `tick(i, amount)` checks a line off. */
export function list(win, { x, y, rows, step = 30, box = 18, color = NAVY }) {
  const ticks = rows.map((widths, i) => {
    const top = y + i * step;
    el(win, "", { left: x, top, width: box, height: box, borderRadius: 5, border: "2px solid #9fb0bc" });
    const on = el(win, "", { left: x, top, width: box, height: box, borderRadius: 5, background: color });
    svg(on, box, box, `<path d="M4.5 9.5 L8 13 L13.5 6" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>`, "0 0 18 18");
    const line = words(win, { x: x + box + 11, y: top + box / 2 - 4.5, widths });
    const tick = (a) => {
      on.style.opacity = a;
      on.style.transform = `scale(${mix(0.5, 1, easeOut(a))})`;
      line.forEach((block) => (block.style.opacity = mix(1, 0.45, a)));
    };
    tick(0);
    return tick;
  });
  return (i, a) => ticks[i](a);
}

/** Lines of a terminal: a prompt and coloured blocks. */
export function shell(win, { x, y, rows, step = 17, size = 7 }) {
  rows.forEach(([prompt, ...blocks], i) => {
    const top = y + i * step;
    if (prompt) chevron(win, x, top, size);
    let left = x + (prompt ? size * 2 : 0);
    for (const [width, color] of blocks) {
      el(win, "", { left, top, width, height: size, borderRadius: size / 2.4, background: color });
      left += width + 5;
    }
  });
}

export function chevron(win, x, y, size, color = "#8fe0b0") {
  svg(win, size * 1.4, size * 1.4, `<path d="M2 1.5 L8 6 L2 10.5" fill="none" stroke="${color}" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>`, "0 0 12 12")
    .setAttribute("style", `position:absolute;left:${x}px;top:${y - size * 0.2}px`);
}

/** Columns of a chart, `values` from 0 to 1. */
export function chart(win, { x, y, w, h, values, colors = [NAVY, "#6cc3bd"] }) {
  const step = w / values.length;
  values.forEach((v, i) => el(win, "", { left: x + i * step, top: y + h * (1 - v), width: step * 0.66, height: h * v, borderRadius: "3px 3px 0 0", background: colors[i % colors.length] }));
  el(win, "", { left: x - 3, top: y + h, width: w + 2, height: 2.5, background: GREY });
}

/** A picture in a window of its own. */
export function photo(win, image, head = 24) {
  el(win, "", { left: 0, right: 0, top: head, bottom: 0, backgroundImage: `url(/wallpapers/${image}.svg)`, backgroundSize: "cover", backgroundPosition: "50% 60%" });
}

/* ---- Keyboard and mouse ---- */

const ROWS = [
  [["`"], ..."1234567890-=".split("").map((k) => [k]), ["⌫", 1.6]],
  [["⇥", 1.6], ..."QWERTYUIOP[]\\".split("").map((k) => [k])],
  [["⇪", 1.9], ..."ASDFGHJKL;'".split("").map((k) => [k]), ["⏎", 1.7]],
  [["⇧", 2.4], ..."ZXCVBNM,./".split("").map((k) => [k]), ["⇧r", 2.2]],
  [["fn"], ["ctrl"], ["opt"], ["cmd", 1.3], [" ", 6.3], ["cmdr", 1.3], ["optr"], ["←"], ["→"]],
];
export const KEYBOARD = { w: 540, h: 168 };

/** `draw(down)` colours the keys for which `down(name)` is true. */
export function keyboard(parent, { x, y, scale = 1, dark = false }) {
  const look = dark ? { body: "#33434f", edge: "#1d2a34", key: "#4b5d69", side: "#2a3843", letter: "#c3ccd0" }
    : { body: "#d9dfe2", edge: STEEL, key: "#fbfbf9", side: "#b6c0c5", letter: "#7d8e99" };
  const node = el(parent, "", { left: x, top: y, width: KEYBOARD.w, height: KEYBOARD.h, borderRadius: 16, background: look.body,
    boxShadow: `0 6px 0 ${look.edge}, 0 24px 34px rgb(3 14 24 / .5)`, transform: `scale(${scale})`, transformOrigin: "0 0" });
  const keys = new Map();
  const [pad, gap, height] = [12, 5, 24.8];
  ROWS.forEach((row, r) => {
    const units = row.reduce((sum, [, size = 1]) => sum + size, 0);
    const unit = (KEYBOARD.w - 2 * pad - gap * (row.length - 1)) / units;
    let left = pad;
    for (const [name, size = 1] of row) {
      keys.set(name, el(node, "", { left, top: pad + r * (height + gap), width: unit * size, height, borderRadius: 5, display: "grid", placeItems: "center",
        fontSize: 13, fontWeight: 650, color: look.letter }, /^[A-Z0-9]$/.test(name) ? name : ""));
      left += unit * size + gap;
    }
  });
  const draw = (down) => {
    for (const [name, key] of keys) {
      const on = down(name);
      key.style.background = on ? AMBER : look.key;
      key.style.boxShadow = on ? "0 0 14px rgb(255 176 32 / .8)" : `0 2px 0 ${look.side}`;
      key.style.transform = on ? "translateY(2px)" : "none";
    }
  };
  draw(() => false);
  return { node, draw };
}

/**
 * Typing `keys` one after the other between `start` and `end`. `count(t)` is
 * how many have been typed, `down(t)` what the keyboard has to show.
 */
export function strokes(keys, start, end) {
  const each = (end - start) / keys.length;
  const times = keys.map((_, i) => start + i * each);
  return {
    count: (t) => times.filter((s) => s + 0.03 <= t).length,
    down: (t) => (name) => times.some((s, i) => keys[i] === name && t >= s && t < s + Math.max(0.13, each * 0.95)),
  };
}

/** An ordinary mouse, 62 by 100, inside a `parent` that places it. */
export function mouse(parent, { x = 0, y = 0, dark = false } = {}) {
  const body = el(parent, "", { left: x, top: y, width: 62, height: 100, borderRadius: "31px 31px 34px 34px", overflow: "hidden",
    background: dark ? "linear-gradient(100deg, #5a6d79, #3b4c57)" : "linear-gradient(100deg, #ffffff, #e9edee)",
    boxShadow: `0 5px 0 ${dark ? "#1d2a34" : STEEL}, 0 16px 22px rgb(3 14 24 / .55)` });
  const line = dark ? "#2a3843" : GREY;
  const left = el(body, "", { left: 0, top: 0, width: 30, height: 42 });
  el(body, "", { left: 30, top: 0, width: 2, height: 42, background: line });
  el(body, "", { left: 0, top: 42, width: 62, height: 2, background: line });
  el(body, "", { left: 27, top: 12, width: 8, height: 18, borderRadius: 4, background: dark ? "#c3ccd0" : NAVY });
  return { node: body, press(on) { left.style.background = on ? AMBER : "transparent"; } };
}

/**
 * A mouse on a mat that follows the pointer: `draw(at, clicking)` with the
 * place of the pointer on a stage of 960 by `reach`.
 */
export function mouseOnMat(parent, { x, y, w, h, scale = 1, reach = 330 }) {
  const mat = el(parent, "", { left: x, top: y, width: w, height: h, borderRadius: 18, background: "#0a2439", boxShadow: "inset 0 0 0 2px #1a4463" });
  const { node, press } = mouse(mat);
  node.style.transformOrigin = "0 0";
  const [mw, mh] = [62 * scale, 106 * scale];
  return {
    mat, node,
    draw([px, py], clicking = false) {
      const [u, v] = [clamp(px / 960), clamp(py / reach)];
      node.style.transform = `translate(${mix(12, w - 12 - mw, u)}px, ${mix(8, h - 10 - mh, v)}px) scale(${scale})`;
      press(clicking);
    },
  };
}

/** Cables: `lines` are SVG paths in stage pixels. */
export function cables(stage, lines, { color = "#0a1c2b", light = "#3d5a6e", width = 7 } = {}) {
  const node = svg(stage, 960, 540, lines.map((d) =>
    `<path d="${d}" fill="none" stroke="rgb(3 14 24 / .35)" stroke-width="${width}" stroke-linecap="round" transform="translate(0 5)"/>
     <path d="${d}" fill="none" stroke="${color}" stroke-width="${width}" stroke-linecap="round"/>
     <path d="${d}" fill="none" stroke="${light}" stroke-width="${width * 0.3}" stroke-linecap="round" transform="translate(0 -1)"/>`).join(""));
  Object.assign(node.style, { position: "absolute", left: 0, top: 0 });
  return node;
}

/** Whether one of `clicks` is being held down at `t`. */
export const held = (t, clicks) => clicks.some((c) => t >= c && t < c + 0.16);

/** The scale and place of something that moves: `[x, y, scale, turn]`. */
export function place(node, [x, y, scale = 1, turn = 0]) {
  node.style.transform = `translate(${x}px, ${y}px) scale(${scale}) rotate(${turn}deg)`;
}
