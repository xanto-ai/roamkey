// Text copied on the Mac is pasted on the PC. An illustration.
//
// The keys are those of the host's keyboard, a Mac one: Command C on the
// Mac itself, and Control V on the PC, where Control arrives as Ctrl.
import { captions, easeOut, el, mix, path, pointer, ramp } from "../lib.js";
import { GLASS, pair, windowOn } from "../pair.js";

const TEXT = {
  en: { steps: ["Copy on the Mac", "Move across", "Paste on the PC"], notes: "Notes", heading: "Friday trip", before: "Hotel is booked",
    copy: "Gate B12 at 14:20", after: "Bring an umbrella", mail: "Message", to: "To: Alex", hint: "Write a message" },
  zh: { steps: ["在 Mac 上复制", "鼠标移过去", "在 PC 上粘贴"], notes: "备忘", heading: "周五出差", before: "酒店已经订好",
    copy: "B12 登机口，14:20", after: "记得带雨伞", mail: "消息", to: "发给：小林", hint: "写点什么" },
};

const DURATION = 9.6;
const SELECT = [1.2, 2.1];
const COPY = 2.95;
const CLICK = 5.35;
const PASTE = 6.4;

export default async function ({ stage, lang }) {
  const text = TEXT[lang];
  const [mac, pc] = GLASS;
  // The line to copy, and the field to paste into, in stage pixels.
  const line = { x: mac.x + 52, y: mac.y + 194 };
  const field = { x: pc.x + 48, y: pc.y + 164 };

  const probe = el(stage, "", { fontSize: 27, fontWeight: 600, whiteSpace: "nowrap", visibility: "hidden" }, text.copy);
  await document.fonts.ready;
  const width = probe.offsetWidth;
  probe.remove();

  const from = [line.x - 1, line.y + 21];
  const to = [line.x + width + 3, line.y + 23];
  const move = path([
    [0, line.x + 200, line.y + 128], [0.45, line.x + 200, line.y + 128], [SELECT[0] - 0.1, ...from, 16], [SELECT[0], ...from],
    [SELECT[1], ...to], [3.6, ...to], [5.1, field.x + 118, field.y + 34, -36], [5.7, field.x + 118, field.y + 34],
    [6.2, field.x + 280, field.y + 128, 10],
  ]);
  const two = pair(stage, [{ name: "Studio Mac", image: "studio" }, { name: "Office PC", image: "office", pc: true }], move, DURATION);

  const notes = windowOn(two.glass[0], { x: 28, y: 50, w: 380, h: 296, title: text.notes });
  el(notes, "", { left: 24, top: 52, fontSize: 30, fontWeight: 750 }, text.heading);
  el(notes, "", { left: 24, top: 102, fontSize: 24, opacity: 0.62 }, text.before);
  const mark = el(notes, "", { left: 22, top: 145, height: 40, borderRadius: 4, background: "#ffd483" });
  el(notes, "", { left: 24, top: 148, fontSize: 27, lineHeight: "34px", fontWeight: 600, whiteSpace: "nowrap" }, text.copy);
  el(notes, "", { left: 24, top: 200, fontSize: 24, opacity: 0.62 }, text.after);

  const mail = windowOn(two.glass[1], { x: 28, y: 40, w: 380, h: 286, title: text.mail, pc: true });
  el(mail, "", { left: 20, top: 54, fontSize: 24, fontWeight: 600 }, text.to);
  const box = el(mail, "", { left: 20, right: 20, top: 104, height: 104, borderRadius: 8 });
  const hint = el(box, "", { left: 14, top: 12, fontSize: 25, color: "#8b9aa5" }, text.hint);
  const pasted = el(box, "", { left: 10, top: 9, padding: "3px 5px", borderRadius: 4, fontSize: 27, lineHeight: "34px", fontWeight: 600, whiteSpace: "nowrap" }, text.copy);
  const caret = el(box, "", { top: 13, width: 3, height: 30, background: "#17466b" });
  const send = el(mail, "", { right: 20, bottom: 18, width: 76, height: 42, borderRadius: 8, background: "#17466b" });
  el(send, "", { left: 26, top: 11, width: 0, height: 0, border: "10px solid transparent", borderLeft: "20px solid #fff", borderRight: "none" });

  const caption = captions(stage, [
    { at: 0, text: text.steps[0], keys: ["⌘", "C"], press: COPY },
    { at: 3.65, text: text.steps[1] },
    { at: 5.3, text: text.steps[2], keys: ["Ctrl", "V"], press: PASTE },
  ]);
  const arrow = pointer(stage);
  return {
    duration: DURATION, poster: PASTE + 0.35,
    render(t) {
      const at = move(t);
      two.draw(t);
      const right = t < SELECT[0] ? 0 : t > SELECT[1] ? width + 4 : Math.max(0, at[0] - line.x + 2);
      mark.style.width = `${right}px`;
      mark.style.background = t >= COPY && t < COPY + 0.3 ? "#ffb020" : "#ffd483";
      const focus = t >= CLICK;
      box.style.boxShadow = focus ? "inset 0 0 0 3px #ffb020" : "inset 0 0 0 2px #c3ccd0";
      const done = t >= PASTE;
      hint.style.opacity = done ? 0 : 1;
      pasted.style.opacity = done ? 1 : 0;
      pasted.style.background = `rgb(255 212 131 / ${done ? 1 - ramp(t, PASTE + 0.5, 0.8) : 0})`;
      pasted.style.transform = `scale(${mix(0.97, 1, easeOut(ramp(t, PASTE, 0.2)))})`;
      pasted.style.transformOrigin = "0 50%";
      caret.style.left = `${done ? 15 + width + 5 : 13}px`;
      caret.style.opacity = focus && ((t - CLICK) % 1 < 0.55 || (t >= PASTE && t < PASTE + 0.5)) ? 1 : 0;
      arrow.draw(t, at, { clicks: [SELECT[0], CLICK], pressed: t >= SELECT[0] && t < SELECT[1] });
      caption.draw(t);
    },
  };
}
