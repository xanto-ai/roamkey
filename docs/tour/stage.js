// Loads the scene named in the address and offers `tour.render(seconds)`,
// which draws exactly the same picture every time it is called with the
// same value. Open stage.html?scene=hero&lang=en&play in a browser to watch.
const query = new URLSearchParams(location.search);
const lang = query.get("lang") ?? "en";
const stage = document.getElementById("stage");
document.documentElement.lang = lang === "zh" ? "zh-Hans" : "en";

/** Pictures used as backgrounds must be there before the first frame. */
async function preload(paths) {
  const images = paths.map((path) => Object.assign(new Image(), { src: path }));
  await Promise.all(images.map((image) => image.decode()));
  return images;
}

const frame = () => new Promise(requestAnimationFrame);

try {
  window.wallpapers = await preload(["studio", "office", "macbook"].map((name) => `/wallpapers/${name}.svg`));
  const { default: create } = await import(`./scenes/${query.get("scene")}.js`);
  const scene = await create({ stage, lang });
  await document.fonts.ready;
  await Promise.all([...document.images].filter((i) => i.src).map((i) => i.decode()));
  await scene.render(0);
  await document.fonts.ready;
  await frame();
  await frame();
  if (query.has("play")) {
    const start = performance.now();
    const tick = async () => {
      await scene.render(((performance.now() - start) / 1000) % scene.duration);
      requestAnimationFrame(tick);
    };
    tick();
  }
  window.tour = scene;
} catch (e) {
  window.tour = { error: String(e.stack ?? e) };
}
