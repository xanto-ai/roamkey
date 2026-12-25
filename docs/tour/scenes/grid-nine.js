// Three computers in a row become five and then nine around the host. The
// pointer only ever crosses an edge that two screens share.
//
// The order is the one in which RoamKey places computers by itself: right,
// left, below, above, then the corners.
import { clamp, easeOut, el, mix, path, pointer, ramp, svg } from "../lib.js";
import { AMBER, chart, computer, cruise, desk, follow, list, photo, seam, shell, trace, wallpapers, windowOn, words } from "../desk.js";

const DURATION = 10;
const [W, H, GAP] = [300, 164, 14];
const left = (column) => 480 - W / 2 + column * (W + GAP);
const top = (row) => 270 - H / 2 + row * (H + GAP);
const centre = (column, row, dx = 0, dy = 0) => [480 + column * (W + GAP) + dx, 270 + row * (H + GAP) + dy];

// [column, row, wallpaper, system, appears at]
const COMPUTERS = [
  [0, 0, "studio", "mac"], [1, 0, "office", "pc"], [-1, 0, "macbook", "mac"],
  [0, 1, "forest", "linux", 2.55], [0, -1, "harbor", "pc", 2.85],
  [1, 1, "dunes", "mac", 4.75], [1, -1, "night", "linux", 4.95], [-1, 1, "meadow", "linux", 5.15], [-1, -1, "dawn", "pc", 5.35],
];
const GONE = 9.42;

const HOME = centre(0, 0, 70, 24);
const first = path([[0, ...HOME], [0.3, ...HOME], [1.15, ...centre(1, 0, 8, 0), -10], [1.35, ...centre(1, 0, 8, 0)], [2.6, ...centre(-1, 0, -10, 6), 14]]);
const cross = trace([centre(-1, 0, -10, 6), centre(0, 0, 0, 10), centre(0, 1, 4, 2)], 80);
const upwards = path([[4.25, ...centre(0, 1, 4, 2)], [5.35, ...centre(0, -1, -6, 4), 8]]);
const lap = trace([centre(0, -1, -6, 4), centre(1, -1, 0, -4), centre(1, 1, 4, 4), centre(-1, 1, -4, 2), centre(-1, -1, 0, -2), centre(0, -1, 40, 6), HOME], 74);
const move = (t) => (t < 2.85 ? first(t) : t < 4.25 ? cross(cruise(ramp(t, 2.85, 1.25), 0.3)) : t < 5.65 ? upwards(t) : lap(cruise(ramp(t, 5.65, 3.7), 0.16)));

const PROGRAMS = [
  () => {},
  (glass) => {
    const win = windowOn(glass, { x: 84, y: 14, w: 172, h: 92, system: "pc", head: 18 });
    chart(win, { x: 16, y: 28, w: 142, h: 52, values: [0.4, 0.62, 0.5, 0.8, 0.7, 1] });
  },
  (glass) => {
    const win = windowOn(glass, { x: 30, y: 30, w: 150, h: 96, head: 18 });
    list(win, { x: 13, y: 28, rows: [[42, 38], [58, 20], [30, 44]], step: 21, box: 14 })(0, 1);
  },
  (glass) => {
    const win = windowOn(glass, { x: 58, y: 28, w: 172, h: 98, system: "linux" });
    shell(win, { x: 14, y: 16, step: 16, rows: [[1, [38, "#dfe7ea"], [24, "#ffb020"]], [0, [92, "#6d6a8c"]], [0, [60, "#6cc3bd"], [34, "#6d6a8c"]], [1, [52, "#dfe7ea"]], [1]] });
  },
  (glass) => photo(windowOn(glass, { x: 28, y: 14, w: 134, h: 94, system: "pc", head: 18 }), "meadow", 18),
  (glass) => {
    const win = windowOn(glass, { x: 112, y: 28, w: 142, h: 100, head: 18 });
    words(win, { x: 14, y: 30, widths: [64], size: 10, color: "#17466b" });
    [[34, 52], [58, 34], [22, 44, 22], [50]].forEach((widths, i) => words(win, { x: 14, y: 50 + i * 12, widths, size: 6, gap: 5 }));
  },
  (glass) => {
    [[14, 26, 118, 104], [142, 26, 126, 47], [142, 83, 126, 47]].forEach(([x, y, w, h], i) => {
      const win = windowOn(glass, { x, y, w, h, system: "linux" });
      shell(win, { x: 11, y: 12, step: 15, rows: [
        [[1, [34, "#dfe7ea"]], [0, [64, "#6d6a8c"]], [0, [40, "#ffb020"], [22, "#6d6a8c"]], [0, [70, "#6cc3bd"]], [1, [26, "#dfe7ea"]], [1]],
        [[1, [40, "#6cc3bd"]], [0, [72, "#6d6a8c"]]], [[1, [30, "#ffb020"]], [1]]][i] });
    });
  },
  (glass) => {
    const win = windowOn(glass, { x: 26, y: 30, w: 156, h: 92, system: "linux" });
    shell(win, { x: 13, y: 14, step: 16, rows: [[1, [46, "#6cc3bd"]], [0, [80, "#6d6a8c"]], [0, [36, "#ffb020"], [40, "#6d6a8c"]], [1]] });
  },
  (glass) => {
    const win = windowOn(glass, { x: 124, y: 14, w: 134, h: 94, system: "pc", head: 18 });
    for (let i = 0; i < 12; i++) el(win, "", { left: 12 + (i % 4) * 28, top: 28 + Math.floor(i / 4) * 20, width: 25, height: 16, borderRadius: 3, background: [1, 6, 11].includes(i) ? AMBER : "#dbe4ea" });
  },
];

