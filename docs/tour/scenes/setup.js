// Make This the Host, then two computers are dragged in: their cards go from
// under the arrangement to a free place beside the host. The window is a
// recording of the real one (scene `setup` of the ui_tour example).
import { captions, pointer, recording, track } from "../lib.js";

const TEXT = {
  en: ["Make this computer the host", "Drag each new computer into the arrangement", "Connected. Now move across."],
  zh: ["把这台电脑设为主控端", "把新电脑的卡片拖进排列", "已连接，鼠标移过去就能用"],
};

export default async function ({ stage, lang }) {
  const app = await recording(stage, "setup", lang);
  const [found, done] = [app.time("found"), app.time("done")];
  const host = app.time("host");
  const text = TEXT[lang];
  const caption = captions(stage, [
    { at: 0, text: text[0], number: "1" }, { at: found - 0.1, text: text[1], number: "2" }, { at: done, text: text[2], number: "3" },
  ]);
  const arrow = pointer(stage);
  const last = app.time("connected", 1);
  const camera = track([
    [0, 0, 14, 1.42], [host, 0, 14, 1.42], [host + 0.5, 0, 20, 1.3], [last, 0, 20, 1.3], [last + 0.9, 0, -48, 1.56],
  ]);
  return {
    duration: app.duration,
    poster: app.time("drop") - 0.75,
    async render(t) {
      const at = await app.draw(t, camera);
      arrow.draw(t, at, { clicks: app.clicks, pressed: app.pressed(t) });
      caption.draw(t);
    },
  };
}
