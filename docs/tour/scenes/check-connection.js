// The line between two computers is broken. Four things are checked in the
// order of the guide "computers cannot connect": RoamKey is open, the card
// of the computer is in the arrangement on the host, both are on one network, and the firewall lets it
// through. Then the line joins and the pointer goes across. An illustration.
import { clamp, easeOut, el, glide, mix, path, pointer, pulse, ramp, svg } from "../lib.js";
import { computer, crossings, icon, pane, pop, room, words } from "../marks.js";

const DURATION = 9;
const STEPS = [1.45, 2.4, 3.35, 4.3];
const CHECK = 0.55;
const JOIN = 5.35;
const CLICK = 7.7;
const EDGES = [332, 628];
const WIRE = 134;
const TARGET = [764, 178];
const move = path([
  [0, 196, 176], [0.25, 196, 176], [0.95, 308, 140, -8], [1.25, 292, 146], [1.9, 224, 184, 6], [6.0, 224, 184], [7.4, ...TARGET, -26], [DURATION, ...TARGET],
]);

const screenGlyph = (x, y, w, fill = "#17466b") =>
  `<rect x="${x}" y="${y}" width="${w}" height="${w * 0.66}" rx="${w * 0.1}" fill="${fill}"/><rect x="${x + w * 0.09}" y="${y + w * 0.09}" width="${w * 0.82}" height="${w * 0.48}" rx="2" fill="#8fc9e6"/><path d="M${x + w / 2} ${y + w * 0.66}v${w * 0.14}M${x + w * 0.28} ${y + w * 0.83}h${w * 0.44}" stroke="${fill}" stroke-width="${w * 0.1}" stroke-linecap="round"/>`;

/** The pictures of the four checks, 132 by 112; each returns `draw(0..1)`. */
const PICTURES = [
  (box) => {
    const win = el(box, "win", { left: 6, top: 4, width: 120, height: 104, borderRadius: 10, boxShadow: "0 0 0 3px #17466b" });
    el(win, "bar", { height: 20, background: "#d5dee4" });
    [0, 1, 2].forEach((i) => el(win, "", { left: 9 + i * 12, top: 6, width: 8, height: 8, borderRadius: 4, background: "#8b9aa5" }));
    const logo = el(win, "", { left: 30, top: 31, width: 60, height: 60 }).appendChild(Object.assign(new Image(), { src: "/logo.svg", width: 60, height: 60 }));
    return (p) => (logo.style.transform = `scale(${1 + 0.18 * Math.sin(Math.PI * p)})`);
  },
  (box) => {
    // The arrangement with the host and a free place, and a card under it.
    const [w, h] = [50, 38];
    const [free, waiting] = [[68, 15], [41, 67]];
    svg(box, 132, 112, `<rect x="4" y="3" width="124" height="106" rx="13" fill="#fff" stroke="#17466b" stroke-width="3"/>
      <rect x="9" y="9" width="114" height="50" rx="8" fill="#d9e6ef"/><rect x="${waiting[0]}" y="${waiting[1]}" width="${w}" height="${h}" rx="6" fill="#e6ecf0"/>
      <rect x="${free[0]}" y="${free[1]}" width="${w}" height="${h}" rx="6" fill="none" stroke="#17466b" stroke-width="2.4" stroke-dasharray="5 4"/>`);
    const tile = (image, [left, top]) => el(box, "", { left, top, width: w, height: h, borderRadius: 6, backgroundImage: `url(/wallpapers/${image}.svg)`, backgroundSize: "cover",
      backgroundPosition: "50% 50%", boxShadow: "0 2px 5px rgb(4 16 28 / .4)" });
    tile("studio", [13, free[1]]);
    const joint = el(box, "", { left: 63.75, top: free[1] + 6, width: 3.5, height: h - 12, borderRadius: 2, background: "#ffb020" });
    const card = tile("office", [0, 0]);
    const hand = svg(card, 26, 28, `<path d="M3 2 L23 10.5 L14.2 14.8 L10 24Z" fill="#fff" stroke="#0b2a43" stroke-width="3" stroke-linejoin="round"/>`);
    Object.assign(hand.style, { position: "absolute", left: "26px", top: "17px", overflow: "visible" });
    return (p) => {
      const s = glide(clamp(p * 1.25));
      const up = Math.sin(Math.PI * s);
      card.style.transform = `translate(${mix(waiting[0], free[0], s)}px, ${mix(waiting[1], free[1], s)}px) scale(${1 + 0.1 * up})`;
      joint.style.opacity = clamp(p * 5 - 4);
    };
  },
  (box) => {
    const node = svg(box, 132, 112, `<rect x="4" y="3" width="124" height="106" rx="13" fill="#fff" stroke="#17466b" stroke-width="3"/>
      ${screenGlyph(12, 67, 34)}${screenGlyph(86, 67, 34)}<path d="M53 86h26" stroke="#17466b" stroke-width="5" stroke-linecap="round" stroke-dasharray="1 11.5"/>
      <g fill="none" stroke="#d88700" stroke-width="7" stroke-linecap="round"><path d="M66 57v.1" stroke-width="10"/><path d="M53.5 46a18 18 0 0 1 25 0"/><path d="M43.5 35a32 32 0 0 1 45 0"/><path d="M33.5 24a46 46 0 0 1 65 0"/></g>`);
    const arcs = [...node.querySelectorAll("g path")];
    return (p) => arcs.forEach((a, i) => (a.style.opacity = mix(0.22, 1, clamp(p * 5 - i))));
  },
  (box) => {
    const bricks = [];
    [0, 1, 2, 3, 4].forEach((row) => {
      const cuts = row % 2 ? [0, 40, 92, 132] : [0, 22, 66, 110, 132];
      cuts.slice(1).forEach((end, i) => bricks.push(`<rect x="${cuts[i] + 1.5}" y="${row * 22 + 2.5}" width="${end - cuts[i] - 3}" height="19" rx="3" fill="${(row + i) % 3 ? "#cf7a4a" : "#b9623a"}"/>`));
    });
    svg(box, 132, 112, bricks.join(""));
    const door = el(box, "", { left: 36, top: 24, width: 60, height: 65, borderRadius: 6, background: "#0b2a43", overflow: "hidden", boxShadow: "0 0 0 4px #fff" });
    const shut = el(door, "", { inset: 0, background: "repeating-linear-gradient(#8d9aa2 0 9px, #75848d 9px 12px)" });
    const arrow = svg(box, 84, 46, `<path d="M8 23H70M52 8L70 23L52 38" fill="none" stroke="#fff" stroke-width="19" stroke-linecap="round" stroke-linejoin="round"/><path d="M8 23H70M52 8L70 23L52 38" fill="none" stroke="#ffb020" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>`);
    Object.assign(arrow.style, { position: "absolute", left: "24px", top: "33px", overflow: "visible" });
    return (p) => {
      shut.style.transform = `translateY(${-100 * glide(clamp(p * 1.8))}%)`;
      const s = easeOut(clamp(p * 1.8 - 0.8));
      arrow.style.opacity = clamp(s * 3);
      arrow.style.transform = `translateX(${mix(-46, 0, s)}px)`;
    };
  },
];

