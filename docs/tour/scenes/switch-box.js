// A switch box, then the pointer alone. First two computers share one
// screen through a box: a press on its button, a dark moment, the other
// computer. Then the box goes away, each computer has its own screen, and
// the pointer crosses the edge between them.
import { clamp, el, glide, mix, path, pointer, pulse, ramp, svg } from "../lib.js";
import { AMBER, cables, chart, computer, desk, follow, keyboard, list, mouseOnMat, NAVY, photo, place, seam, wallpapers, windowOn, words } from "../desk.js";

const DURATION = 9.4;
const PRESS = 1.65;
const DARK = [1.75, 2.6];
const APART = [3.65, 4.3];
const TOGETHER = [8.3, 9.05];

// The changes are short because pictures of moving screens are large ones.
// Both monitors stand in the middle, one hiding the other, or side by side.
const [W, H, FOOT] = [420, 264, 308];
const MIDDLE = [270, 14, 1];
const SIDES = [[122, 62, 0.8367], [487, 62, 0.8367]];
const spot = ([x, y, scale], u, v) => [x + u * scale, y + v * scale];
const HOME = [262, 176];
const NEXT = [330, 206];
const move = path([
  [0, ...spot(MIDDLE, ...HOME)], [0.25, ...spot(MIDDLE, ...HOME)], [1.0, ...spot(MIDDLE, 196, 150), 8], [2.75, ...spot(MIDDLE, 196, 150)],
  [3.45, ...spot(MIDDLE, ...NEXT), -8], [APART[0], ...spot(MIDDLE, ...NEXT)], [APART[1], ...spot(SIDES[1], ...NEXT)], [4.65, ...spot(SIDES[1], ...NEXT)],
  [5.75, ...spot(SIDES[0], 170, 130), 22], [5.95, ...spot(SIDES[0], 170, 130)], [6.95, ...spot(SIDES[1], 150, 190), -20], [7.1, ...spot(SIDES[1], 150, 190)],
  [8.1, ...spot(SIDES[0], ...HOME), 16], [TOGETHER[0], ...spot(SIDES[0], ...HOME)], [TOGETHER[1], ...spot(MIDDLE, ...HOME)], [DURATION, ...spot(MIDDLE, ...HOME)],
]);

/** The case of a computer; its lamp has the colours of its desktop. */
function tower(stage, x, image, number) {
  const box = el(stage, "", { left: x, top: 150, width: 88, height: 168, borderRadius: 12, background: "linear-gradient(100deg, #e4e9eb, #b4bfc5)", boxShadow: "0 16px 22px rgb(3 14 24 / .5), inset 0 0 0 1px rgb(255 255 255 / .5)" });
  el(box, "", { left: 12, top: 12, width: 64, height: 44, borderRadius: 7, backgroundImage: `url(/wallpapers/${image}.svg)`, backgroundSize: "cover", backgroundPosition: "50% 60%" });
  el(box, "", { left: 0, right: 0, top: 62, textAlign: "center", fontSize: 38, lineHeight: 1.2, fontWeight: 800, color: NAVY }, number);
  [118, 127, 136].forEach((top) => el(box, "", { left: 20, top, width: 48, height: 4, borderRadius: 2, background: "#8d9aa2" }));
  el(box, "", { left: 40, top: 149, width: 8, height: 8, borderRadius: 4, background: "#37b88a", boxShadow: "0 0 8px #37b88a" });
}

function hand(stage) {
  const shapes = `<rect x="46" y="112" width="74" height="96" rx="10"/><path d="M44 74 C30 60 18 62 14 70 C10 79 20 88 30 104 C38 118 50 128 62 128Z"/>
    <rect x="40" y="58" width="88" height="76" rx="26"/><rect x="40" y="4" width="27" height="92" rx="13.5"/>`;
  const node = svg(stage, 150, 300, `<g fill="#fff" stroke="#0b2a43" stroke-width="9" stroke-linejoin="round">${shapes}</g><g fill="#fff">${shapes}</g>
    <path d="M69 66v26M90 64v24M110 68v20" stroke="#0b2a43" stroke-width="4" stroke-linecap="round" opacity=".55"/>
    <rect x="36" y="150" width="94" height="150" rx="12" fill="${AMBER}" stroke="#0b2a43" stroke-width="5"/><path d="M38 170h90" stroke="#d88700" stroke-width="5"/>`, "0 0 150 300");
  Object.assign(node.style, { position: "absolute", left: 0, top: 0, zIndex: 45, transformOrigin: "53px 4px", filter: "drop-shadow(0 8px 10px rgb(4 16 28 / .45))" });
  // Its finger tip is at `x, y`.
  return ([x, y], size) => (node.style.transform = `translate(${x - 53}px, ${y - 4}px) rotate(-24deg) scale(${size})`);
}

