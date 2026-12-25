// A laptop, a desktop PC and a Linux workstation. The keyboard and mouse
// are plugged into the one in the middle; the pointer visits all three.
import { easeOut, el, mix, path, pointer, ramp, svg } from "../lib.js";
import { AMBER, cables, chart, chevron, computer, desk, follow, held, keyboard, KEYBOARD, mouseOnMat, seam, shell, strokes, typed, wallpapers, windowOn, words } from "../desk.js";

const DURATION = 9.6;
const HOME = [560, 208];
const PLAY = [96, 222];
const SHELL = [842, 236];
const CLICK_PLAY = 1.75;
const CLICK_SHELL = 4.85;
const ENTER = 6.85;
const move = path([
  [0, ...HOME], [0.35, ...HOME], [1.6, ...PLAY, 30], [2.5, ...PLAY], [4.6, ...SHELL, -46], [5.1, ...SHELL], [5.5, SHELL[0] + 46, SHELL[1] + 14, 4],
  [7.4, SHELL[0] + 46, SHELL[1] + 14], [DURATION - 0.4, ...HOME, 24], [DURATION, ...HOME],
]);
const KEYS = [..."CARGO", " ", ..."RUN", " ", ..."FAST"];

function player(glass) {
  const win = windowOn(glass, { x: 26, y: 36, w: 182, h: 104, head: 0 });
  const cover = el(win, "", { left: 12, top: 12, width: 42, height: 42, borderRadius: 7, backgroundImage: "url(/wallpapers/dawn.svg)", backgroundSize: "cover", backgroundPosition: "50% 60%" });
  cover.style.boxShadow = "0 2px 5px rgb(4 16 28 / .3)";
  const bars = [...Array(11).keys()].map((i) => el(win, "", { left: 66 + i * 9.6, top: 16, width: 6, height: 34, borderRadius: 3, background: "#b0447c", transformOrigin: "50% 100%" }));
  const track = el(win, "", { left: 62, right: 14, top: 78, height: 6, borderRadius: 3, background: "#dbe2e5" });
  const done = el(track, "", { left: 0, top: 0, height: 6, borderRadius: 3, background: "#b0447c" });
  const button = el(win, "", { left: 13, top: 62, width: 38, height: 32, borderRadius: 16, background: "#6b2460" });
  const icons = [`<path d="M14.5 9.5 L26 16 L14.5 22.5Z" fill="#fff" stroke="#fff" stroke-width="2" stroke-linejoin="round"/>`,
    `<path d="M15 11v10M23 11v10" stroke="#fff" stroke-width="4.5" stroke-linecap="round"/>`].map((d) => svg(button, 38, 32, d));
  icons.forEach((icon) => (icon.style.position = "absolute"));
  return (t) => {
    const on = ramp(t, CLICK_PLAY + 0.05, 0.12) * (1 - ramp(t, DURATION - 0.75, 0.4));
    icons[0].style.opacity = 1 - on;
    icons[1].style.opacity = on;
    done.style.width = `${16 + Math.max(0, t - CLICK_PLAY) * 9 * on}px`;
    bars.forEach((bar, i) => (bar.style.transform = `scaleY(${mix(0.2, 0.58 + 0.42 * Math.sin(t * (7 + (i % 4) * 1.7) + i * 1.9), on)})`));
  };
}

