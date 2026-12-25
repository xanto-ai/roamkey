// Everything stays inside your own network: the host is linked to two
// computers, each link has a lock, and no line leads to the cloud outside.
// An illustration.
import { el, glide, path, pointer, ramp, svg } from "../lib.js";
import { cap, card, computer, crossings, icon, keyboard, mouse, pane, seam, travel, wire, words } from "../marks.js";

const DURATION = 9.6;
const EDGES = [297.5, 662.5];
const HOUSE = "M34 526 V190 L480 22 L926 190 V526 Z";
const HOME = [500, 312];
const RIGHT = [812, 372];
const LEFT = [150, 372];
const TYPE = [2.75, 4.05];
const PLAY = 6.85;
const move = path([
  [0, ...HOME], [0.5, ...HOME], [1.7, ...RIGHT, -16], [2.0, ...RIGHT], [2.4, RIGHT[0] + 24, RIGHT[1] + 6, 3], [4.9, RIGHT[0] + 24, RIGHT[1] + 6],
  [6.6, ...LEFT, 26], [8.0, ...LEFT], [DURATION - 0.3, ...HOME, -14], [DURATION, ...HOME],
]);
const LETTERS = ["K", "3", "R", "8"];

export default async function ({ stage }) {
  el(stage, "", { inset: 0, background: "linear-gradient(#0a2235, #0d2a40)" });
  const house = svg(stage, 960, 540, `
    <defs><linearGradient id="wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#245b82"/><stop offset="1" stop-color="#19486a"/></linearGradient>
      <clipPath id="inside"><path d="${HOUSE}"/></clipPath></defs>
    <rect x="172" y="52" width="52" height="100" fill="#b9c9d4"/><rect x="164" y="40" width="68" height="16" rx="4" fill="#eef4f7"/>
    <path d="${HOUSE}" fill="url(#wall)"/>
    <g clip-path="url(#inside)"><rect y="432" width="960" height="110" fill="#0f3049"/><rect y="430" width="960" height="3" fill="#3a6f96"/></g>
    <path d="${HOUSE}" fill="none" stroke="#6cc3bd" stroke-width="20" stroke-linejoin="round" opacity=".16"/>
    <path d="${HOUSE}" fill="none" stroke="#eef4f7" stroke-width="9" stroke-linejoin="round"/>`);
  Object.assign(house.style, { position: "absolute", left: 0, top: 0 });

  const cloud = svg(stage, 150, 104, `
    <path d="M40 92 a27 27 0 0 1 -3 -53.800 a37 37 0 0 1 70 -7 a31 31 0 0 1 8 60.800Z" fill="#1d4157" stroke="#7f98a8" stroke-width="5" stroke-linejoin="round"/>
    <path d="M62 76V52m-9 9l9 -10l9 10 M90 50v24m-9 -9l9 10l9 -10" fill="none" stroke="#7f98a8" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/>`);
  Object.assign(cloud.style, { position: "absolute", left: "792px", top: "14px" });

  const links = [
    wire(stage, "M176 290 C176 168, 300 104, 392 166", { width: 7, colour: "#8fc9e6", glow: "drop-shadow(0 0 7px rgb(143 201 230 / .55))" }),
    wire(stage, "M784 276 C784 168, 660 104, 568 166", { width: 7, colour: "#8fc9e6", glow: "drop-shadow(0 0 7px rgb(143 201 230 / .55))" }),
  ];
  const laptop = computer(stage, { x: 68, y: 288, w: 222, h: 138, image: "macbook", laptop: true });
  const host = computer(stage, { x: 305, y: 164, w: 350, h: 234, image: "studio", foot: 440 });
  const pc = computer(stage, { x: 670, y: 274, w: 222, h: 142, image: "office", foot: 440, bar: "task" });
  const screens = [laptop, host, pc];

  const list = pane(host.glass, { x: 28, y: 36, w: 138, h: 124 });
  [[62, "#17466b"], [84], [70]].forEach(([width, colour], i) => {
    el(list, "", { left: 12, top: 33 + i * 29, width: 13, height: 13, borderRadius: 4, background: i ? "#dbe4ea" : "#17466b" });
    words(list, 33, 36 + i * 29, width * 0.9, 7, colour && "#9fb0bc");
  });

  const chat = pane(pc.glass, { x: 14, y: 10, w: 178, h: 90, square: true });
  el(chat, "", { left: 10, top: 23, width: 70, height: 18, borderRadius: "9px 9px 9px 2px", background: "#e3e9ed" });
  const field = el(chat, "", { left: 10, right: 10, bottom: 9, height: 28, borderRadius: 6, background: "#fff" });
  const typed = LETTERS.map((_, i) => words(field, 9 + i * 23, 9, 18, 10, "#17466b"));

  const player = pane(laptop.glass, { x: 20, y: 28, w: 166, h: 74 });
  const button = el(player, "", { left: 12, top: 26, width: 36, height: 36, borderRadius: 18, background: "#1c4a42" });
  const icons = [`<path d="M14 10.500 L26 18 L14 25.500Z" fill="#fff"/>`, `<path d="M14 12v12M22 12v12" stroke="#fff" stroke-width="4" stroke-linecap="round"/>`].map((d) => svg(button, 36, 36, d));
  icons.forEach((i) => (i.style.position = "absolute"));
  const bars = [...Array(9)].map((_, i) => el(player, "", { left: 62 + i * 10.500, top: 30, width: 6, height: 26, borderRadius: 3, background: "#3a725f", transformOrigin: "50% 100%" }));

  const keys = keyboard(stage, { x: 336, y: 451, w: 216, h: 66 });
  const drag = mouse(stage, { x: 566, y: 449, w: 78, h: 68, size: 50 });
  const edges = EDGES.map((x) => seam(stage, { x, y: 296, h: 106 }));

  // The locks sit on the lines; the cards pass behind them.
  links.forEach((link) => {
    const [x, y] = link.at(0.46);
    const plate = el(stage, "", { left: x - 25, top: y - 25, width: 50, height: 50, borderRadius: 25, background: "#0b2a43", border: "4px solid #ffb020", zIndex: 24,
      boxShadow: "0 6px 14px rgb(3 14 24 / .5)" });
    icon(plate, "lock", 27, "#ffb020", { left: "7.500px", top: "6px" });
  });

  // [line, when, towards the host?, what]
  const pointing = (node, size) => icon(node, "pointer", size * 0.62, "#17466b", { left: `${size * 0.19}px`, top: `${size * 0.19}px` });
  const clip = (node, size) => icon(node, "clipboard", size * 0.72, "#d88700", { left: `${size * 0.14}px`, top: `${size * 0.14}px` });
  const letter = (l) => (node, size) => cap(node, size, l);
  const trips = [
    [1, 0.95, false, pointing], ...LETTERS.map((l, i) => [1, TYPE[0] - 0.75 + (i * (TYPE[1] - TYPE[0])) / 4, false, letter(l)]), [1, 4.15, true, clip],
    [0, 5.85, false, pointing], [0, 6.6, false, clip], [0, 7.4, true, clip],
  ].map(([line, at, back, fill]) => ({ line, at, back, ...card(stage, 46, fill) }));
  const lengths = 1.05;
  const arrow = pointer(stage, 46);
  const side = (t) => { const [x] = move(t); return x < EDGES[0] ? 0 : x < EDGES[1] ? 1 : 2; };
  const cross = crossings(side, DURATION);

  return {
    duration: DURATION, poster: 3.37, seamless: true,
    render(t) {
      const at = move(t);
      screens.forEach((s, i) => s.active(cross.lit(t, i)));
      edges.forEach((edge, i) => edge(t, cross.times.filter((c) => (side(c + 0.02) + side(c - 0.02)) === (i ? 3 : 1))));
      trips.forEach((trip) => {
        const { s, shown } = travel(t, trip.at, lengths);
        const way = 0.04 + 0.92 * (0.35 * s + 0.65 * glide(s));
        trip.put(trip.back ? links[trip.line].at(way) : links[trip.line].at(1 - way), { opacity: shown, scale: 0.6 + 0.4 * shown });
      });
      const fade = 1 - ramp(t, DURATION - 1.3, 0.4);
      typed.forEach((w, i) => (w.style.opacity = t >= TYPE[0] + 0.3 + (i * (TYPE[1] - TYPE[0])) / 4 ? fade : 0));
      field.style.boxShadow = t > 1.9 && t < 5.2 ? "inset 0 0 0 2.5px #ffb020" : "inset 0 0 0 1.5px #c3ccd0";
      const on = t >= PLAY ? 1 - ramp(t, DURATION - 1.2, 0.4) : 0;
      icons[0].style.opacity = 1 - on;
      icons[1].style.opacity = on;
      const beat = Math.floor(t * 7.5) / 7.5; // every other frame is enough
      bars.forEach((b, i) => (b.style.transform = `scaleY(${0.25 + on * (0.33 + 0.4 * Math.sin(beat * (7 + (i % 4) * 1.7) + i * 1.9))})`));
      keys((name) => LETTERS.some((l, i) => { const s = TYPE[0] - 0.8 + (i * (TYPE[1] - TYPE[0])) / 4; return name === l && t >= s && t < s + 0.22; }));
      drag([(at[0] - 480) / 400, (at[1] - 340) / 120], t >= PLAY && t < PLAY + 0.16);
      arrow.draw(t, at, { clicks: [1.85, PLAY] });
    },
  };
}
