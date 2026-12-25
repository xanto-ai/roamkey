// A Mac and a PC next to each other, and one keyboard and mouse for both.
// The keyboard types where the pointer is.
import { easeOut, el, path, pointer, ramp } from "../lib.js";
import { NAVY, cables, computer, desk, follow, held, keyboard, KEYBOARD, list, mouseOnMat, photo, seam, strokes, typed, windowOn, words } from "../desk.js";

const DURATION = 9;
const HOME = [250, 246];
const FIELD = [650, 226];
const CHECK = [83, 154];
const CLICK_FIELD = 1.75;
const ENTER = 4.35;
const CLICK_CHECK = 6.75;
const move = path([
  [0, ...HOME], [0.35, ...HOME], [1.6, ...FIELD, -34], [2.0, ...FIELD], [2.45, FIELD[0] + 118, FIELD[1] + 26, 6],
  [4.7, FIELD[0] + 118, FIELD[1] + 26], [6.45, ...CHECK, 40], [7.3, ...CHECK], [8.7, ...HOME, -16], [DURATION, ...HOME],
]);
const PATTERN = [5, 3, 6, 4];
const KEYS = [..."LUNCH", " ", ..."AND", " ", ..."COFFEE", " ", ..."SOON"];

export default async function ({ stage }) {
  desk(stage, 330);
  const mac = computer(stage, { x: 18, y: 18, w: 454, h: 284, image: "studio", system: "mac", shape: "monitor", foot: 346, frame: 10 });
  const pc = computer(stage, { x: 488, y: 18, w: 454, h: 284, image: "office", system: "pc", shape: "monitor", foot: 346, frame: 10 });

  photo(windowOn(mac.glass, { x: 226, y: 118, w: 182, h: 124 }), "macbook");
  const notes = windowOn(mac.glass, { x: 26, y: 42, w: 232, h: 172 });
  words(notes, { x: 20, y: 40, widths: [92], size: 14, color: NAVY });
  const tick = list(notes, { x: 20, y: 74, rows: [[72, 46], [54, 66], [96]], step: 31, box: 22 });
  tick(0, 1);

  const chat = windowOn(pc.glass, { x: 46, y: 18, w: 340, h: 204, system: "pc", head: 26 });
  const ask = el(chat, "", { left: 16, top: 40, width: 172, height: 40, borderRadius: "14px 14px 14px 3px", background: "#e3e9ec" });
  words(ask, { x: 15, y: 14, widths: [44, 58, 26], size: 12, color: "#8195a3" });
  const sent = el(chat, "", { right: 16, top: 92, width: 226, height: 40, borderRadius: "14px 14px 3px 14px", background: NAVY });
  words(sent, { x: 16, y: 14, widths: [55, 33, 66, 24], size: 12, color: "#d7e3ec" });
  const field = el(chat, "", { left: 16, right: 16, bottom: 14, height: 44, borderRadius: 9, background: "#fff" });
  const text = typed(field, { x: 14, y: 15, pattern: PATTERN, size: 14, step: 10.5, gap: 8 });

  const typing = strokes(KEYS, 2.55, 4.1);
  const enter = strokes(["⏎"], ENTER - 0.05, ENTER + 0.13);
  // The host: its cable goes to the keyboard.
  cables(stage, ["M245 344 C245 372 300 352 330 380"]);
  const board = keyboard(stage, { x: 134, y: 372, scale: 498 / KEYBOARD.w });
  const mouse = mouseOnMat(stage, { x: 656, y: 366, w: 176, h: 162, scale: 1 });
  const on = follow(move, (x) => (x < 480 ? 0 : 1), DURATION);
  const edge = seam(stage, { x: 476, y: 44, w: 8, h: 232 }, on.hops, 0, 1);
  const arrow = pointer(stage, 50);
  return {
    duration: DURATION, poster: 3.95, seamless: true,
    render(t) {
      const at = move(t);
      const clicks = [CLICK_FIELD, CLICK_CHECK];
      mac.active(on.level(0, t));
      pc.active(on.level(1, t));
      edge(t);
      const focus = t >= CLICK_FIELD && t < 5.1;
      field.style.boxShadow = focus ? "inset 0 0 0 3px #ffb020" : "inset 0 0 0 2px #c3ccd0";
      text(t < ENTER ? typing.count(t) : 0, focus && (t < 2.5 || t > ENTER ? (t * 1.6) % 1 < 0.6 : true));
      const shown = easeOut(ramp(t, ENTER, 0.25)) * (1 - ramp(t, DURATION - 0.8, 0.45));
      sent.style.opacity = shown;
      sent.style.transform = `translateY(${(1 - shown) * 16}px)`;
      tick(1, ramp(t, CLICK_CHECK, 0.2) * (1 - ramp(t, DURATION - 0.8, 0.45)));
      board.draw((name) => typing.down(t)(name) || enter.down(t)(name));
      mouse.draw(at, held(t, clicks));
      arrow.draw(t, at, { clicks });
    },
  };
}
