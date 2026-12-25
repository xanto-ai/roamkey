// A file is dropped into a folder window of the computer next to it. While it
// is on its way, the pointer has gone on to another window, where something is
// typed; a small window in the corner of the screen shows how far the file is.
// Only when all of it is there does it appear in the folder. An illustration.
import { clamp, easeOut, el, mix, path, pointer, ramp, svg } from "../lib.js";
import { strokes, typed } from "../desk.js";
import { computer, crossings, file, icon, keyboard, mouse, pane, pop, room, seam, words } from "../marks.js";

const DURATION = 10;
const EDGE = 336;
const GLASS = [{ x: 22, y: 30 }, { x: 354, y: 30 }];
/** The folder windows, on the left and on the right screen. */
const FOLDERS = [{ x: 12, y: 40, w: 270, h: 296 }, { x: 18, y: 40, w: 270, h: 296 }];
const CELL = (i) => [14 + (i % 2) * 122, 52 + Math.floor(i / 2) * 120];
const WIDE = 70;
const NOTE = { x: 306, y: 118, w: 258, h: 218 };
const PRESS = 1.2;
const DROP = 3.3;
const CLICK = 4.35;
const TYPING = [4.65, 9.1];
const SHOWN = 3.65;
const [START, FULL] = [3.8, 7.9];
const DONE = 8.05;
const HERE = 8.2;
const GONE = 9.35;
const middle = (screen, i) => [GLASS[screen].x + FOLDERS[screen].x + CELL(i)[0] + 60, GLASS[screen].y + FOLDERS[screen].y + CELL(i)[1] + 42];
const FROM = middle(0, 2);
const TO = middle(1, 2);
const HOME = [200, 366];
const WRITE = [GLASS[1].x + NOTE.x + 196, GLASS[1].y + NOTE.y + 176];
const move = path([
  [0, ...HOME], [0.25, ...HOME], [1.05, FROM[0] + 6, FROM[1] + 10, 12], [1.4, FROM[0] + 6, FROM[1] + 10], [3.0, TO[0] + 4, TO[1] + 6, -30], [3.5, TO[0] + 4, TO[1] + 6],
  [CLICK - 0.1, ...WRITE, 20], [CLICK + 0.2, ...WRITE], [CLICK + 0.7, WRITE[0] + 8, WRITE[1] + 12], [DURATION, WRITE[0] + 8, WRITE[1] + 12],
]);
/** What is typed; the picture shows a block for each word. */
const TEXT = ["LUNCH FOR SIXTEEN FOLK", "FRIDAY OUTDOORS AND", "GOOD CAKE"];
const LINES = TEXT.map((line) => line.split(" ").map((word) => word.length));
const KEYS = [...TEXT.join(" ")];

/** A folder window; the folder on its bar says what it is. */
function folder(glass, place) {
  const win = pane(glass, { ...place, bar: 34 });
  const mark = svg(win, 34, 28, `<path d="M2 6 a3 3 0 0 1 3 -3 h8 l4 4 h12 a3 3 0 0 1 3 3 v13 a3 3 0 0 1 -3 3 H5 a3 3 0 0 1 -3 -3Z" fill="#4a93c9"/><path d="M2 11h30" stroke="#fff" stroke-width="1.5" opacity=".5"/>`);
  Object.assign(mark.style, { position: "absolute", left: `${place.w / 2 - 17}px`, top: "3px" });
  return win;
}

/** A file in a cell of the window, with a bar for its name. */
function item(win, kind, cell, long) {
  const [left, top] = CELL(cell);
  const node = el(win, "", { left, top, width: 120, height: 104 });
  const back = el(node, "", { left: 12, top: -7, width: 96, height: 94, borderRadius: 11, background: "#dbe6ee" });
  file(node, kind, WIDE, { left: "25px", top: "2px" });
  const name = words(node, 60 - long / 2, 92, long, 8);
  return { node, select(on) {
    back.style.opacity = on;
    name.style.background = on ? "#17466b" : "#c3ced5";
  } };
}

/** The window in the corner; `draw(t)`. */
function progress(glass) {
  const node = el(glass, "", { right: 12, top: 25, width: 236, height: 74, borderRadius: 15, background: "#fdfefe", zIndex: 15,
    boxShadow: "0 12px 26px rgb(4 16 28 / .45), 0 0 0 1.5px rgb(20 40 58 / .16)" });
  const sign = (colour, inside) => {
    const disc = el(node, "", { left: 13, top: 18, width: 38, height: 38, borderRadius: 19, background: colour });
    inside(disc);
    return disc;
  };
  const coming = sign("#2f86c9", (disc) => svg(disc, 38, 38, `<path d="M19 9v18M11 20l8 8l8 -8" fill="none" stroke="#fff" stroke-width="4.6" stroke-linecap="round" stroke-linejoin="round"/>`));
  const there = sign("#2f9e7d", (disc) => icon(disc, "check", 27, "#fff", { left: "5.5px", top: "5.5px" }));
  words(node, 64, 19, 104, 9, "#17466b");
  words(node, 174, 19, 38, 9, "#17466b");
  const rail = el(node, "", { left: 64, top: 43, width: 156, height: 12, borderRadius: 6, background: "#d5dee4", overflow: "hidden" });
  const fill = el(rail, "", { left: 0, top: 0, height: 12, borderRadius: 6 });
  return (t) => {
    const shown = easeOut(ramp(t, SHOWN, 0.3)) * (1 - ramp(t, GONE, 0.3));
    node.style.opacity = shown;
    node.style.transform = `translateY(${-10 * (1 - easeOut(ramp(t, SHOWN, 0.3)))}px)`;
    fill.style.width = `${156 * clamp((t - START) / (FULL - START))}px`;
    fill.style.background = t >= DONE ? "#2f9e7d" : "#ffb020";
    coming.style.opacity = t >= DONE ? 0 : 1;
    there.style.opacity = t >= DONE ? 1 : 0;
    there.style.transform = `scale(${pop(t, DONE - 0.05, 0.35)})`;
  };
}