export default async function ({ stage }) {
  await wallpapers("dunes", "macbook", "harbor");
  desk(stage, 300);
  tower(stage, 18, "dunes", "1");
  tower(stage, 854, "macbook", "2");
  const own = cables(stage, ["M62 320 C62 400 250 316 296 396", "M88 320 C92 372 640 320 712 392"]);

  const screens = ["dunes", "macbook"].map((image, i) =>
    computer(stage, { x: 0, y: 0, w: W, h: H, image, system: i ? "pc" : "mac", shape: "monitor", foot: FOOT - 14, frame: 10, glow: 14 }));
  screens.forEach(({ root }) => (root.style.transformOrigin = "0 0"));
  const [one, two] = screens;
  const report = windowOn(one.glass, { x: 30, y: 44, w: 216, h: 158 });
  words(report, { x: 18, y: 42, widths: [90], size: 13, color: "#8d2f6b" });
  chart(report, { x: 20, y: 70, w: 176, h: 66, values: [0.35, 0.6, 0.5, 0.82, 0.7, 1], colors: ["#8d2f6b", "#f2a0b8"] });
  photo(windowOn(two.glass, { x: 236, y: 28, w: 142, h: 104, system: "pc" }), "harbor");
  const plan = windowOn(two.glass, { x: 22, y: 40, w: 196, h: 150, system: "pc" });
  const tick = list(plan, { x: 18, y: 42, rows: [[60, 52], [44, 70], [66, 40]], step: 33, box: 22 });
  tick(0, 1);
  tick(1, 1);
  const shades = screens.map(({ glass }) => el(glass, "", { inset: 0, background: "#03090f" }));

  const wires = cables(stage, ["M62 320 C62 392 250 352 400 352", "M898 320 C898 392 710 352 560 352", "M480 330 C480 322 480 318 480 306", "M446 372 C446 392 420 380 420 396", "M514 372 C514 396 690 376 712 392"]);
  const box = el(stage, "", { left: 388, top: 322, width: 184, height: 60, borderRadius: 13, background: "linear-gradient(#4b6170, #2c3e4a)", boxShadow: "0 5px 0 #1a2831, 0 16px 22px rgb(3 14 24 / .5), inset 0 1px 0 rgb(255 255 255 / .25)" });
  const buttons = ["1", "2"].map((number, i) => {
    const lamp = el(box, "", { left: i ? 160 : 12, top: 24, width: 11, height: 11, borderRadius: 6 });
    const button = el(box, "", { left: 34 + i * 63, top: 8, width: 54, height: 40, borderRadius: 10, display: "grid", placeItems: "center", fontSize: 24, fontWeight: 800, color: "#0b2a43" }, number);
    return { lamp, button };
  });

  keyboard(stage, { x: 176, y: 392, scale: 0.82 });
  const mouse = mouseOnMat(stage, { x: 640, y: 388, w: 146, h: 144, scale: 0.9, reach: 320 });
  const finger = hand(stage);
  const which = (x, y, t) => (t < 2.1 ? 0 : t < APART[1] ? 1 : x < 480.5 ? 0 : 1);
  const on = follow(move, which, TOGETHER[0]);
  const edge = seam(stage, { x: 476, y: 82, w: 8, h: 180 }, on.hops.filter(([t]) => t > APART[1]), 0, 1);
  const arrow = pointer(stage, 48);
  const reach = path([[0, 760, 640], [0.65, 760, 640], [1.5, 516, 342, -20], [1.95, 516, 342], [2.75, 770, 650, 20]]);

  return {
    duration: DURATION, poster: 1.5, seamless: true,
    render(t) {
      const at = move(t);
      // 0 while the monitors stand in the middle, 1 side by side.
      const apart = glide(ramp(t, APART[0], APART[1] - APART[0])) * (1 - glide(ramp(t, TOGETHER[0], TOGETHER[1] - TOGETHER[0])));
      const dark = pulse(t, ...DARK, 0.09);
      const front = t < 2.1 || t > APART[1] ? 0 : 1;
      screens.forEach((screen, i) => {
        place(screen.root, MIDDLE.map((v, n) => mix(v, SIDES[i][n], apart)));
        screen.root.style.zIndex = i === front ? 2 : 1;
        screen.root.style.visibility = i === front || apart > 0 ? "visible" : "hidden";
        screen.active(on.level(i, t) * (1 - clamp(dark)));
        shades[i].style.opacity = clamp(dark);
      });
      const boxed = 1 - ramp(t, APART[0] - 0.1, 0.3) + ramp(t, TOGETHER[1] - 0.3, 0.3);
      wires.style.opacity = boxed;
      box.style.opacity = boxed;
      own.style.opacity = ramp(t, APART[1] - 0.2, 0.3) * (1 - ramp(t, TOGETHER[0], 0.25));
      const down = pulse(t, PRESS - 0.08, PRESS + 0.24, 0.07);
      buttons.forEach(({ lamp, button }, i) => {
        const lit = i === (t < PRESS || t > APART[1] ? 0 : 1);
        const pressed = i ? clamp(down) : 0;
        Object.assign(lamp.style, { background: lit ? AMBER : "#172630", boxShadow: lit ? `0 0 10px ${AMBER}` : "none" });
        Object.assign(button.style, { background: lit ? AMBER : "#e9edee", transform: `translateY(${pressed * 5}px)`,
          boxShadow: `0 ${mix(5, 0, pressed)}px 0 ${lit ? "#d88700" : "#93a0a7"}` });
      });
      finger([reach(t)[0], reach(t)[1] + 4 * clamp(down)], 1);
      mouse.draw(at);
      edge(t);
      arrow.draw(t, at, { opacity: 1 - clamp(dark) });
    },
  };
}
