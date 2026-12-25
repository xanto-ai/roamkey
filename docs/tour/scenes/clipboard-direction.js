// Two computers, one lane for each direction of the clipboard, and a switch
// on each lane. With one switch off, only that direction stops. An
// illustration.
import { clamp, el, glide, mix, path, pointer, ramp, svg } from "../lib.js";
import { computer, keyboard, mouse, room, toggle } from "../marks.js";

const DURATION = 9.8;
const [UP, DOWN] = [186, 334];
const SWITCH = { up: [480, 82], down: [480, 440] };
const [LEFT, RIGHT] = [318, 642];
const OFF = 4.05;
const ON = 8.6;
const AMBER = { main: "#ffb020", dark: "#d88700" };
const TEAL = { main: "#3aa89f", dark: "#1f7f86" };
/** [copied at, from the left?, colour, stopped?] */
const COPIES = [[0.3, true, AMBER], [2.25, false, TEAL], [4.55, true, AMBER, true], [5.75, false, TEAL]];
const TRIP = 1.05;
const GATE = 402;
const REST = [566, 478];
const move = path([
  [0, ...REST], [2.8, ...REST], [3.9, SWITCH.up[0] + 14, SWITCH.up[1] + 8, 30], [4.25, SWITCH.up[0] + 14, SWITCH.up[1] + 8], [4.95, 566, 118, 8], [7.6, 566, 118],
  [8.45, SWITCH.up[0] - 14, SWITCH.up[1] + 8, -8], [8.8, SWITCH.up[0] - 14, SWITCH.up[1] + 8], [DURATION - 0.1, ...REST, -26], [DURATION, ...REST],
]);

/** A sheet of copied text in the colour of the computer it comes from. */
function sheet(parent, w, h, style = {}) {
  const node = el(parent, "", { width: w, height: h, borderRadius: w * 0.12, background: "#fff", overflow: "hidden", ...style });
  const head = el(node, "", { left: 0, top: 0, right: 0, height: h * 0.17 });
  const rows = [0.66, 0.5, 0.66, 0.38].map((k, i) => el(node, "", { left: w * 0.17, top: h * (0.31 + i * 0.155), width: w * k, height: h * 0.07, borderRadius: h * 0.035 }));
  return { node, paint({ main, dark }) {
    head.style.background = main;
    rows.forEach((r) => (r.style.background = dark));
  } };
}

/** A large clipboard on a screen, holding the last sheet. */
function board(glass) {
  const node = el(glass, "", { left: 63, top: 44, width: 150, height: 188, borderRadius: 18, background: "#14415f", boxShadow: "0 12px 26px rgb(4 16 28 / .5), inset 0 0 0 3px rgb(255 255 255 / .16)" });
  const papers = [0, 1].map(() => sheet(node, 118, 144, { left: 16, top: 28, borderRadius: 7 }));
  el(node, "", { left: 45, top: -11, width: 60, height: 28, borderRadius: 9, background: "linear-gradient(#e4eaed, #aebac1)", boxShadow: "0 3px 7px rgb(4 16 28 / .4)" });
  el(node, "", { left: 68, top: -4, width: 14, height: 9, borderRadius: 5, background: "#6b7c88" });
  return { node, papers };
}

