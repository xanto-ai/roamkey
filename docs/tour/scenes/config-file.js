// The first connection of the guide's example configuration beside the
// arrangement it stands for: changing its position moves the computer to the
// other side of the host. An illustration.
import { easeOut, el, glide, path, pointer, ramp, svg } from "../lib.js";
import { crossings, keyboard, mouse, pane, room, seam } from "../marks.js";

const DURATION = 9;
const SIZE = 27;
const CHAR = SIZE * 0.602;
const LINE = 52;
const EDITOR = { x: 20, y: 24, w: 480, h: 348, bar: 34 };
const CANVAS = { x: 514, y: 24, w: 428, h: 348, bar: 34 };
/** Where the value begins in `position = "right"`, on the stage. */
const VALUE = [EDITOR.x + 26 + 12 * CHAR, EDITOR.y + 34 + 28 + LINE * 1.5];
const SELECT = [1.2, 1.42];
const TYPE = 2.05;
const PACE = 0.17;
const SAVE = 3.2;
const SHIFT = [3.55, 0.95];

// The example's fields in the example's order; the address is one of those
// reserved for documentation. [text, colour] pairs.
const [KEY, MARK, TEXT, OTHER] = ["#9ed4f0", "#cfdde6", "#ffd483", "#7fd6cb"];
const CODE = [
  [["[[clients]]", MARK]],
  [["position", KEY], [" = ", MARK], ['"', TEXT], ["right", TEXT], ['"', TEXT]],
  [["hostname", KEY], [" = ", MARK], ['"office-pc"', TEXT]],
  [["activate_on_startup", KEY], [" = ", MARK], ["true", OTHER]],
  [["ips", KEY], [" = ", MARK], ["[", MARK], ['"192.0.2.20"', TEXT], ["]", MARK]],
];

const TILE = { w: 126, h: 96, y: CANVAS.y + 34 + 98 };
const column = (i) => CANVAS.x + 18 + i * 133;
const HOST = [column(1) + 76, TILE.y + 52];
const move = path([
  [0, 330, 330], [0.3, 330, 330], [1.1, VALUE[0] + 44, VALUE[1] + 6, 14], [2.9, VALUE[0] + 44, VALUE[1] + 6], [3.6, VALUE[0] + 96, VALUE[1] + 74, 8], [4.0, VALUE[0] + 96, VALUE[1] + 74],
  [5.5, ...HOST, 96], [5.9, ...HOST], [7.1, column(0) + 58, TILE.y + 50, 12], [DURATION, column(0) + 58, TILE.y + 50],
]);

