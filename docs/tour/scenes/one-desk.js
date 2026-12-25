// A desk with three computers and three sets of keyboard and mouse. Two
// sets leave, and the pointer visits all three computers with the last one.
import { el, glide, mix, path, pointer, ramp, svg } from "../lib.js";
import { AMBER, cables, chart, computer, desk, follow, keyboard, list, mouse, NAVY, photo, place, seam, shell, wallpapers, windowOn, words } from "../desk.js";

const DURATION = 8.8;
const LEAVE = 1.05;
const RETURN = 7.35;
const HOME = [520, 172];
const move = path([
  [0, ...HOME], [2.65, ...HOME], [3.6, 176, 168, 26], [3.95, 176, 168], [5.55, 800, 150, -34], [5.95, 800, 150], [6.95, ...HOME, 18], [DURATION, ...HOME],
]);
/** 0 with everything on the desk, 1 with one set only. */
const tidy = (t, delay = 0) => glide(ramp(t, LEAVE + delay, 0.8)) * (1 - glide(ramp(t, RETURN + 0.3 - delay * 0.5, 0.7)));

function cup(stage) {
  const node = svg(stage, 130, 130, `<circle cx="65" cy="65" r="56" fill="#dbe2e5"/><circle cx="65" cy="65" r="44" fill="#c5ced3"/>
    <path d="M94 84 l22 15" stroke="#fbfbf9" stroke-width="13" stroke-linecap="round"/><circle cx="65" cy="65" r="37" fill="#fbfbf9"/><circle cx="65" cy="65" r="29" fill="#6b3f22"/>
    <path d="M65 44c10 7 14 17 0 29c-14-12-10-22 0-29Z" fill="#e8c79a"/><path d="M42 58a25 25 0 0 1 12-14" fill="none" stroke="#a5683f" stroke-width="4" stroke-linecap="round"/>`);
  Object.assign(node.style, { position: "absolute", left: 0, top: 0, filter: "drop-shadow(0 10px 10px rgb(3 14 24 / .45))" });
  return node;
}

function plant(stage) {
  const leaf = (turn, size, fill) => `<path d="M65 65 C${65 - 18 * size} ${65 - 24 * size} ${65 - 12 * size} ${65 - 50 * size} 65 ${65 - 58 * size} C${65 + 12 * size} ${65 - 50 * size} ${65 + 18 * size} ${65 - 24 * size} 65 65Z" fill="${fill}" transform="rotate(${turn} 65 65)"/>`;
  const node = svg(stage, 130, 130, `<circle cx="65" cy="65" r="44" fill="#d9774f"/><circle cx="65" cy="65" r="35" fill="#4b2f24"/>
    ${[0, 60, 120, 180, 240, 300].map((a) => leaf(a, 1, "#3f8f6d")).join("")}${[30, 90, 150, 210, 270, 330].map((a) => leaf(a, 0.72, "#6cc39a")).join("")}<circle cx="65" cy="65" r="7" fill="#c9efd9"/>`);
  Object.assign(node.style, { position: "absolute", left: 0, top: 0, filter: "drop-shadow(0 10px 10px rgb(3 14 24 / .45))" });
  return node;
}

