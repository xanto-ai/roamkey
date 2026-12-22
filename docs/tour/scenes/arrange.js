// Dragging tiles on the canvas. The window is a recording of the real one
// (scene `arrange` of the ui_tour example).
import { captions, pointer, recording } from "../lib.js";

const TEXT = {
  en: ["Drag each computer to where it sits", "Drop one on another to swap them"],
  zh: ["把电脑拖到它在桌上的位置", "放到另一台上，两台互换"],
};

export default async function ({ stage, lang }) {
  const app = await recording(stage, "arrange", lang);
  const swap = app.time("lift", 1) - 0.4;
  const caption = captions(stage, [{ at: 0, text: TEXT[lang][0] }, { at: swap, text: TEXT[lang][1] }]);
  const arrow = pointer(stage);
  return {
    duration: app.duration,
    poster: app.time("drop", 0) - 0.55,
    async render(t) {
      const at = await app.draw(t, () => [0, -30, 1.6]);
      arrow.draw(t, at, { clicks: app.clicks, pressed: app.pressed(t) });
      caption.draw(t);
    },
  };
}