export default async function ({ stage }) {
  room(stage, 398);
  const editor = pane(stage, EDITOR);
  Object.assign(editor.style, { background: "#0b1f30", boxShadow: "0 16px 32px rgb(3 14 24 / .5), 0 0 0 1.5px rgb(170 205 230 / .28)" });
  editor.firstChild.style.background = "#23455e";
  const unsaved = el(editor, "", { left: EDITOR.w / 2 - 7, top: 10, width: 14, height: 14, borderRadius: 7, background: "#ffb020" });
  const stripe = el(editor, "", { left: 0, right: 0, top: 34 + 28 + LINE, height: LINE, background: "rgb(120 185 225 / .16)", borderLeft: "5px solid #ffb020" });
  const rows = CODE.map((parts, i) => {
    const row = el(editor, "", { left: 26, top: 34 + 28 + i * LINE, height: LINE, whiteSpace: "pre", display: "flex" });
    row.style.font = `600 ${SIZE}px/${LINE}px Menlo, "DejaVu Sans Mono", monospace`;
    return parts.map(([text, color]) => el(row, "", { position: "relative", color }, text));
  });
  const value = rows[1][3];
  const caret = el(editor, "", { top: 34 + 28 + LINE + 9, width: 4, height: 34, borderRadius: 2, background: "#fff" });

  const canvas = pane(stage, CANVAS);
  canvas.firstChild.style.background = "#dfe6ea";
  canvas.style.background = "radial-gradient(circle, #b9c8d2 1.6px, transparent 2px) 0 0 / 22px 22px, #eef2f4";
  // The three cells of the row; the host's is in the middle.
  [0, 2].forEach((i) => el(stage, "", { left: column(i), top: TILE.y, width: TILE.w, height: TILE.h, borderRadius: 14, border: "3px dashed #9db0bd" }));
  const tile = (image) => {
    const node = el(stage, "", { left: 0, top: TILE.y, width: TILE.w, height: TILE.h, borderRadius: 14, border: "4px solid #fff", background: `url(/wallpapers/${image}.svg) center / cover`, zIndex: 8 });
    const ring = el(node, "", { inset: -9, borderRadius: 19, border: "5px solid #ffb020", boxShadow: "0 0 22px rgb(255 176 32 / .6)" });
    return { node, ring };
  };
  const other = tile("office");
  const host = tile("studio");
  host.node.style.left = `${column(1)}px`;
  // The keyboard and mouse below the host's tile.
  const mark = el(stage, "", { left: column(1) - 4, top: TILE.y + TILE.h + 26, width: 134, height: 54, borderRadius: 14, background: "#17466b", boxShadow: "0 6px 14px rgb(3 14 24 / .3)" });
  svg(mark, 134, 54, `<path d="M57 -9 L67 -20 L77 -9Z" fill="#17466b"/><rect x="13" y="12" width="74" height="31" rx="5" fill="#fff"/><path d="M21 20h58M21 27.5h58" stroke="#17466b" stroke-width="4" stroke-dasharray="5 3.8"/><path d="M36 35.5h28" stroke="#17466b" stroke-width="4"/><rect x="97" y="10" width="24" height="35" rx="12" fill="#fff"/><path d="M109 16v8" stroke="#17466b" stroke-width="4" stroke-linecap="round"/>`).style.overflow = "visible";

  const keys = keyboard(stage, { x: 150, y: 412, w: 480, h: 118, letters: 13 });
  const drag = mouse(stage, { x: 656, y: 412, w: 154, h: 118, size: 82 });
  const edge = seam(stage, { x: column(1) - 3.5, y: TILE.y + 4, h: TILE.h - 8 });
  const arrow = pointer(stage, 50);
  const side = (t) => (t > 5.9 && move(t)[0] < column(1) - 3 ? 1 : 0);
  const cross = crossings(side, DURATION);
  const presses = [...[..."LEFT"].map((key, i) => [TYPE + i * PACE, key, 0.13]), [SAVE - 0.12, "cmd", 0.4], [SAVE, "S", 0.2]];

  return {
    duration: DURATION, poster: 5.6,
    render(t) {
      const at = move(t);
      const count = [..."left"].filter((_, i) => t >= TYPE + i * PACE + 0.03).length;
      const selected = t >= SELECT[1] && count === 0;
      value.textContent = count ? "left".slice(0, count) : "right";
      value.style.background = selected ? "#2f79ad" : "transparent";
      value.style.boxShadow = selected ? "0 0 0 3px #2f79ad" : "none";
      value.style.borderRadius = "3px";
      const focus = t >= SELECT[0];
      stripe.style.opacity = focus ? 1 : 0;
      caret.style.left = `${26 + CHAR * (12 + (count || 5)) + 1}px`;
      caret.style.opacity = focus && !selected && ((count && count < 4) || (t * 1.25) % 1 < 0.6) ? 1 : 0;
      unsaved.style.opacity = count ? 1 - ramp(t, SAVE, 0.15) : 0;

      // The tile rises, passes above the host and lands on the other side.
      const s = glide(ramp(t, ...SHIFT));
      const high = Math.sin(Math.PI * s);
      other.node.style.zIndex = 9;
      other.node.style.transform = `translate(${column(2) + (column(0) - column(2)) * s}px, ${-78 * high}px) scale(${1 + 0.05 * high})`;
      other.node.style.boxShadow = `0 ${5 + 16 * high}px ${12 + 20 * high}px rgb(3 14 24 / ${0.3 + 0.12 * high})`;
      host.node.style.boxShadow = "0 5px 12px rgb(3 14 24 / .3)";
      host.ring.style.opacity = cross.lit(t, 0);
      const landed = SHIFT[0] + SHIFT[1];
      other.ring.style.opacity = Math.max(cross.lit(t, 1), easeOut(ramp(t, SHIFT[0], 0.2)) * (1 - ramp(t, landed + 0.1, 0.4)));
      edge(t, cross.times);
      keys((name) => presses.some(([p, key, long]) => key === name && t >= p && t < p + long));
      drag([(at[0] - 480) / 460, (at[1] - 220) / 190], SELECT.some((c) => t >= c && t < c + 0.1));
      arrow.draw(t, at, { clicks: SELECT });
    },
  };
}
