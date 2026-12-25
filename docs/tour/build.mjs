#!/usr/bin/env node
// Regenerates the animations in docs/assets/tour. See README.md.
import { execFileSync, spawn } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { basename, dirname, extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { encode, parallel } from "./encode.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = join(HERE, "../..");
const TARGET = process.env.CARGO_TARGET_DIR ?? join(ROOT, "target");
const FPS = 15;
// Largest share of the evenly coloured areas that may look different from the
// original. Compression alone stays below 1%; img2webp's leftovers were 56%.
const GHOSTS = 0.012;
const FADE = 6; // frames that dissolve into the first one, unless the scene ends where it starts

// `ui`: the scene of the ui_tour example whose frames the animation shows.
const TOURS = {
  hero: { size: [1280, 720] },
  setup: { ui: "setup", quality: 72 },
  arrange: { ui: "arrange" },
  clipboard: {},
  files: {},
  handover: { ui: "handover" },
  languages: { ui: "languages", langs: ["all"], quality: 84 },
  // For the articles of the website: no words in the picture, so one file
  // serves every language.
  "grid-nine": { size: [960, 540], langs: ["all"] },
  "mac-windows": { size: [960, 540], langs: ["all"] },
  "three-systems": { size: [960, 540], langs: ["all"] },
  "switch-box": { size: [960, 540], langs: ["all"] },
  "any-mouse": { size: [960, 540], langs: ["all"] },
  "one-desk": { size: [960, 540], langs: ["all"] },
  "local-only": { size: [960, 540], langs: ["all"] },
  "clipboard-direction": { size: [960, 540], langs: ["all"] },
  "drag-file": { size: [960, 540], langs: ["all"] },
  "files-background": { size: [960, 540], langs: ["all"] },
  "check-connection": { size: [960, 540], langs: ["all"] },
  "terminal-commands": { size: [960, 540], langs: ["all"] },
  "config-file": { size: [960, 540], langs: ["all"] },
};
const UI_LANG = { en: "en", zh: "zh-Hans", all: "en" };

const { values: opt } = parseArgs({
  options: {
    only: { type: "string" }, // hero,setup
    lang: { type: "string" }, // en,zh
    preview: { type: "string" }, // directory: write 8 single frames, encode nothing
    at: { type: "string" }, // with --preview: seconds, separated by commas
    frames: { type: "string" }, // directory: keep the frames of each animation there
    out: { type: "string", default: join(HERE, "../assets/tour") },
  },
});

const run = (cmd, args, options = {}) =>
  execFileSync(cmd, args, { cwd: ROOT, stdio: ["ignore", "ignore", "inherit"], maxBuffer: 1 << 28, ...options });

function findChrome() {
  if (process.env.CHROME) return process.env.CHROME;
  const cache = join(homedir(), "Library/Caches/ms-playwright");
  const versions = existsSync(cache) ? readdirSync(cache).filter((d) => d.startsWith("chromium_headless_shell-")) : [];
  for (const version of versions.sort().reverse()) {
    for (const dir of readdirSync(join(cache, version))) {
      const path = join(cache, version, dir, "chrome-headless-shell");
      if (existsSync(path)) return path;
    }
  }
  const installed = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  if (existsSync(installed)) return installed;
  throw new Error("no Chrome found; set CHROME to its path");
}

/** Serves docs/tour, the interface font, and the working directory as /work. */
function serve(work) {
  const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml",
    ".png": "image/png", ".json": "application/json", ".ttf": "font/ttf" };
  const server = createServer((req, res) => {
    const path = normalize(decodeURIComponent(new URL(req.url, "http://x").pathname));
    const file = path.startsWith("/work/") ? join(work, path.slice(6))
      : path.startsWith("/frames/") ? join(opt.frames ?? work, path.slice(8))
      : path.startsWith("/out/") ? join(opt.out, path.slice(5))
      : path === "/font.ttf" ? join(ROOT, "roamkey-gtk/assets/AdwaitaSans-Regular.ttf")
      : path === "/logo.svg" ? join(ROOT, "roamkey-gtk/resources/com.roamkey.RoamKey.svg")
      : join(HERE, path);
    try {
      res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" }).end(readFileSync(file));
    } catch {
      res.writeHead(404).end();
    }
  });
  return new Promise((done) => server.listen(0, "127.0.0.1", () => done(server)));
}

