// Building blocks shared by the scenes. Everything is a function of time;
// nothing here keeps state between frames.

export const clamp = (v, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
export const mix = (a, b, t) => a + (b - a) * t;
/** 0 before `start`, 1 after `start + length`. */
export const ramp = (t, start, length) => clamp((t - start) / length);
/** Minimum jerk: starts and ends at rest, like a hand. */
export const glide = (t) => t ** 3 * (10 - 15 * t + 6 * t * t);
export const easeOut = (t) => 1 - (1 - t) ** 3;
/** Rises for `fade`, stays, and is gone at `end`. */
export const pulse = (t, start, end, fade = 0.2) => Math.min(ramp(t, start, fade), 1 - ramp(t, end - fade, fade));

export function el(parent, className = "", style = {}, text) {
  const node = document.createElement("div");
  node.className = className;
  Object.assign(node.style, px(style));
  if (text !== undefined) node.textContent = text;
  parent?.append(node);
  return node;
}

function px(style) {
  const unitless = new Set(["opacity", "zIndex", "fontWeight", "lineHeight", "flex"]);
  return Object.fromEntries(Object.entries(style).map(([k, v]) =>
    [k, typeof v === "number" && !unitless.has(k) ? `${v}px` : v]));
}

export function svg(parent, width, height, content, viewBox = `0 0 ${width} ${height}`) {
  const holder = document.createElement("div");
  holder.innerHTML = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="${viewBox}">${content}</svg>`;
  const node = holder.firstChild;
  parent.append(node);
  return node;
}

/**
 * A path of the pointer: `stops` are `[time, x, y, bend]`; it rests at a
 * stop until the previous stop's time and travels in between. Two stops in
 * the same place are a rest.
 */
export function path(stops) {
  return (t) => {
    let i = stops.findIndex(([time]) => time > t);
    if (i === 0) return stops[0].slice(1, 3);
    if (i < 0) return stops.at(-1).slice(1, 3);
    const [t0, x0, y0] = stops[i - 1];
    const [t1, x1, y1, bend = 0] = stops[i];
    const s = glide((t - t0) / (t1 - t0));
    const [dx, dy] = [x1 - x0, y1 - y0];
    const length = Math.hypot(dx, dy) || 1;
    const side = bend * Math.sin(Math.PI * s);
    return [x0 + dx * s - (dy / length) * side, y0 + dy * s + (dx / length) * side];
  };
}

/** The pointer of the RoamKey logo; its tip is the hot spot. */
export function pointer(stage, height = 46) {
  // Tip of the shape in the logo, including the rounding of its outline.
  const [tx, ty] = [268, 196];
  const scale = height / 600;
  const node = svg(stage, 620 * scale, 660 * scale,
    `<path d="M284 214 L790 418 L570 526 L466 752 Z" fill="#fff" stroke="#0B2A43" stroke-width="100" stroke-linejoin="round" paint-order="stroke"/>
     <path d="M284 214 L790 418 L570 526 L466 752 Z" fill="#fff" stroke="#fff" stroke-width="30" stroke-linejoin="round"/>`,
    `${tx - 40} ${ty - 40} 620 660`);
  node.classList.add("pointer");
  node.style.position = "absolute";
  const ripple = el(stage, "ripple");
  return {
    /** `clicks`: the times at which it is pressed. */
    draw(t, [x, y], { clicks = [], pressed = false, opacity = 1 } = {}) {
      const last = clicks.filter((c) => c <= t).at(-1) ?? -9;
      const down = pressed ? 1 : 1 - ramp(t, last + 0.1, 0.12);
      const size = 1 - 0.14 * (t >= last ? down : 0);
      node.style.transform = `translate(${x - 40 * scale * size}px, ${y - 40 * scale * size}px) scale(${size})`;
      node.style.opacity = opacity;
      const wave = ramp(t, last, 0.5);
      const radius = mix(8, height * 0.95, easeOut(wave));
      Object.assign(ripple.style, {
        left: `${x - radius}px`, top: `${y - radius}px`, width: `${radius * 2}px`, height: `${radius * 2}px`,
        opacity: t >= last && wave < 1 ? 1 - wave : 0,
      });
    },
  };
}

/**
 * The line under the picture. Each step is `{ at, text, number, keys, press }`:
 * it replaces the previous one at `at`; `keys` are the keycaps shown next to
 * the text, which go down one after the other around `press`. `lead` is
 * called with the band's row to put something in front of the text.
 */
export function captions(stage, steps, lead) {
  const band = el(stage, "caption-band");
  const row = lead ? el(band, "caption") : null;
  const extra = lead?.(row);
  const lines = steps.map(({ text, number, keys }) => {
    const line = el(band, "caption");
    if (extra) line.style.paddingLeft = `${extra.width}px`;
    if (number) el(line, "step", {}, number);
    el(line, "", {}, text);
    const caps = keys && el(line, "keys");
    return { line, set: keys?.map((label) => key(caps, label)) ?? [] };
  });
  return {
    draw(t) {
      lines.forEach(({ line, set }, i) => {
        const { at, press } = steps[i];
        const until = steps[i + 1]?.at ?? Infinity;
        const first = i === 0;
        line.style.opacity = Math.min(first ? 1 : ramp(t, at, 0.2), 1 - ramp(t, until - 0.15, 0.15));
        line.style.transform = `translateY(${first ? 0 : (1 - easeOut(ramp(t, at, 0.3))) * 12}px)`;
        set.forEach((put, n) => put(pulse(t, press - 0.2 + n * 0.16, press + 0.4, 0.06)));
      });
    },
  };
}

function key(parent, label) {
  const node = el(parent, "key", {}, label);
  return (down) => {
    node.style.background = down > 0.5 ? "var(--amber)" : "#fff";
    node.style.boxShadow = `0 ${mix(6, 2, down)}px 0 ${down > 0.5 ? "var(--amber-deep)" : "#b9c4cc"}`;
    node.style.transform = `translateY(${mix(-3, 1, down)}px)`;
  };
}

/**
 * The frames recorded by the ui_tour example. `draw(t, camera)` shows the
 * window as it was at `t` and returns where the pointer is on the stage;
 * `camera` is `[x, y, zoom]`: the point of the window in the middle of the
 * view, and how large the window is shown.
 */
export async function recording(stage, name, lang, view = { width: 960, height: 512 }) {
  const base = `/work/${name}-${lang}`;
  const { frames, marks, fps, scale } = await (await fetch(`${base}/timeline.json`)).json();
  const area = el(stage, "view");
  const app = el(area, "app");
  const images = [0, 1].map(() => app.appendChild(new Image()));
  const at = (i) => frames[clamp(i, 0, frames.length - 1)];
  const cache = new Map();
  const show = async (image, frame, opacity) => {
    if (image.dataset.name !== frame.image) {
      image.dataset.name = frame.image;
      image.src = `${base}/${frame.image}`;
      await image.decode();
    }
    image.style.width = `${frame.size[0]}px`;
    image.style.opacity = opacity;
  };
  // Where the window changes its size.
  const resized = frames.findIndex((f, i) => i > 0 && f.size[0] !== frames[i - 1].size[0]);
  return {
    app, scale, frames,
    duration: frames.length / fps,
    time: (mark, nth = 0) => marks.filter((m) => m.name === mark)[nth].frame / fps,
    clicks: frames.flatMap((f, i) => (f.pressed && !frames[i - 1]?.pressed ? [i / fps] : [])),
    pressed: (t) => at(Math.floor(t * fps + 1e-6)).pressed,
    async draw(t, camera) {
      const index = Math.floor(t * fps + 1e-6);
      const frame = at(index);
      const grow = resized > 0 ? ramp(t, resized / fps, 0.45) : 1;
      const from = grow < 1 && index >= resized ? at(resized - 1) : frame;
      const s = easeOut(grow);
      const [w, h] = [0, 1].map((d) => mix(from.size[d], frame.size[d], from === frame ? 1 : s));
      await show(images[0], from, 1);
      await show(images[1], frame, from === frame ? 1 : ramp(grow, 0.15, 0.5));
      images[0].style.visibility = from === frame ? "hidden" : "visible";
      // Both pictures keep their size and stay centred while the frame grows.
      [from, frame].forEach((f, i) => {
        images[i].style.left = `${(w - f.size[0]) / 2}px`;
        images[i].style.top = `${(h - f.size[1]) / 2}px`;
      });
      const [cx, cy, zoom] = camera(t, s);
      const place = (f, [x, y]) => [
        view.width / 2 + (x - f.size[0] / 2 - cx) * zoom,
        view.height / 2 + (y - f.size[1] / 2 - cy) * zoom,
      ];
      Object.assign(app.style, {
        width: `${w}px`, height: `${h}px`, borderRadius: "12px",
        transform: `translate(${view.width / 2 - (w / 2 + cx) * zoom}px, ${view.height / 2 - (h / 2 + cy) * zoom}px) scale(${zoom})`,
      });
      const [x1, y1] = place(frame, frame.pointer);
      if (from === frame) return [x1, y1];
      const [x0, y0] = place(from, from.pointer);
      return [mix(x0, x1, glide(grow)), mix(y0, y1, glide(grow))];
    },
  };
}

/** Values over time: `keys` are `[time, ...values]`, eased in between. */
export function track(keys) {
  return (t) => {
    const i = keys.findIndex(([time]) => time > t);
    if (i === 0) return keys[0].slice(1);
    if (i < 0) return keys.at(-1).slice(1);
    const s = glide((t - keys[i - 1][0]) / (keys[i][0] - keys[i - 1][0]));
    return keys[i].slice(1).map((v, n) => mix(keys[i - 1][n + 1], v, s));
  };
}
