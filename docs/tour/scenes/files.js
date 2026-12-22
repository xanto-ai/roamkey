// Two files copied on one Mac are pasted on another. An illustration.
// Copying only announces the files; they travel when they are pasted.
import { captions, easeOut, el, mix, path, pointer, ramp, svg } from "../lib.js";
import { GLASS, pair, windowOn } from "../pair.js";

const TEXT = {
  en: { steps: ["Copy the files", "Move across", "Paste to transfer them"], source: "Design", target: "Desktop",
    names: ["Poster.pdf", "Beach.jpg", "Notes.txt", "Budget.csv"], there: "Tickets.pdf" },
  zh: { steps: ["复制文件", "鼠标移过去", "粘贴时才开始传"], source: "设计稿", target: "桌面",
    names: ["海报.pdf", "海边.jpg", "备注.txt", "预算.csv"], there: "车票.pdf" },
};

const DURATION = 10.4;
const DRAG = [1.0, 2.0];
const COPY = 2.9;
const CLICK = 5.1;
const PASTE = 6.1;
const ARRIVE = 7.0;

const PICTURES = [
  // Poster: a sheet with a big sun; beach photo; text; table; ticket.
  `<rect x="8" y="2" width="56" height="74" rx="5" fill="#17466b"/><circle cx="36" cy="32" r="16" fill="#ffb020"/><path d="M8 54 Q26 44 40 52 T64 48 V71 a5 5 0 0 1 -5 5 H13 a5 5 0 0 1 -5 -5Z" fill="#d88700"/>`,
  `<rect x="0" y="11" width="72" height="56" rx="5" fill="#fff" stroke="#d3dade" stroke-width="2"/><svg x="4" y="15" width="64" height="48" viewBox="0 0 640 400" preserveAspectRatio="xMidYMid slice"><rect width="640" height="400" fill="#6cc3bd"/><circle cx="470" cy="110" r="50" fill="#fff8e2"/><path d="M0 230 Q200 170 380 260 T640 230 V400 H0Z" fill="#1f8597"/><path d="M0 300 Q220 250 420 330 T640 310 V400 H0Z" fill="#f2dfb8"/></svg>`,
  `<path d="M13 2 H48 L64 18 V71 a5 5 0 0 1 -5 5 H13 a5 5 0 0 1 -5 -5 V7 a5 5 0 0 1 5 -5Z" fill="#fff" stroke="#c3ccd0" stroke-width="2"/><path d="M18 30h36M18 42h36M18 54h22" stroke="#9fb0bc" stroke-width="4" stroke-linecap="round"/>`,
  `<path d="M13 2 H48 L64 18 V71 a5 5 0 0 1 -5 5 H13 a5 5 0 0 1 -5 -5 V7 a5 5 0 0 1 5 -5Z" fill="#fff" stroke="#c3ccd0" stroke-width="2"/><path d="M17 28h38v32h-38z M17 44h38 M36 28v32" fill="none" stroke="#6e9f88" stroke-width="4"/>`,
  `<rect x="4" y="18" width="64" height="42" rx="6" fill="#3a725f"/><path d="M48 18v42" stroke="#fff" stroke-width="3" stroke-dasharray="5 5"/><path d="M14 32h24M14 44h16" stroke="#fff" stroke-width="4" stroke-linecap="round"/>`,
];

function file(win, picture, name, x, y) {
  const node = el(win, "", { left: x, top: y, width: 132, height: 118 });
  const back = el(node, "", { left: 22, top: 0, width: 88, height: 86, borderRadius: 10, background: "#dbe4ea" });
  svg(node, 72, 78, PICTURES[picture]).setAttribute("style", "position:absolute;left:30px;top:4px");
  const holder = el(node, "", { left: 0, right: 0, top: 90, display: "grid", placeItems: "center" });
  const label = el(holder, "label", { position: "static" }, name);
  return { node, select(on) {
    back.style.opacity = on;
    label.style.background = on ? "#17466b" : "transparent";
    label.style.color = on ? "#fff" : "#14283a";
  } };
}