/** One page of a headless Chrome, driven over the DevTools protocol. */
async function openPage(work) {
  const profile = join(work, "chrome");
  const chrome = spawn(findChrome(), ["--headless", "--remote-debugging-port=0", `--user-data-dir=${profile}`,
    "--hide-scrollbars", "--force-color-profile=srgb", "--font-render-hinting=none", "about:blank"], { stdio: "ignore" });
  const portFile = join(profile, "DevToolsActivePort");
  for (let i = 0; !existsSync(portFile) || !readFileSync(portFile, "utf8").includes("\n"); i++) {
    if (i > 200) throw new Error("Chrome did not start");
    await new Promise((r) => setTimeout(r, 50));
  }
  const port = readFileSync(portFile, "utf8").split("\n")[0];
  const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const socket = new WebSocket(pages.find((p) => p.type === "page").webSocketDebuggerUrl);
  await new Promise((done) => (socket.onopen = done));
  const waiting = new Map();
  let id = 0;
  socket.onmessage = ({ data }) => {
    const { id: answered, result, error } = JSON.parse(data);
    if (!waiting.has(answered)) return;
    const { resolve, reject } = waiting.get(answered);
    waiting.delete(answered);
    error ? reject(new Error(error.message)) : resolve(result);
  };
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      waiting.set(++id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  return { send, evaluate, close: () => new Promise((done) => (chrome.on("exit", done), socket.close(), chrome.kill())) };
}

async function load(page, url, [width, height]) {
  await page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  await page.send("Page.navigate", { url });
  for (let i = 0; ; i++) {
    const state = await page.evaluate("window.tour ? (window.tour.error ?? 'ready') : ''").catch(() => "");
    if (state === "ready") return page.evaluate("({ duration: tour.duration, poster: tour.poster, seamless: !!tour.seamless })");
    if (state || i > 400) throw new Error(state || `${url} did not load`);
    await new Promise((r) => setTimeout(r, 50));
  }
}

async function shoot(page, t, file) {
  await page.evaluate(`tour.render(${t})`);
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  writeFileSync(file, Buffer.from(data, "base64"));
}

async function make(page, base, work, name, lang) {
  const tour = TOURS[name];
  if (tour.ui) {
    const dir = join(work, `${name}-${lang}`);
    mkdirSync(dir);
    run(join(TARGET, "debug/examples/ui_tour"),
      [tour.ui, dir, "--wallpapers", join(work, "wallpapers"), "--lang", UI_LANG[lang]], { stdio: ["ignore", "ignore", "pipe"] });
  }
  const size = tour.size ?? [960, 600];
  const { duration, poster, seamless } = await load(page, `${base}/stage.html?scene=${name}&lang=${lang}`, size);
  const suffix = lang === "all" ? "" : `.${lang}`;
  if (opt.preview) {
    const times = opt.at ? opt.at.split(",").map(Number) : [...Array(8).keys()].map((i) => (i / 8) * duration);
    for (const t of times) await shoot(page, t, join(opt.preview, `${name}${suffix}-${t.toFixed(2).padStart(5, "0")}.png`));
    return console.log(`${name}${suffix}: ${duration.toFixed(2)} s, ${times.length} frames for preview`);
  }
  const frames = join(opt.frames ?? work, `frames-${name}-${lang}`);
  mkdirSync(frames);
  const count = Math.round(duration * FPS);
  const files = [...Array(count).keys()].map((i) => join(frames, `${String(i).padStart(4, "0")}.png`));
  for (const [i, file] of files.entries()) await shoot(page, i / FPS, file);
  if (!seamless) {
    await parallel(files.slice(-FADE), async (file, i) => run("magick", [file, files[0], "-define",
      `compose:args=${Math.round((100 * (i + 1)) / (FADE + 1))}`, "-compose", "blend", "-composite", `PNG24:${file}`]));
  }
  const steps = []; // [file, milliseconds]; equal neighbours become one longer frame
  let last;
  for (const [i, file] of files.entries()) {
    const bytes = readFileSync(file);
    const ms = Math.round(((i + 1) * 1000) / FPS) - Math.round((i * 1000) / FPS);
    if (last?.equals(bytes)) steps.at(-1)[1] += ms;
    else steps.push([file, ms]);
    last = bytes;
  }
  mkdirSync(opt.out, { recursive: true });
  const target = join(opt.out, `${name}${suffix}`);
  await encode(steps, size, `${target}.webp`, tour.quality ?? 90);
  const still = join(frames, "poster.png");
  await shoot(page, poster, still);
  run("magick", [still, "-quality", "88", "-strip", `${target}.jpg`]);
  const urls = steps.map(([file]) => `/frames/frames-${name}-${lang}/${basename(file)}`);
  const worst = await page.evaluate(
    `import("/compare.js").then((m) => m.compare("/out/${name}${suffix}.webp", ${JSON.stringify(urls)}))`);
  if (!opt.frames) rmSync(frames, { recursive: true });
  const kb = (file) => `${Math.round(statSync(file).size / 1024)} KB`;
  console.log(`${name}${suffix}: ${size.join("×")}, ${duration.toFixed(1)} s, ${FPS} fps, webp ${kb(`${target}.webp`)}, jpg ${kb(`${target}.jpg`)}`);
  console.log(`  ${worst.count} pictures; flat areas: ${(worst.flatShare * 100).toFixed(4)}% off in the worst one, by ${worst.flatMost} of 255 at most; average difference ${worst.average.toFixed(2)}`);
  if (worst.flatShare > GHOSTS) throw new Error(`${name}${suffix}: leftovers in picture ${worst.frame}`);
}

const work = mkdtempSync(join(tmpdir(), "roamkey-tour-"));
let page, server;
for (const signal of ["SIGINT", "SIGTERM"]) {
  process.once(signal, async () => {
    await page?.close();
    rmSync(work, { recursive: true, force: true });
    process.exit(1);
  });
}
try {
  const names = opt.only?.split(",") ?? Object.keys(TOURS);
  const unknown = names.filter((n) => !TOURS[n]);
  if (unknown.length) throw new Error(`unknown: ${unknown}; there are ${Object.keys(TOURS)}`);
  if (names.some((n) => TOURS[n].ui)) {
    run("cargo", ["build", "-q", "-p", "roamkey-gtk", "--example", "ui_tour"]);
    mkdirSync(join(work, "wallpapers"));
    for (const name of ["studio", "office", "macbook"]) {
      const png = join(work, "wallpapers", `${name}.png`);
      run("rsvg-convert", ["-w", "640", "-h", "400", join(HERE, "wallpapers", `${name}.svg`), "-o", png]);
      run("magick", [png, "-quality", "92", png.replace(".png", ".jpg")]);
    }
  }
  server = await serve(work);
  page = await openPage(work);
  await page.send("Page.enable");
  const base = `http://127.0.0.1:${server.address().port}`;
  for (const name of names) {
    const langs = TOURS[name].langs ?? opt.lang?.split(",") ?? ["en", "zh"];
    for (const lang of langs) await make(page, base, work, name, lang);
  }
} finally {
  await page?.close();
  server?.close();
  rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}
