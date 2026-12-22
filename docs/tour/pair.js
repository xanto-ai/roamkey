// Two computers next to each other, seen up close, for the clipboard and
// file scenes. Both desktops are illustrations.
import { clamp, el, pulse, ramp } from "./lib.js";

const [TOP, WIDTH, HEIGHT] = [22, 456, 412];
/** Left edge of the picture on each screen, in stage pixels. */
export const GLASS = [{ x: 24, y: TOP + 10 }, { x: 500, y: TOP + 10 }];
export const GLASS_SIZE = { w: WIDTH - 20, h: HEIGHT - 20 };
const EDGE = 480;

/** `computers`: two of `{ name, image, pc }`, from left to right. */
export function pair(stage, computers, move, duration) {
  const screens = computers.map(({ name, image, pc }, i) => {
    const screen = el(stage, "screen", { left: GLASS[i].x - 10, top: TOP, width: WIDTH, height: HEIGHT });
    const ring = el(screen, "ring");
    const glass = el(screen, "glass", { backgroundImage: `url(/wallpapers/${image}.svg)` });
    if (pc) {
      const bar = el(glass, "taskbar", { height: 34 });
      ["#6cc3bd", "#f2dfb8", "#ffb020", "#dfe7ea"].forEach((background, n) =>
        el(bar, "", { left: 156 + n * 34, top: 8, width: 18, height: 18, borderRadius: 4, background }));
    } else {
      const bar = el(glass, "menubar", { height: 24 });
      [[14, 16], [40, 30], [82, 38]].forEach(([left, width]) =>
        el(bar, "", { left, top: 10, width, height: 5, borderRadius: 3, background: "#14283a", opacity: 0.6 }));
    }
    const plate = el(stage, "", { left: GLASS[i].x + 128, top: TOP + HEIGHT + 13, width: 180, height: 42, borderRadius: 12,
      display: "grid", placeItems: "center", fontSize: 24, fontWeight: 700 }, name);
    return { glass, active(a) {
      ring.style.opacity = a;
      plate.style.background = `rgb(255 176 32 / ${a})`;
      plate.style.color = a > 0.5 ? "#0b2a43" : "#cfdde6";
    } };
  });
  const seam = el(stage, "", { left: EDGE - 4, top: 60, width: 8, height: 330, borderRadius: 4, background: "#ffb020", boxShadow: "0 0 26px #ffb020" });
  const side = (t) => (move(t)[0] < EDGE ? 0 : 1);
  let crossing = Infinity;
  for (let t = 0.01; t < duration; t += 0.01) if (side(t) !== side(t - 0.01)) { crossing = t; break; }
  return {
    glass: screens.map((s) => s.glass),
    crossing,
    draw(t) {
      const k = t < crossing ? 0 : ramp(t, crossing, 0.2);
      const first = side(0);
      screens[first].active(1 - k);
      screens[1 - first].active(k);
      seam.style.opacity = clamp(pulse(t, crossing - 0.14, crossing + 0.5, 0.15));
    },
  };
}

/** A window with a title bar on `glass`; `pc` puts the buttons on the right. */
export function windowOn(glass, { x, y, w, h, title, pc }) {
  const win = el(glass, pc ? "win square" : "win", { left: x, top: y, width: w, height: h });
  el(win, "bar", { height: 38 });
  if (pc) {
    el(win, "", { left: 16, top: 7, fontSize: 18, fontWeight: 650 }, title);
    [[52, 0], [24, 45]].forEach(([right, turn]) => {
      el(win, "", { right, top: 18, width: 14, height: 2, background: "#6b7c88", transform: `rotate(${turn}deg)` });
      if (turn) el(win, "", { right, top: 18, width: 14, height: 2, background: "#6b7c88", transform: `rotate(${-turn}deg)` });
    });
  } else {
    [0, 1, 2].forEach((i) => el(win, "", { left: 14 + i * 19, top: 13, width: 12, height: 12, borderRadius: 6, background: "#b6c0c5" }));
    el(win, "", { left: 0, right: 0, top: 7, textAlign: "center", fontSize: 18, fontWeight: 650 }, title);
  }
  return win;
}
