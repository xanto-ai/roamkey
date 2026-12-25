// Three pointing devices take turns: an ordinary mouse, a vertical one and
// a touchpad. The pointer crosses between the computers with each of them.
import { clamp, el, glide, mix, path, pointer, ramp, svg } from "../lib.js";
import { AMBER, computer, desk, follow, list, mouse, photo, seam, shell, wallpapers, windowOn, words } from "../desk.js";

const DURATION = 8.4;
const [LEFT, RIGHT] = [[300, 168], [664, 176]];
const move = path([
  [0, ...LEFT], [0.3, ...LEFT], [1.4, ...RIGHT, -26], [2.45, ...RIGHT], [3.55, ...LEFT, -26],
  [4.6, ...LEFT], [5.6, ...RIGHT, 24], [5.95, ...RIGHT], [6.95, ...LEFT, 24], [DURATION, ...LEFT],
]);
/** Which device is in use; it changes three times and is back at the first. */
const SWAPS = [1.6, 3.75, 7.2];
const turn = (t) => SWAPS.reduce((sum, start) => sum + glide(ramp(t, start, 0.75)), 0);

/** Held like in a handshake: tall, with its buttons one above the other on the side. */
function vertical(parent) {
  const node = svg(parent, 176, 190, `<defs>
      <linearGradient id="hull" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8397a4"/><stop offset=".5" stop-color="#566b78"/><stop offset="1" stop-color="#364753"/></linearGradient>
      <linearGradient id="side" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#e3e9ec"/><stop offset="1" stop-color="#a9b8c1"/></linearGradient>
      <clipPath id="body"><path d="M22 158 C14 112 24 62 48 32 C66 9 98 3 124 18 C148 32 156 72 158 108 C159 128 160 146 156 160 C152 172 142 174 128 174 L44 174 C30 174 24 168 22 158Z"/></clipPath></defs>
    <path d="M8 172 C8 160 24 154 40 154 H150 C164 154 172 162 172 172 C172 182 160 184 148 184 H30 C16 184 8 182 8 172Z" fill="#1d2a34"/>
    <g clip-path="url(#body)"><rect width="176" height="190" fill="url(#hull)"/>
      <path d="M96 0 C74 44 72 92 84 130 H176 V0Z" fill="url(#side)"/>
      <path d="M97 -2 C74 44 72 92 84 130 H172 M78 74 C104 64 134 64 166 72" fill="none" stroke="#24333e" stroke-width="5"/></g>
    <rect x="112" y="46" width="22" height="44" rx="11" fill="#24333e"/><rect x="117" y="51" width="12" height="34" rx="6" fill="${AMBER}"/>
    <path d="M42 62 C34 80 30 98 31 118" fill="none" stroke="#c3d0d7" stroke-width="6" stroke-linecap="round" opacity=".75"/>`);
  Object.assign(node.style, { position: "absolute", left: "-88px", top: "-98px", filter: "drop-shadow(0 14px 12px rgb(3 14 24 / .5))" });
  return node;
}

function touchpad(parent) {
  const pad = el(parent, "", { left: -112, top: -78, width: 224, height: 156, borderRadius: 18, background: "linear-gradient(160deg, #f4f6f6, #cfd7db)", boxShadow: "0 6px 0 #a9b4ba, 0 20px 28px rgb(3 14 24 / .5), inset 0 0 0 2px #fff" });
  const trail = [3, 2, 1, 0].map((i) => el(pad, "", { width: 34 - i * 5, height: 34 - i * 5, borderRadius: 20, background: AMBER }));
  return trail.reverse();
}

