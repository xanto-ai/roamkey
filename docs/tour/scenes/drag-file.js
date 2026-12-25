// A file is dragged from the host across the edge of the screen into a folder
// window of the computer next to it. The file on the host stays where it is,
// and beyond the edge a small icon follows the pointer. An illustration.
import { easeOut, el, mix, path, pointer, ramp, svg } from "../lib.js";
import { computer, crossings, file, keyboard, mouse, pane, pop, room, seam, words } from "../marks.js";

const DURATION = 8.6;
const EDGE = 480;
const WIN = { x: 34, y: 38, w: 372, h: 302 };
const GLASS = [{ x: 22, y: 30 }, { x: 498, y: 30 }];
const CELL = (i) => [34 + (i % 2) * 166, 56 + Math.floor(i / 2) * 124];
const WIDE = 92;
const PRESS = 1.35;
const DROP = 4.25;
/** Middle of a cell's picture on the stage. */
const middle = (screen, i) => [GLASS[screen].x + WIN.x + CELL(i)[0] + 69, GLASS[screen].y + WIN.y + CELL(i)[1] + 48];
const FROM = middle(0, 1);
const TO = middle(1, 2);
const HOME = [236, 352];
const move = path([
  [0, ...HOME], [0.35, ...HOME], [1.2, FROM[0] + 6, FROM[1] + 8, 18], [1.55, FROM[0] + 6, FROM[1] + 8], [3.85, TO[0] + 4, TO[1] + 6, -46], [4.5, TO[0] + 4, TO[1] + 6],
  [5.3, TO[0] + 150, TO[1] + 34, 14], [6.1, TO[0] + 150, TO[1] + 34], [DURATION - 0.4, ...HOME, 30], [DURATION, ...HOME],
]);

/** A folder window; the folder on its bar says what it is. */
function folder(glass, colour) {
  const win = pane(glass, { ...WIN, bar: 34 });
  const mark = svg(win, 34, 28, `<path d="M2 6 a3 3 0 0 1 3 -3 h8 l4 4 h12 a3 3 0 0 1 3 3 v13 a3 3 0 0 1 -3 3 H5 a3 3 0 0 1 -3 -3Z" fill="${colour}"/><path d="M2 11h30" stroke="#fff" stroke-width="1.5" opacity=".5"/>`);
  Object.assign(mark.style, { position: "absolute", left: `${WIN.w / 2 - 17}px`, top: "3px" });
  return win;
}

/** A file in a cell of the window, with a bar for its name. */
function item(win, kind, cell, long) {
  const [left, top] = CELL(cell);
  const node = el(win, "", { left, top, width: 138, height: 118 });
  const back = el(node, "", { left: 13, top: -8, width: 112, height: 110, borderRadius: 12, background: "#dbe6ee" });
  file(node, kind, WIDE - 6, { left: "26px", top: "0px" });
  const name = words(node, 69 - long / 2, 106, long, 9);
  return { node, select(on) {
    back.style.opacity = on;
    name.style.background = on ? "#17466b" : "#c3ced5";
  } };
}

export default async function ({ stage }) {
  room(stage, 446);
  const screens = [
    computer(stage, { x: 14, y: 22, w: 456, h: 392, image: "studio", foot: 456 }),
    computer(stage, { x: 490, y: 22, w: 456, h: 392, image: "macbook", foot: 456 }),
  ];
  keyboard(stage, { x: 24, y: 466, w: 244, h: 64 })();
  const drag = mouse(stage, { x: 318, y: 462, w: 160, h: 70, size: 58 });
  const edge = seam(stage, { x: EDGE, y: 56, h: 320 });

  const source = folder(screens[0].glass, "#4a93c9");
  const target = folder(screens[1].glass, "#4a93c9");
  const files = [["text", 60], ["photo", 74], ["poster", 52], ["table", 66]].map(([kind, long], i) => item(source, kind, i, long));
  files.forEach((f) => f.select(0));
  [["table", 58], ["text", 72]].forEach(([kind, long], i) => item(target, kind, i, long).select(0));
  const arrived = item(target, "photo", 2, 74);
  arrived.select(1);
  arrived.node.style.transformOrigin = "69px 48px";
  const aim = el(target, "", { inset: 0, borderRadius: 8, border: "5px solid #ffb020", boxShadow: "inset 0 0 22px rgb(255 176 32 / .35)" });

  // What hangs on the pointer: the picture itself, then a small icon.
  const full = el(stage, "", { left: 0, top: 0, width: WIDE - 6, height: 93, zIndex: 30, filter: "drop-shadow(0 14px 14px rgb(4 16 28 / .45))" });
  file(full, "photo", WIDE - 6);
  const small = el(stage, "", { left: 0, top: 0, width: 72, height: 72, borderRadius: 16, zIndex: 30, background: "#fff", boxShadow: "0 12px 22px rgb(4 16 28 / .5), 0 0 0 4px rgb(255 176 32 / .95)" });
  file(small, "photo", 54, { left: "9px", top: "7px" });
  const arrow = pointer(stage, 54);

  const side = (t) => (move(t)[0] < EDGE ? 0 : 1);
  const cross = crossings(side, DURATION);
  const [over] = cross.times;
  return {
    duration: DURATION, poster: 3.25,
    render(t) {
      const at = move(t);
      const held = t >= PRESS && t < DROP;
      screens.forEach((s, i) => s.active(cross.lit(t, i)));
      edge(t, cross.times);
      files[1].select(ramp(t, PRESS, 0.05) * (1 - ramp(t, 7.6, 0.2)));
      const lift = easeOut(ramp(t, 1.5, 0.35));
      const change = ramp(t, over - 0.05, 0.25);
      full.style.opacity = held ? 0.88 * lift * (1 - change) : 0;
      full.style.transform = `translate(${at[0] - 49 + 40 * change}px, ${at[1] - 56 - 6 * lift + 62 * change}px) rotate(${-3 * lift}deg) scale(${mix(1, 0.8, change)})`;
      const land = ramp(t, DROP, 0.22);
      small.style.opacity = change * (1 - land);
      const hang = mix(1, 0, easeOut(land));
      small.style.transform = `translate(${at[0] - 36 + (40 * change - 6) * hang}px, ${at[1] - 36 + (62 * change - 16) * hang}px) scale(${mix(0.8, 1, change)})`;
      aim.style.opacity = t < DROP ? ramp(t, 3.05, 0.25) : 1 - ramp(t, DROP + 0.1, 0.4);
      const shown = pop(t, DROP + 0.1);
      arrived.node.style.opacity = Math.min(1, shown);
      arrived.node.style.transform = `scale(${mix(0.6, 1, shown)})`;
      drag([(at[0] - EDGE) / 420, (at[1] - 230) / 200], held);
      arrow.draw(t, at, { clicks: [PRESS], pressed: held });
    },
  };
}