export default async function ({ stage }) {
  room(stage, 446);
  const screens = [
    computer(stage, { x: 14, y: 22, w: 310, h: 392, image: "studio", foot: 456 }),
    computer(stage, { x: 346, y: 22, w: 600, h: 392, image: "macbook", foot: 456 }),
  ];
  const keys = keyboard(stage, { x: 24, y: 462, w: 262, h: 70 });
  const drag = mouse(stage, { x: 312, y: 462, w: 160, h: 70, size: 58 });
  const edge = seam(stage, { x: EDGE - 1, y: 56, h: 320 });

  const source = folder(screens[0].glass, FOLDERS[0]);
  const target = folder(screens[1].glass, FOLDERS[1]);
  const files = [["text", 54], ["photo", 64], ["poster", 48], ["table", 58]].map(([kind, long], i) => item(source, kind, i, long));
  files.forEach((f) => f.select(0));
  [["table", 52], ["text", 62]].forEach(([kind, long], i) => item(target, kind, i, long).select(0));
  const arrived = item(target, "poster", 2, 48);
  arrived.node.style.transformOrigin = "60px 42px";
  const aim = el(target, "", { inset: 0, borderRadius: 8, border: "5px solid #ffb020", boxShadow: "inset 0 0 22px rgb(255 176 32 / .35)" });

  const note = pane(screens[1].glass, { ...NOTE, bar: 26 });
  const bar = note.firstChild;
  [[18, 44, 92], [118, 44, 58], [18, 62, 128]].forEach(([left, top, width]) => words(note, left, top, width, 8));
  const text = LINES.map((pattern, i) => typed(note, { x: 18, y: 94 + i * 28, pattern, size: 12, step: 8, gap: 7 }));
  const tap = strokes(KEYS, ...TYPING);
  const show = progress(screens[1].glass);

  // What hangs on the pointer: the file itself, then a small icon.
  const full = el(stage, "", { left: 0, top: 0, width: WIDE, height: 76, zIndex: 30, filter: "drop-shadow(0 14px 14px rgb(4 16 28 / .45))" });
  file(full, "poster", WIDE);
  const small = el(stage, "", { left: 0, top: 0, width: 66, height: 66, borderRadius: 15, zIndex: 30, background: "#fff", boxShadow: "0 12px 22px rgb(4 16 28 / .5), 0 0 0 4px rgb(255 176 32 / .95)" });
  file(small, "poster", 48, { left: "9px", top: "7px" });
  const arrow = pointer(stage, 54);

  const cross = crossings((t) => (move(t)[0] < EDGE ? 0 : 1), DURATION);
  const [over] = cross.times;
  return {
    duration: DURATION, poster: 6.6,
    render(t) {
      const at = move(t);
      const held = t >= PRESS && t < DROP;
      screens.forEach((s, i) => s.active(cross.lit(t, i)));
      edge(t, cross.times);
      files[2].select(ramp(t, PRESS, 0.05));
      const lift = easeOut(ramp(t, PRESS + 0.15, 0.3));
      const change = ramp(t, over - 0.05, 0.25);
      full.style.opacity = held ? 0.88 * lift * (1 - change) : 0;
      full.style.transform = `translate(${at[0] - 41 + 36 * change}px, ${at[1] - 48 - 6 * lift + 54 * change}px) rotate(${-3 * lift}deg) scale(${mix(1, 0.8, change)})`;
      // Let go: it goes to the corner of the screen, where its progress is shown.
      const leave = ramp(t, DROP, 0.4);
      const goal = [GLASS[1].x + 584 - 12 - 236 - 8, GLASS[1].y + 34];
      small.style.opacity = change * (1 - ramp(leave, 0.6, 0.4));
      small.style.transform = `translate(${mix(at[0] + 4, goal[0], easeOut(leave))}px, ${mix(at[1] + 10, goal[1], easeOut(leave))}px) scale(${mix(0.8, 1, change) * mix(1, 0.6, leave)})`;
      aim.style.opacity = t < DROP ? ramp(t, 2.3, 0.25) : 1 - ramp(t, DROP + 0.05, 0.35);
      const shown = pop(t, HERE);
      arrived.node.style.opacity = Math.min(1, shown);
      arrived.node.style.transform = `scale(${mix(0.6, 1, shown)})`;
      arrived.select(1);
      show(t);

      const count = tap.count(t);
      bar.style.background = t >= CLICK ? "#dfe7ec" : "#eceff1";
      let rest = count;
      LINES.forEach((pattern, i) => {
        const length = pattern.reduce((sum, n) => sum + n + 1, 0);
        const active = t >= CLICK && rest >= 0 && (rest < length || i === LINES.length - 1);
        text[i](clamp(rest, 0, length), active && (t < TYPING[1] || Math.floor((t - TYPING[1]) / 0.5) % 2 === 0));
        rest = active ? -1 : rest - length;
      });
      keys(tap.down(t));
      drag([(at[0] - 480) / 420, (at[1] - 230) / 200], held);
      arrow.draw(t, at, { clicks: [PRESS, CLICK], pressed: held });
    },
  };
}