export default async function ({ stage }) {
  await wallpapers("studio", "office", "macbook", "forest", "harbor", "dunes", "night", "meadow", "dawn");
  desk(stage);

  // Where the next computers can go.
  const slots = COMPUTERS.map(([column, row, , , at]) => at && el(stage, "", { left: left(column) + 5, top: top(row) + 5, width: W - 10, height: H - 10, borderRadius: 14,
    border: "3px dashed #3f7197", background: "rgb(9 34 53 / .28)" }));
  slots.forEach((slot) => slot && svg(slot, 44, 44, `<path d="M22 8v28M8 22h28" stroke="#3f7197" stroke-width="5" stroke-linecap="round"/>`)
    .setAttribute("style", `position:absolute;left:${(W - 16) / 2 - 22}px;top:${(H - 16) / 2 - 22}px`));

  const screens = COMPUTERS.map(([column, row, image, system], i) => {
    const screen = computer(stage, { x: left(column), y: top(row), w: W, h: H, image, system, frame: 8, glow: 12 });
    PROGRAMS[i](screen.glass);
    return screen;
  });

  // The host has the keyboard and the mouse.
  const host = el(screens[0].glass, "", { left: W / 2 - 8 - 66, top: 44, width: 132, height: 68, borderRadius: 16, background: AMBER, boxShadow: "0 5px 0 #d88700, 0 12px 22px rgb(4 16 28 / .4)" });
  svg(host, 132, 68, `<rect x="17" y="17" width="66" height="36" rx="7" fill="#0b2a43"/>
    <path d="M26 27h4M37 27h4M48 27h4M59 27h4M70 27h4M26 35h4M37 35h4M48 35h4M59 35h4M70 35h4M36 44h28" stroke="#ffb020" stroke-width="4" stroke-linecap="round"/>
    <rect x="92" y="15" width="25" height="39" rx="12.5" fill="#0b2a43"/><path d="M104.5 22v8" stroke="#ffb020" stroke-width="4" stroke-linecap="round"/>`);

  const which = (x, y) => {
    const [column, row] = [clamp(Math.round((x - 480) / (W + GAP)), -1, 1), clamp(Math.round((y - 270) / (H + GAP)), -1, 1)];
    return COMPUTERS.findIndex(([c, r]) => c === column && r === row);
  };
  const on = follow(move, which, DURATION);
  const seams = [];
  COMPUTERS.forEach(([c0, r0], a) => COMPUTERS.forEach(([c1, r1], b) => {
    if (c1 - c0 === 1 && r1 === r0) seams.push(seam(stage, { x: left(c1) - GAP / 2 - 4, y: top(r0) + 16, w: 8, h: H - 32, glow: 7 }, on.hops, a, b));
    if (r1 - r0 === 1 && c1 === c0) seams.push(seam(stage, { x: left(c0) + 40, y: top(r1) - GAP / 2 - 4, w: W - 80, h: 8, glow: 7 }, on.hops, a, b));
  }));
  const arrow = pointer(stage, 46);
  return {
    duration: DURATION, poster: 6.75, seamless: true,
    render(t) {
      const at = move(t);
      screens.forEach((screen, i) => {
        const appears = COMPUTERS[i][4];
        const shown = appears ? Math.min(ramp(t, appears, 0.28), 1 - ramp(t, GONE + (i < 5 ? 0.13 : 0), 0.2)) : 1;
        // A little too large before it settles.
        const size = t < GONE ? mix(0.7, 1, easeOut(shown)) + 0.05 * Math.sin(Math.PI * shown) : mix(0.8, 1, shown);
        screen.root.style.opacity = clamp(shown * 2);
        screen.root.style.transform = appears ? `scale(${size})` : "none";
        screen.active(on.level(i, t));
        if (slots[i]) slots[i].style.opacity = 1 - shown;
      });
      seams.forEach((draw) => draw(t));
      arrow.draw(t, at);
    },
  };
}
