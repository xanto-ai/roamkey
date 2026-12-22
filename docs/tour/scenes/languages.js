// The host's window in one language after the other, then dark: pictures of
// the real window (scene `languages` of the ui_tour example).
import { el, ramp, svg } from "../lib.js";

const EACH = 1.1;
const FADE = 0.27;
const NAMES = { en: "English", "zh-Hans": "简体中文", ja: "日本語", de: "Deutsch", ko: "한국어", ar: "العربية", es: "Español", fr: "Français" };

export default async function ({ stage }) {
  const base = "/work/languages-all";
  const { frames, marks } = await (await fetch(`${base}/timeline.json`)).json();
  const area = el(stage, "view");
  const [zoom, focus] = [1.21, 306];
  const [width, height] = frames[0].size;
  const app = el(area, "app", { width, height, borderRadius: 12,
    transform: `translate(${480 - (width / 2) * zoom}px, ${256 - focus * zoom}px) scale(${zoom})` });
  const band = el(stage, "caption-band");
  const states = marks.map(({ name, frame }) => {
    const image = app.appendChild(new Image());
    image.src = `${base}/${frames[frame].image}`;
    image.style.width = `${width}px`;
    const line = el(band, "caption", { fontSize: 38 });
    if (name === "dark") {
      svg(line, 44, 44, `<path d="M30 6 A17 17 0 1 0 39 29 A14 14 0 0 1 30 6Z" fill="#FFB020"/>`);
    } else {
      el(line, "", {}, NAMES[name]);
    }
    return { image, line };
  });
  return {
    duration: states.length * EACH + 0.9,
    poster: marks.findIndex((m) => m.name === "ar") * EACH + 0.6,
    render(t) {
      states.forEach(({ image, line }, i) => {
        const shown = i === 0 ? 1 : ramp(t, i * EACH, FADE);
        const covered = i + 1 < states.length && t >= (i + 1) * EACH + FADE;
        image.style.opacity = shown;
        image.style.visibility = shown > 0 && !covered ? "visible" : "hidden";
        const gone = i + 1 < states.length ? ramp(t, (i + 1) * EACH, FADE / 2) : 0;
        line.style.opacity = Math.min(i === 0 ? 1 : ramp(t, i * EACH + FADE / 2, FADE / 2), 1 - gone);
      });
    },
  };
}
