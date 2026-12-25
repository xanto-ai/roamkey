// Three commands typed into a terminal, exactly as in the command line page
// and the guide. What they print is only hinted at with bars; the last one
// keeps running. An illustration.
import { el, ramp } from "../lib.js";
import { computer, keyboard, mouse, pane, room } from "../marks.js";

const DURATION = 9.4;
/** [first key, the command, bars printed by it: [when, ...[left, width]]] */
const COMMANDS = [
  [0.55, "roamkey cli help", [[0, [0, 110], [140, 540]], [0.12, [0, 150], [180, 380]]]],
  [3.2, "roamkey firewall", [[0.1, [0, 430]]]],
  [5.75, "roamkey daemon", [[0.25, [0, 90], [106, 480]], [0.8, [0, 90], [106, 360]]]],
];
const SIZE = 44;
const LINE = 47;
const BAR = 21;
const FONT = `${SIZE}px/${LINE}px Menlo, "DejaVu Sans Mono", monospace`;

/** When each key goes down: an even pace with small, fixed differences. */
const strokes = COMMANDS.flatMap(([start, text], c) => {
  let at = start;
  const keys = [...text].map((letter, i) => {
    const now = at;
    at += 0.076 + 0.018 * Math.sin(i * 2.3 + c) + (letter === " " ? 0.05 : 0);
    return { at: now, c, key: letter.toUpperCase() };
  });
  return [...keys, { at: at + 0.22, c, key: "⏎" }];
});
const enter = (c) => strokes.find((s) => s.c === c && s.key === "⏎").at;

export default async function ({ stage }) {
  room(stage, 380);
  const screen = computer(stage, { x: 40, y: 12, w: 880, h: 356, image: "forest", position: "50% 100%", foot: 392 });
  screen.active(1);
  const win = pane(screen.glass, { x: 24, y: 22, w: 816, h: 312, bar: 30 });
  Object.assign(win.style, { background: "#0b1f30", boxShadow: "0 16px 34px rgb(4 10 24 / .6), 0 0 0 1.5px rgb(170 205 230 / .28)" });
  win.firstChild.style.background = "#23455e";
  const body = el(win, "", { left: 26, right: 20, top: 36, bottom: 0, overflow: "hidden" });

  let top = 0;
  const lines = COMMANDS.map(([, text, bars], c) => {
    const row = el(body, "", { left: 0, top, height: LINE, whiteSpace: "pre", color: "#f3f8fb" });
    row.style.font = FONT;
    const prompt = el(row, "", { left: 0, top: 0, color: "#ffb020", fontWeight: 700 }, "$");
    const typed = el(row, "", { left: SIZE * 0.602 * 2, top: 0 });
    top += LINE;
    const printed = bars.map(([delay, ...parts]) => {
      const line = el(body, "", { left: 0, top, height: BAR, width: 700 });
      parts.forEach(([left, width], i) => el(line, "", { left, top: 5, width, height: 11, borderRadius: 6, background: i || parts.length === 1 ? "#4a6b82" : "#3aa89f" }));
      top += BAR;
      return { line, at: enter(c) + 0.1 + delay, bottom: top };
    });
    top += 3;
    return { row, prompt, typed, text, printed, top: row.offsetTop };
  });
  const caret = el(body, "", { width: SIZE * 0.602, height: SIZE * 1.08, borderRadius: 3, background: "#ffb020" });
  const keys = keyboard(stage, { x: 150, y: 402, w: 520, h: 130, letters: 14 });
  mouse(stage, { x: 696, y: 402, w: 128, h: 130, size: 88 })([0.1, 0]);

  return {
    duration: DURATION, poster: 8.4,
    render(t) {
      const wide = SIZE * 0.602;
      let place = [2, 0];
      let typing = false;
      lines.forEach(({ row, typed, text, printed, top: y }, c) => {
        const ready = c === 0 ? -1 : lines[c - 1].printed.at(-1).at + 0.15;
        const count = strokes.filter((s) => s.c === c && s.key !== "⏎" && s.at + 0.03 <= t).length;
        row.style.opacity = t >= ready ? 1 : 0;
        typed.textContent = text.slice(0, count);
        if (t >= ready) place = [2 + count, y];
        typing ||= count > 0 && t < enter(c);
        if (t >= enter(c) + 0.05) place = [0, y + LINE];
        printed.forEach(({ line, at, bottom }) => {
          line.style.opacity = ramp(t, at, 0.06);
          if (t >= at) place = [0, bottom];
        });
      });
      // A thinner cursor beside the bars, a full one on a line of its own.
      const beside = place[0] === 0;
      Object.assign(caret.style, { left: `${place[0] * wide}px`, top: `${place[1] + (beside ? 1 : (LINE - SIZE * 1.08) / 2)}px`, height: `${beside ? 19 : SIZE * 1.08}px`, width: `${beside ? 12 : wide}px` });
      caret.style.opacity = typing || (t * 1.25) % 1 < 0.6 ? 1 : 0;
      keys((name) => strokes.some(({ at, key }) => key === name && t >= at && t < at + 0.12));
    },
  };
}