export default async function ({ stage }) {
  await wallpapers("dunes", "harbor", "night", "dawn");
  desk(stage, 312);
  const laptop = computer(stage, { x: 30, y: 122, w: 252, h: 176, image: "dunes", system: "mac", shape: "laptop" });
  const middle = computer(stage, { x: 303, y: 16, w: 372, h: 246, image: "harbor", system: "pc", shape: "monitor", foot: 330, frame: 10 });
  const linux = computer(stage, { x: 692, y: 96, w: 254, h: 184, image: "night", system: "linux", shape: "monitor", foot: 324 });

  const play = player(laptop.glass);
  const report = windowOn(middle.glass, { x: 24, y: 22, w: 238, h: 158, system: "pc" });
  words(report, { x: 16, y: 38, widths: [84], size: 11, color: "#17466b" });
  words(report, { x: 16, y: 56, widths: [52, 38], size: 7 });
  words(report, { x: 16, y: 69, widths: [34, 48], size: 7 });
  chart(report, { x: 18, y: 86, w: 108, h: 54, values: [0.45, 0.7, 0.55, 0.85, 1] });
  svg(report, 76, 76, `<circle cx="38" cy="38" r="26" fill="none" stroke="#dbe4ea" stroke-width="15"/>
    <circle cx="38" cy="38" r="26" fill="none" stroke="${AMBER}" stroke-width="15" stroke-dasharray="104 164" transform="rotate(-90 38 38)"/>`)
    .setAttribute("style", "position:absolute;left:146px;top:54px");

  const [w, h] = [linux.width, linux.height];
  const top = 21;
  const code = windowOn(linux.glass, { x: 7, y: top, w: w / 2 - 10, h: 72, system: "linux" });
  shell(code, { x: 10, y: 12, step: 14, rows: [[0, [26, "#c792ea"], [40, "#dfe7ea"]], [0, [12, "#171529"], [52, "#6cc3bd"]], [0, [12, "#171529"], [30, AMBER], [22, "#6d6a8c"]], [0, [20, "#c792ea"]]] });
  const load = windowOn(linux.glass, { x: w / 2 + 3, y: top, w: w / 2 - 10, h: 72, system: "linux" });
  const meters = ["#8fe0b0", AMBER, "#6cc3bd"].map((background, i) => {
    el(load, "", { left: 11, right: 11, top: 13 + i * 18, height: 9, borderRadius: 4, background: "#2e2b4a" });
    return el(load, "", { left: 11, top: 13 + i * 18, height: 9, borderRadius: 4, background });
  });
  const term = windowOn(linux.glass, { x: 7, y: top + 78, w: w - 14, h: h - top - 85, system: "linux" });
  chevron(term, 12, 15, 11);
  const text = typed(term, { x: 32, y: 14, pattern: [5, 3, 4], size: 12, step: 9.6, gap: 8, color: "#eef2f4" });
  const answer = [[70, 54], [104]].map((widths, i) => words(term, { x: 14, y: 36 + i * 13, widths, size: 7, gap: 5, color: i ? "#8fe0b0" : "#7f7ba6" }));

  const typing = strokes(KEYS, 5.45, 6.65);
  const enter = strokes(["⏎"], ENTER - 0.05, ENTER + 0.13);
  cables(stage, ["M470 322 C470 350 436 336 436 366", "M508 322 C508 352 742 326 748 372"]);
  const board = keyboard(stage, { x: 156, y: 362, scale: 500 / KEYBOARD.w });
  const mouse = mouseOnMat(stage, { x: 680, y: 358, w: 172, h: 168, scale: 1 });
  const on = follow(move, (x) => (x < 292 ? 0 : x < 683 ? 1 : 2), DURATION);
  const edges = [seam(stage, { x: 288, y: 138, w: 8, h: 132 }, on.hops, 0, 1), seam(stage, { x: 679, y: 112, w: 8, h: 152 }, on.hops, 1, 2)];
  const arrow = pointer(stage, 48);
  return {
    duration: DURATION, poster: 6.4, seamless: true,
    render(t) {
      const at = move(t);
      const clicks = [CLICK_PLAY, CLICK_SHELL];
      [laptop, middle, linux].forEach((screen, i) => screen.active(on.level(i, t)));
      edges.forEach((edge) => edge(t));
      play(t);
      const back = 1 - ramp(t, DURATION - 0.75, 0.4);
      const focus = t >= CLICK_SHELL && t < 7.6;
      term.style.boxShadow = focus ? `0 0 0 2.5px ${AMBER}` : "0 0 0 1.5px #6f63b8";
      const typedKeys = t < DURATION - 0.55 ? typing.count(t) : 0;
      text(typedKeys, focus && t < ENTER ? t > 5.4 || (t * 1.6) % 1 < 0.6 : false);
      answer.forEach((line, i) => line.forEach((block) => (block.style.opacity = ramp(t, ENTER + 0.15 + i * 0.25, 0.1) * back)));
      // The machine gets busy while it runs the command.
      const busy = easeOut(ramp(t, ENTER, 0.6)) * back;
      meters.forEach((meter, i) => (meter.style.width = `${mix([22, 36, 28][i], [74, 62, 80][i], busy)}px`));
      board.draw((name) => typing.down(t)(name) || enter.down(t)(name));
      mouse.draw(at, held(t, clicks));
      arrow.draw(t, at, { clicks });
    },
  };
}