export default async function ({ stage }) {
  await wallpapers("meadow", "studio", "harbor", "dunes");
  desk(stage, 246);
  const laptop = computer(stage, { x: 30, y: 44, w: 278, h: 186, image: "meadow", system: "mac", shape: "laptop" });
  const middle = computer(stage, { x: 328, y: 14, w: 304, h: 204, image: "studio", system: "pc", shape: "monitor", foot: 260 });
  const right = computer(stage, { x: 652, y: 26, w: 294, h: 194, image: "night", system: "linux", shape: "monitor", foot: 258 });
  const screens = [laptop, middle, right];
  const notes = windowOn(laptop.glass, { x: 22, y: 32, w: 146, h: 112, head: 18 });
  const tick = list(notes, { x: 14, y: 30, rows: [[44, 40], [62], [36, 44]], step: 26, box: 17 });
  tick(0, 1);
  photo(windowOn(laptop.glass, { x: 150, y: 54, w: 92, h: 76, head: 18 }), "dunes", 18);
  const report = windowOn(middle.glass, { x: 24, y: 18, w: 176, h: 124, system: "pc", head: 20 });
  words(report, { x: 14, y: 32, widths: [70], size: 10, color: NAVY });
  chart(report, { x: 16, y: 52, w: 144, h: 54, values: [0.4, 0.7, 0.5, 0.85, 0.66, 1] });
  const term = windowOn(right.glass, { x: 84, y: 28, w: 174, h: 118, system: "linux" });
  shell(term, { x: 14, y: 16, step: 18, size: 9, rows: [[1, [44, "#dfe7ea"], [30, AMBER]], [0, [104, "#6d6a8c"]], [0, [62, "#6cc3bd"], [44, "#6d6a8c"]], [0, [84, "#6d6a8c"]], [1]] });

  // Each set: its cables, keyboard and mouse. The one in the middle stays.
  const sets = [
    { dark: true, wires: ["M130 244 C120 268 190 262 180 292", "M206 244 C250 280 40 330 104 412"], board: [18, 284, 0.68, -5], mouse: [86, 404, 0.92, 12], out: -520 },
    { dark: true, wires: ["M806 256 C806 282 772 280 766 316", "M790 256 C770 300 930 330 880 406"], board: [574, 296, 0.68, 5], mouse: [846, 408, 0.92, -10], out: 520 },
    { dark: false, wires: ["M466 256 C440 300 520 330 470 392", "M500 256 C560 300 700 330 700 410"], board: [262, 388, 0.72, -2], mouse: [688, 408, 0.92, 4] },
  ].map((set) => {
    const wires = cables(stage, set.wires, { width: 6 });
    return { ...set, wires };
  });
  const last = cables(stage, ["M466 256 C466 300 380 290 380 336", "M500 256 C500 312 730 280 742 336"]);
  const mat = el(stage, "", { left: 660, top: 330, width: 172, height: 190, borderRadius: 18, background: "#0a2439", boxShadow: "inset 0 0 0 2px #1a4463" });
  sets.forEach((set) => {
    set.keys = keyboard(stage, { x: 0, y: 0, dark: set.dark }).node;
    set.mouse0 = mouse(stage, { dark: set.dark }).node;
    set.mouse0.style.transformOrigin = "0 0";
  });
  const [mug, green] = [cup(stage), plant(stage)];

  // Before that, every computer has a pointer of its own.
  const others = [[206, 178], [872, 168]].map((at) => [pointer(stage, 44), at]);
  const arrow = pointer(stage, 48);
  const on = follow(move, (x) => (x < 318 ? 0 : x < 642 ? 1 : 2), DURATION);
  const edges = [seam(stage, { x: 314, y: 62, w: 8, h: 146 }, on.hops, 0, 1), seam(stage, { x: 638, y: 44, w: 8, h: 154 }, on.hops, 1, 2)];
  return {
    duration: DURATION, poster: 5.75, seamless: true,
    render(t) {
      const at = move(t);
      const lit = ramp(t, 2.0, 0.3) * (1 - ramp(t, RETURN, 0.3));
      screens.forEach((screen, i) => screen.active(on.level(i, t) * lit));
      edges.forEach((edge) => edge(t));
      sets.forEach((set, i) => {
        const gone = tidy(t, i * 0.12);
        const [bx, by, bs, turn] = set.board;
        const [mx, my, ms, tilt] = set.mouse;
        if (set.out) {
          place(set.keys, [bx + set.out * gone, by + 40 * gone, bs, turn + turn * 2 * gone]);
          place(set.mouse0, [mx + set.out * 0.7 * gone, my + 40 * gone, ms, tilt]);
          set.wires.style.opacity = 1 - Math.min(1, gone * 6);
          for (const node of [set.keys, set.mouse0]) node.style.visibility = gone > 0.999 ? "hidden" : "visible";
        } else {
          place(set.keys, [mix(bx, 132, gone), mix(by, 332, gone), mix(bs, 0.94, gone), turn * (1 - gone)]);
          const [u, v] = [(at[0] - 480) / 320, (at[1] - 165) / 40];
          place(set.mouse0, [mix(mx, 660 + 52 + u * 40, gone), mix(my, 372 + v * 8, gone), mix(ms, 1.08, gone), tilt * (1 - gone)]);
          set.wires.style.opacity = 1 - Math.min(1, gone * 5);
          last.style.opacity = Math.max(0, gone * 5 - 4);
          mat.style.opacity = Math.max(0, gone * 2 - 1);
        }
      });
      const calm = tidy(t, 0.6);
      place(mug, [mix(-150, -4, calm), 372, 1, 0]);
      place(green, [mix(980, 836, calm), 372, 1, 0]);
      others.forEach(([other, place0], i) => other.draw(t, place0, { opacity: 1 - Math.min(1, tidy(t, i * 0.12) * 4) }));
      arrow.draw(t, at);
    },
  };
}