export default async function ({ stage, lang }) {
  const text = TEXT[lang];
  const [left, right] = GLASS;
  // The window on the right starts here, in stage pixels.
  const win = { x: right.x + 48, y: right.y + 46 };
  const corner = [win.x + 318, win.y + 48];
  const end = [win.x + 26, win.y + 152];
  const drop = [left.x + 262, left.y + 250];
  const move = path([
    [0, right.x + 400, right.y + 330], [0.3, right.x + 400, right.y + 330], [DRAG[0] - 0.05, ...corner, 14], [DRAG[0], ...corner],
    [DRAG[1], ...end], [3.5, ...end], [4.9, ...drop, 34], [5.5, ...drop], [6.0, drop[0] + 40, drop[1] + 72, 6],
  ]);
  const two = pair(stage, [{ name: "MacBook", image: "macbook" }, { name: "Studio Mac", image: "studio" }], move, DURATION);

  const source = windowOn(two.glass[1], { x: 48, y: 46, w: 340, h: 312, title: text.source });
  const files = text.names.map((name, i) => file(source, i, name, 24 + (i % 2) * 154, 54 + Math.floor(i / 2) * 128));
  const marquee = el(source, "", { background: "rgb(23 70 107 / .14)", border: "2px solid rgb(23 70 107 / .55)" });

  const target = windowOn(two.glass[0], { x: 48, y: 46, w: 340, h: 312, title: text.target });
  file(target, 4, text.there, 24, 54).select(0);
  const arrived = [[1, 0], [0, 1]].map(([column, row], i) => file(target, i, text.names[i], 24 + column * 154, 54 + row * 128));

  const dots = [...Array(7)].map(() => el(stage, "", { width: 16, height: 16, borderRadius: 8, background: "#ffb020",
    boxShadow: "0 0 16px rgb(255 176 32 / .9)", zIndex: 30 }));

  const caption = captions(stage, [
    { at: 0, text: text.steps[0], keys: ["⌘", "C"], press: COPY },
    { at: 3.55, text: text.steps[1] },
    { at: 5.0, text: text.steps[2], keys: ["⌘", "V"], press: PASTE },
  ]);
  const arrow = pointer(stage);
  return {
    duration: DURATION, poster: ARRIVE + 0.6,
    render(t) {
      const at = move(t);
      two.draw(t);
      const pulling = t >= DRAG[0] && t < DRAG[1];
      marquee.style.opacity = pulling ? 1 : 0;
      Object.assign(marquee.style, {
        left: `${at[0] - win.x}px`, top: `${corner[1] - win.y}px`,
        width: `${Math.max(0, corner[0] - at[0])}px`, height: `${Math.max(0, at[1] - corner[1])}px`,
      });
      files.forEach((f, i) => {
        // The rubber band reaches the right-hand file first.
        const reached = t >= DRAG[1] || (pulling && at[0] < win.x + 24 + (i % 2) * 154 + 110);
        f.select(i < 2 && reached ? 1 : 0);
        f.node.style.transform = i < 2 ? `scale(${1 - 0.05 * Math.sin(Math.PI * ramp(t, COPY, 0.3))})` : "none";
      });
      dots.forEach((dot, i) => {
        const s = ramp(t, PASTE + 0.1 + i * 0.09, 0.42);
        dot.style.opacity = s > 0 && s < 1 ? Math.sin(Math.PI * s) : 0;
        dot.style.transform = `translate(${mix(right.x + 150, left.x + 330, s) - 8}px, ${206 - 8}px)`;
      });
      arrived.forEach((f, i) => {
        const s = easeOut(ramp(t, ARRIVE + i * 0.12, 0.25));
        f.node.style.opacity = s;
        f.node.style.transform = `scale(${mix(0.8, 1, s)})`;
        f.select(t >= ARRIVE ? 1 : 0);
      });
      arrow.draw(t, at, { clicks: [DRAG[0], CLICK], pressed: pulling });
      caption.draw(t);
    },
  };
}