export default async function ({ stage }) {
  room(stage, 462);
  const screens = [
    computer(stage, { x: 20, y: 84, w: 292, h: 316, image: "studio", foot: 472 }),
    computer(stage, { x: 648, y: 84, w: 292, h: 316, image: "office", foot: 472, bar: "task" }),
  ];
  const boards = screens.map((s) => board(s.glass));
  keyboard(stage, { x: 24, y: 482, w: 190, h: 50 })();
  mouse(stage, { x: 228, y: 480, w: 60, h: 54, size: 42 })([0, 0]);

  // A lane is a groove with arrows, which light up around a passing sheet.
  const lane = (y, right) => {
    const node = el(stage, "", { left: LEFT, top: y - 52, width: RIGHT - LEFT, height: 104, background: "#0c2c43", overflow: "hidden", boxShadow: "inset 0 5px 12px rgb(3 14 24 / .55), inset 0 -2px 0 rgb(140 190 220 / .18)" });
    const light = el(node, "", { inset: 0, background: right ? "linear-gradient(90deg, rgb(255 176 32 / .42), rgb(255 176 32 / .14))" : "linear-gradient(90deg, rgb(58 168 159 / .18), rgb(58 168 159 / .5))" });
    const arrows = [...Array(7)].map(() => svg(node, 34, 44, `<path d="${right ? "M10 7 L24 22 L10 37" : "M24 7 L10 22 L24 37"}" fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>`));
    arrows.forEach((a, i) => Object.assign(a.style, { position: "absolute", top: "30px", left: `${9 + i * 45.4}px` }));
    return (open, sheetAt) => {
      light.style.opacity = open;
      arrows.forEach((a, i) => {
        const near = clamp(1 - Math.abs(LEFT + 26 + i * 45.4 - sheetAt) / 110);
        a.style.opacity = mix(0.1, 0.32 + 0.6 * near, open);
      });
    };
  };
  const lanes = [lane(UP, true), lane(DOWN, false)];

  // The switch, its post, and the bar it lets down across the lane.
  const gate = (y, [sx, sy]) => {
    const above = sy < y;
    el(stage, "", { left: sx - 5, top: above ? sy + 20 : y + 48, width: 10, height: above ? y - sy - 68 : sy - y - 60, background: "linear-gradient(90deg, #8d9aa2, #c5ced3)", zIndex: 4 });
    const box = el(stage, "", { left: sx - 15, top: y - 54, width: 30, height: 108, overflow: "hidden", zIndex: 21 });
    const bar = el(box, "", { left: 5, top: 0, width: 20, height: 108, borderRadius: 7, background: "repeating-linear-gradient(-45deg, #ffffff 0 12px, #e0564a 12px 24px)", boxShadow: "inset -3px 0 5px rgb(60 10 10 / .3)" });
    const put = toggle(stage, { x: sx, y: sy, w: 116, h: 62 });
    return (on) => {
      put(on);
      bar.style.transform = `translateY(${(above ? -108 : 108) * on}px)`;
    };
  };
  const gates = [gate(UP, SWITCH.up), gate(DOWN, SWITCH.down)];

  const sheets = COPIES.map(([at, left, colour, stopped]) => {
    const s = sheet(stage, 70, 86, { left: 0, top: 0, zIndex: 20, boxShadow: "0 9px 18px rgb(3 14 24 / .5)" });
    s.paint(colour);
    return { ...s, at, left, colour, stopped };
  });
  const arrow = pointer(stage, 50);

  // What each clipboard holds, from which moment on.
  const contents = [true, false].map((left) => [[-9, TEAL], ...COPIES.flatMap(([at, from, colour, stopped]) =>
    from === left ? [[at, colour, true]] : stopped ? [] : [[at + 0.25 + TRIP, colour]])]);

  return {
    duration: DURATION, poster: 5.65, seamless: true,
    render(t) {
      const open = [t < OFF ? 1 : t < ON ? 1 - glide(ramp(t, OFF, 0.25)) : glide(ramp(t, ON, 0.25)), 1];
      gates.forEach((put, i) => put(open[i]));
      const passing = [-999, -999];
      boards.forEach(({ node, papers }, i) => {
        const past = contents[i].filter(([at]) => at <= t);
        const [since, now, copied] = past.at(-1);
        papers[0].paint(past.at(-2)?.[1] ?? now);
        papers[1].paint(now);
        const s = glide(ramp(t, since, copied ? 0.12 : 0.3));
        papers[1].node.style.transform = copied ? "none" : `translateX(${(1 - s) * (i ? -130 : 130)}px)`;
        papers[1].node.style.opacity = s;
        node.style.transform = `scale(${1 + 0.05 * Math.sin(Math.PI * ramp(t, since, 0.35))})`;
      });
      sheets.forEach(({ node, at, left, stopped }) => {
        const y = left ? UP : DOWN;
        const s = ramp(t, at + 0.15, TRIP);
        const [from, to] = left ? [LEFT - 100, RIGHT + 90] : [RIGHT + 90, LEFT - 100];
        let x = mix(from, to, 0.3 * s + 0.7 * glide(s));
        let [shown, tilt] = [Math.min(1, s / 0.12, (1 - s) / 0.12), 0];
        if (stopped) {
          const k = ramp(t, at + 0.15, 0.85);
          const since = t - at - 1.0;
          x = mix(from, GATE, k * k * (2 - k)) - (since > 0 ? 16 * Math.exp(-5 * since) * Math.abs(Math.sin(9 * since)) : 0);
          tilt = since > 0 ? -5 * Math.exp(-4 * since) * Math.sin(12 * since) : 0;
          shown = Math.min(k / 0.12, 1, 1 - ramp(t, 7.6, 0.5));
        }
        if (shown > 0) passing[left ? 0 : 1] = x;
        node.style.opacity = Math.max(0, shown);
        node.style.transform = `translate(${x - 35}px, ${y - 43}px) rotate(${tilt}deg) scale(${mix(0.7, 1, Math.min(1, s * 6))})`;
      });
      lanes.forEach((draw, i) => draw(open[i], passing[i]));
      arrow.draw(t, move(t), { clicks: [OFF, ON] });
    },
  };
}