export default async function ({ stage }) {
  room(stage, 268);
  const host = computer(stage, { x: 42, y: 26, w: 286, h: 212, image: "studio", foot: 278 });
  const other = computer(stage, { x: 632, y: 26, w: 286, h: 212, image: "office", foot: 278, bar: "task" });

  const list = pane(host.glass, { x: 22, y: 34, w: 116, h: 116 });
  [64, 48, 58].forEach((width, i) => {
    el(list, "", { left: 11, top: 30 + i * 27, width: 14, height: 14, borderRadius: 4, background: i ? "#dbe4ea" : "#17466b" });
    words(list, 33, 33 + i * 27, width, 8);
  });
  const win = pane(other.glass, { x: 42, y: 26, w: 186, h: 126, square: true });
  words(win, 16, 32, 120, 9);
  words(win, 16, 51, 86, 9);
  const button = el(win, "", { left: 16, right: 16, top: 76, height: 34, borderRadius: 8 });
  const tick = icon(button, "check", 26, "#0b2a43", { left: "64px", top: "4px" });

  // Two halves of a cable: a plug and a socket that slide together.
  const cable = svg(stage, 960, 540, `<g fill="none" stroke-linecap="round"><path stroke-width="17" stroke="#0b2a43"/><path stroke-width="17" stroke="#0b2a43"/><path stroke-width="9"/><path stroke-width="9"/></g>
    <g><path d="M36 -12h14M36 12h14" stroke="#eef4f7" stroke-width="7" stroke-linecap="round"/><path d="M-4 -13h12l6 -9h18a5 5 0 0 1 5 5v34a5 5 0 0 1 -5 5h-18l-6 -9h-12Z" fill="#c5ced3" stroke="#0b2a43" stroke-width="4" stroke-linejoin="round"/></g>
    <g><path d="M4 -13h-12l-6 -9h-22a5 5 0 0 0 -5 5v34a5 5 0 0 0 5 5h22l6 -9h12Z" fill="#c5ced3" stroke="#0b2a43" stroke-width="4" stroke-linejoin="round"/></g>`);
  Object.assign(cable.style, { position: "absolute", left: 0, top: 0, zIndex: 10 });
  const [cords, plug, socket] = cable.children;
  const halo = el(stage, "", { left: 480 - 70, top: WIRE - 70, width: 140, height: 140, borderRadius: 70, background: "radial-gradient(rgb(255 212 131 / .95), rgb(255 176 32 / .4) 40%, rgb(255 176 32 / 0) 70%)", zIndex: 9 });
  const stop = el(stage, "", { left: 480 - 27, top: WIRE - 92, width: 54, height: 54, borderRadius: 27, background: "#e0564a", zIndex: 11, boxShadow: "0 7px 16px rgb(3 14 24 / .45)" });
  icon(stop, "cross", 36, "#fff", { left: "9px", top: "9px" });
  const done = el(stage, "", { left: 480 - 27, top: WIRE - 92, width: 54, height: 54, borderRadius: 27, background: "#2f9e7d", zIndex: 11, boxShadow: "0 7px 16px rgb(3 14 24 / .45)" });
  icon(done, "check", 36, "#fff", { left: "9px", top: "9px" });

  const rail = el(stage, "", { left: 120, top: 412, width: 720, height: 8, borderRadius: 4, background: "#081f30" });
  const run = el(rail, "", { left: 0, top: 0, height: 8, borderRadius: 4, background: "#2f9e7d" });
  const cards = STEPS.map((at, i) => {
    const node = el(stage, "", { left: 28 + i * 230, top: 318, width: 214, height: 194, borderRadius: 24 });
    const light = el(node, "", { inset: 0, borderRadius: 24, background: "linear-gradient(#ffffff, #e6edf1)" });
    const ring = el(node, "", { inset: -5, borderRadius: 29, border: "6px solid #ffb020", boxShadow: "0 0 30px rgb(255 176 32 / .55)" });
    const box = el(node, "", { left: 41, top: 43, width: 132, height: 112, transform: "scale(1.2)" });
    const draw = PICTURES[i](box);
    const badge = el(node, "", { right: -9, top: -13, width: 60, height: 60, borderRadius: 30, background: "#2f9e7d", border: "5px solid #fff", boxShadow: "0 7px 14px rgb(3 14 24 / .45)" });
    icon(badge, "check", 38, "#fff", { left: "6px", top: "6px" });
    return (t) => {
      const on = ramp(t, at, 0.2);
      const now = pulse(t, at, STEPS[i + 1] ?? JOIN - 0.1, 0.2);
      node.style.background = "#1a4663";
      node.style.boxShadow = `0 ${mix(6, 16, on)}px ${mix(12, 28, on)}px rgb(3 14 24 / .42), inset 0 0 0 2px rgb(150 195 220 / .22)`;
      node.style.transform = `translateY(${-7 * glide(now)}px)`;
      light.style.opacity = on;
      ring.style.opacity = now;
      box.style.opacity = mix(0.42, 1, on);
      box.style.filter = `grayscale(${1 - on})`;
      draw(ramp(t, at + 0.05, 0.6));
      badge.style.transform = `scale(${pop(t, at + CHECK, 0.3)})`;
    };
  });
  const arrow = pointer(stage, 50);
  const side = (t) => (move(t)[0] < 480 ? 0 : 1);
  const cross = crossings(side, DURATION);

  return {
    duration: DURATION, poster: 3.98,
    render(t) {
      const at = move(t);
      const joined = glide(ramp(t, JOIN, 0.4));
      // The plug's pins end in the socket when both are at the middle.
      const [a, b] = [mix(404, 450, joined), mix(552, 508, joined)];
      const sag = mix(26, 7, joined);
      const [left, right] = [`M${EDGES[0]} ${WIRE} C${EDGES[0] + 34} ${WIRE + sag}, ${a - 40} ${WIRE + sag * 0.6}, ${a} ${WIRE}`, `M${EDGES[1]} ${WIRE} C${EDGES[1] - 34} ${WIRE + sag}, ${b + 40} ${WIRE + sag * 0.6}, ${b} ${WIRE}`];
      const live = ramp(t, JOIN + 0.3, 0.2);
      [...cords.children].forEach((cord, i) => {
        cord.setAttribute("d", i % 2 ? right : left);
        if (i > 1) cord.setAttribute("stroke", live > 0.5 ? "#ffb020" : "#7f98a8");
      });
      plug.setAttribute("transform", `translate(${a} ${WIRE})`);
      socket.setAttribute("transform", `translate(${b} ${WIRE})`);
      halo.style.opacity = pulse(t, JOIN + 0.28, JOIN + 1.0, 0.12);
      halo.style.transform = `scale(${0.7 + 0.5 * ramp(t, JOIN + 0.28, 0.7)})`;
      const bump = Math.sin(Math.PI * ramp(t, 0.9, 0.35));
      stop.style.transform = `scale(${(1 + 0.22 * bump) * (1 - ramp(t, JOIN + 0.1, 0.2))})`;
      done.style.transform = `scale(${pop(t, JOIN + 0.35)})`;
      run.style.width = `${240 * STEPS.slice(1).reduce((sum, s) => sum + glide(ramp(t, s - 0.25, 0.25)), 0)}px`;
      cards.forEach((draw) => draw(t));
      host.active(cross.lit(t, 0));
      other.active(cross.lit(t, 1));
      const hit = t >= CLICK;
      button.style.background = hit ? "#ffb020" : "#d5dee4";
      button.style.transform = `scale(${1 - 0.05 * Math.sin(Math.PI * ramp(t, CLICK, 0.2))})`;
      tick.style.opacity = ramp(t, CLICK, 0.15);
      arrow.draw(t, at, { clicks: [CLICK] });
    },
  };
}
