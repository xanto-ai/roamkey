// A controlled computer becomes the host. The window is a recording of the
// real one (scene `handover` of the ui_tour example); the three small
// pictures under it stand for the desk.
import { captions, easeOut, el, mix, pointer, ramp, recording, track } from "../lib.js";

const TEXT = {
  en: ["Moved to the MacBook?", "Make it the host instead", "New host, same arrangement", "Host"],
  zh: ["改用 MacBook 了？", "让它来做主控端", "主控端换了，排列没变", "主控端"],
};

/** The desk: which computer is the host, and that nobody moves. */
function desk(row, host) {
  const [w, h, gap, left] = [78, 49, 10, 64];
  ["macbook", "studio", "office"].forEach((image, i) =>
    el(row, "", { position: "absolute", left: left + i * (w + gap), top: 21, width: w, height: h, borderRadius: 7,
      backgroundImage: `url(/wallpapers/${image}.svg)`, backgroundSize: "cover" }));
  const ring = el(row, "", { position: "absolute", top: 14, width: w + 14, height: h + 14, borderRadius: 13, border: "5px solid var(--amber)" });
  el(ring, "", { position: "absolute", left: 0, right: 0, bottom: -2, height: 23, borderRadius: "0 0 6px 6px", background: "var(--amber)",
    color: "var(--navy-deep)", fontSize: 16, lineHeight: "23px", fontWeight: 750, textAlign: "center" }, host);
  return { width: left + 3 * w + 2 * gap + 10, draw: (s) => (ring.style.left = `${left - 7 + mix(w + gap, 0, s)}px`) };
}

export default async function ({ stage, lang }) {
  const app = await recording(stage, "handover", lang);
  const [click, host] = [app.time("click"), app.time("host")];
  let order;
  const caption = captions(stage, [
    { at: 0, text: TEXT[lang][0] }, { at: click - 0.9, text: TEXT[lang][1] }, { at: host + 0.2, text: TEXT[lang][2] },
  ], (row) => (order = desk(row, TEXT[lang][3])));
  const arrow = pointer(stage);
  const camera = track([[0, 0, 26, 1.42], [host, 0, 26, 1.42], [host + 0.7, 0, -38, 1.56]]);
  return {
    duration: app.duration,
    poster: click - 0.1,
    async render(t) {
      const at = await app.draw(t, camera);
      arrow.draw(t, at, { clicks: app.clicks, pressed: app.pressed(t) });
      caption.draw(t);
      order.draw(easeOut(ramp(t, host, 0.6)));
    },
  };
}