export default async function ({ stage }) {
  await wallpapers("macbook", "dunes", "harbor");
  desk(stage, 268);
  const one = computer(stage, { x: 18, y: 14, w: 454, h: 234, image: "macbook", system: "mac", shape: "monitor", foot: 284, frame: 10 });
  const two = computer(stage, { x: 488, y: 14, w: 454, h: 234, image: "dunes", system: "linux", shape: "monitor", foot: 284, frame: 10 });
  const notes = windowOn(one.glass, { x: 28, y: 38, w: 196, h: 150 });
  words(notes, { x: 18, y: 38, widths: [84], size: 12, color: "#1c4a42" });
  const tick = list(notes, { x: 18, y: 64, rows: [[62, 40], [48, 52], [80]], step: 27, box: 19, color: "#1c4a42" });
  tick(0, 1);
  tick(1, 1);
  photo(windowOn(one.glass, { x: 262, y: 54, w: 148, h: 106 }), "harbor");
  const term = windowOn(two.glass, { x: 212, y: 40, w: 196, h: 150, system: "linux" });
  shell(term, { x: 16, y: 18, step: 21, size: 10, rows: [[1, [54, "#dfe7ea"], [34, AMBER]], [0, [116, "#6d6a8c"]], [0, [72, "#6cc3bd"], [46, "#6d6a8c"]], [0, [96, "#6d6a8c"]], [1, [60, "#dfe7ea"]], [1]] });
  const small = windowOn(two.glass, { x: 30, y: 52, w: 150, h: 104, system: "linux" });
  shell(small, { x: 14, y: 16, step: 20, size: 9, rows: [[0, [44, "#c792ea"], [52, "#dfe7ea"]], [0, [80, "#6cc3bd"]], [0, [34, AMBER], [60, "#6d6a8c"]], [0, [52, "#c792ea"]]] });

  // The place of the device in use, and those of the other two.
  el(stage, "", { left: 330, top: 300, width: 300, height: 226, borderRadius: 24, background: "#0a2439", boxShadow: `inset 0 0 0 3px ${AMBER}, 0 0 26px rgb(255 176 32 / .22)` });
  [170, 790].forEach((x) => el(stage, "", { left: x - 110, top: 330, width: 220, height: 166, borderRadius: 22, border: "3px dashed #2b5877", background: "rgb(6 26 42 / .3)" }));
  const devices = [0, 1, 2].map(() => el(stage, "", { width: 0, height: 0 }));
  const plain = mouse(devices[0], { x: -31, y: -50 }).node;
  Object.assign(plain.style, { transform: "scale(1.55)" });
  vertical(devices[1]);
  const touch = touchpad(devices[2]);

  const on = follow(move, (x) => (x < 480 ? 0 : 1), DURATION);
  const edge = seam(stage, { x: 476, y: 36, w: 8, h: 190 }, on.hops, 0, 1);
  const arrow = pointer(stage, 50);
  return {
    duration: DURATION, poster: 3.4, seamless: true,
    render(t) {
      const at = move(t);
      one.active(on.level(0, t));
      two.active(on.level(1, t));
      edge(t);
      const hand = ([x, y]) => [(x - 482) / 182, (y - 172) / 40];
      const [u, v] = hand(at);
      devices.forEach((device, i) => {
        // -1 is the place on the left, 0 the one in use, 1 the one on the right.
        const q = ((((i - turn(t) + 1.5) % 3) + 3) % 3) - 1.5;
        const use = clamp(1 - Math.abs(q));
        const away = clamp((Math.abs(q) - 1) * 2);
        const slide = i === 2 ? [0, 0] : [u * 62 * use, v * 12 * use];
        device.style.transform = `translate(${480 + q * 310 + slide[0]}px, ${413 + slide[1]}px) scale(${mix(0.72, 1, use) - 0.25 * away})`;
        device.style.filter = `brightness(${mix(0.66, 1, use)})`;
        device.style.opacity = 1 - away;
      });
      const use = 1 - ramp(t, SWAPS[2], 0.2);
      touch.forEach((dot, i) => {
        const [x, y] = hand(move(Math.max(0, t - i * 0.05)));
        const size = 34 - i * 5;
        dot.style.transform = `translate(${112 + x * 68 - size / 2}px, ${78 + y * 14 - size / 2}px)`;
        dot.style.opacity = (i ? 0.32 - i * 0.07 : 1) * ramp(t, SWAPS[1] + 0.65, 0.15) * use;
      });
      arrow.draw(t, at);
    },
  };
}
