#!/usr/bin/env node
// Draws the sharing picture of every article in each of its languages:
// website/public/og/<section>/<address name>.<language>.png, 1200 × 630, the
// picture a page names as its og:image (content-contract.md, sections 5, 8
// and 11).
//
//   node website/scripts/og.mjs           draw what is new or has changed
//   node website/scripts/og.mjs --force   draw everything again
//
// scripts/sync-media.mjs runs it before every build. The pictures are not
// kept in git (public/og is ignored): they are made from the titles.
//
// How: a small page with the title in its own language and script is shown in
// a headless Chrome and photographed, then `magick` (ImageMagick) reduces the
// picture to 64 colours so that it stays below 60 kB. Chrome is asked for,
// rather than an SVG renderer, because it lays out all 18 languages, Arabic
// and Hindi included, with the fonts of the system.
//
// Only what changed is drawn: website/.cache/og-manifest.json keeps a
// checksum of what each picture was drawn from. That list is this machine's
// memory and nothing else: it is not in git and not in public/, so it is
// never published. When it is missing or unreadable, every picture is drawn
// again (about 0.1 seconds each): a picture whose origin is not on record is
// not trusted to be current. Pictures of articles that are gone are removed,
// and so is any other file in public/og, which holds PNG pictures only. With
// nothing to draw no browser is needed.
//
// Needs, when there is something to draw:
//   Google Chrome   at /Applications/Google Chrome.app/…, or the Chromium-based
//                   browser named by the environment variable ROAMKEY_CHROME
//   magick          ImageMagick, the tool docs/tour and sync-media.mjs use
//   fonts           for the scripts of the 18 languages (a Mac has them)
// Without the browser or `magick` the script says so and ends with status 1.
//
// ROAMKEY_CONTENT_DIR names another content directory than website/content.
// Nothing is sent anywhere; the browser opens no address.

import { execFile, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, rmdirSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { promisify } from 'node:util';
import { parse as parseYaml } from 'yaml';
import { LANGUAGE_CODES, SECTIONS, contentDir } from '../src/data/content-dir.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');
const repo = resolve(website, '..');
const run = promisify(execFile);

export const WIDTH = 1200;
export const HEIGHT = 630;
/** Largest file a sharing picture may be (contract, section 11). */
export const MAX_BYTES = 60 * 1024;
const DEFAULT_CHROME = '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
// Tried in this order until the file is small enough.
const COLOURS = [64, 32, 16];
/** How many pictures `magick` reduces at the same time. */
const WORKERS = 6;

const RTL = new Set(['ar']);
const HREFLANG = { 'zh-hans': 'zh-Hans', 'zh-hant': 'zh-Hant', 'pt-br': 'pt-BR' };

const escapeHtml = (text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// A character of a wide script (Chinese, Japanese, Korean) is as wide as two others.
const WIDE = /[ᄀ-ᅟ⺀-〾ぁ-㏿㐀-䶿一-鿿가-힣豈-﫿＀-｠]/u;
const columns = (text) => [...text].reduce((sum, char) => sum + (WIDE.test(char) ? 2 : 1), 0);

/** The largest of the title sizes at which a title fits into the space it has. */
function titleSize(title) {
  const width = WIDTH - 2 * 96;
  const room = 316; // px between the section name and the foot
  const wide = columns(title);
  for (const size of [84, 74, 64, 56, 48]) {
    const lines = Math.floor(room / (size * 1.18));
    // Half an em per column is the average; words break early, so keep a margin.
    if ((wide * size * 0.52) / width <= lines - 0.6) return { size, lines };
  }
  return { size: 42, lines: 6 };
}

let iconMarkup;
/** The icon's drawing without its XML header and outer <svg> element. */
function icon() {
  iconMarkup ??= readFileSync(join(repo, 'roamkey-gtk', 'resources', 'com.roamkey.RoamKey.svg'), 'utf8')
    .replace(/<\?xml[^>]*\?>/, '')
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<svg[^>]*>/, '')
    .replace(/<\/svg>\s*$/, '');
  return iconMarkup;
}

/** The page that is photographed. Everything is in it: no address is opened. */
export function cardHtml({ code, title, section, site }) {
  const { size, lines } = titleSize(title);
  return `<!doctype html>
<html lang="${HREFLANG[code] ?? code}" dir="${RTL.has(code) ? 'rtl' : 'ltr'}">
<meta charset="utf-8">
<style>
* { margin: 0; box-sizing: border-box; }
html, body { width: ${WIDTH}px; height: ${HEIGHT}px; overflow: hidden; }
body {
  display: flex; flex-direction: column; padding: 78px 96px 62px;
  background: #0b2a43; color: #fff;
  font-family: system-ui, -apple-system, "Helvetica Neue", "PingFang SC", "Hiragino Sans", "Apple SD Gothic Neo", "Noto Sans", Arial, sans-serif;
}
.bar { position: absolute; inset-block-start: 0; inset-inline: 0; block-size: 14px; background: #ffb020; }
.section { font-size: 34px; line-height: 1.2; font-weight: 600; color: #ffb020; }
h1 {
  margin-block-start: 26px; font-size: ${size}px; line-height: 1.18; font-weight: 700; text-wrap: balance;
  overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: ${lines};
}
.foot { margin-block-start: auto; display: flex; align-items: center; gap: 20px; font-size: 34px; font-weight: 700; }
.foot svg { inline-size: 68px; block-size: 68px; flex: none; }
.foot .address { margin-inline-start: auto; font-weight: 500; color: #d6e2ec; }
</style>
<div class="bar"></div>
<p class="section">${escapeHtml(section)}</p>
<h1>${escapeHtml(title)}</h1>
<div class="foot">
  <svg viewBox="0 0 1024 1024" aria-hidden="true">${icon()}</svg>
  <span>${escapeHtml(site)}</span>
  <span class="address" dir="ltr">roamkey.ai</span>
</div>
</html>
`;
}

// ---------------------------------------------------------------- what to draw

const texts = new Map();
/** A text of the interface in a language, or in English while the language has none. */
function wording(code, key) {
  const read = (lang) => {
    if (!texts.has(lang)) {
      let tree = {};
      try {
        tree = JSON.parse(readFileSync(join(website, 'src', 'i18n', 'strings', `${lang}.json`), 'utf8'));
      } catch {
        // scripts/check.mjs reports a missing or broken text file
      }
      texts.set(lang, tree);
    }
    return key.split('.').reduce((node, part) => node?.[part], texts.get(lang));
  };
  const value = read(code) ?? read('en');
  return typeof value === 'string' ? value.replace(/<[^>]+>/g, '') : key;
}

/** The front matter of an article file, or null when it has none that parses. */
function frontMatter(file) {
  const match = readFileSync(file, 'utf8').match(/^﻿?---\r?\n([\s\S]*?)\r?\n---[ \t]*(?:\r?\n|$)/);
  if (!match) return null;
  try {
    const data = parseYaml(match[1]);
    return data && typeof data === 'object' && !Array.isArray(data) ? data : null;
  } catch {
    return null;
  }
}

/**
 * Every picture the content directory needs: its path below public/og, the
 * page to photograph and the checksum of that page.
 */
export function wantedCovers(dir) {
  const out = [];
  const skipped = [];
  for (const section of SECTIONS) {
    const base = join(dir, section);
    if (!existsSync(base)) continue;
    for (const entry of readdirSync(base, { withFileTypes: true })) {
      if (!entry.isDirectory() || entry.name.startsWith('.')) continue;
      for (const code of LANGUAGE_CODES) {
        const file = join(base, entry.name, `${code}.md`);
        if (!existsSync(file)) continue;
        const data = frontMatter(file);
        // An article for a few languages has no page, and no picture, in the others.
        if (Array.isArray(data?.languages) && !data.languages.includes(code)) continue;
        if (typeof data?.title !== 'string' || !data.title.trim()) {
          skipped.push(file);
          continue;
        }
        const html = cardHtml({
          code,
          title: data.title.trim(),
          section: wording(code, `content.sections.${section}.name`),
          site: wording(code, 'meta.siteName'),
        });
        out.push({
          name: `${section}/${entry.name}.${code}.png`,
          html,
          hash: createHash('sha256').update(html).update(`\n${COLOURS.join(',')}`).digest('hex'),
        });
      }
    }
  }
  return { covers: out, skipped };
}

// ------------------------------------------------------------------ the browser

/**
 * Starts a headless Chrome and talks to it over a pipe (the DevTools
 * protocol; no port is opened and no package is needed).
 */
function startBrowser(chrome) {
  const profile = mkdtempSync(join(tmpdir(), 'roamkey-og-profile-'));
  const child = spawn(
    chrome,
    [
      '--headless=new',
      '--remote-debugging-pipe',
      `--user-data-dir=${profile}`,
      '--no-first-run',
      '--no-default-browser-check',
      '--disable-extensions',
      '--disable-background-networking',
      '--disable-sync',
      '--hide-scrollbars',
      '--force-color-profile=srgb',
      '--force-device-scale-factor=1',
      `--window-size=${WIDTH},${HEIGHT}`,
      'about:blank',
    ],
    { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] },
  );
  const waiting = new Map();
  let last = 0;
  let pending = Buffer.alloc(0);
  let gone = null;
  const stop = (reason) => {
    gone ??= reason;
    for (const { reject } of waiting.values()) reject(new Error(gone));
    waiting.clear();
  };
  child.on('error', (error) => stop(`the browser could not be started: ${error.message}`));
  child.on('exit', (code) => stop(`the browser ended early (status ${code})`));
  child.stdio[3].on('error', () => {});
  child.stdio[4].on('data', (chunk) => {
    pending = Buffer.concat([pending, chunk]);
    for (let end = pending.indexOf(0); end !== -1; end = pending.indexOf(0)) {
      const message = JSON.parse(pending.subarray(0, end).toString('utf8'));
      pending = pending.subarray(end + 1);
      const call = waiting.get(message.id);
      if (!call) continue; // an event; none is needed
      waiting.delete(message.id);
      if (message.error) call.reject(new Error(`${call.method}: ${message.error.message}`));
      else call.resolve(message.result);
    }
  });

  const send = (method, params = {}, sessionId) =>
    new Promise((resolve, reject) => {
      if (gone) return reject(new Error(gone));
      const id = (last += 1);
      const timer = setTimeout(() => {
        waiting.delete(id);
        reject(new Error(`${method}: the browser did not answer within 30 seconds`));
      }, 30_000);
      waiting.set(id, {
        method,
        resolve: (value) => (clearTimeout(timer), resolve(value)),
        reject: (error) => (clearTimeout(timer), reject(error)),
      });
      child.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
    });

  const close = async () => {
    if (!gone) {
      const ended = new Promise((resolve) => child.once('exit', resolve));
      send('Browser.close').catch(() => {});
      const timer = setTimeout(() => child.kill('SIGKILL'), 5000);
      await ended;
      clearTimeout(timer);
    }
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  };
  return { send, close };
}

/** Opens a page of the size of a picture and returns a function that photographs an HTML text. */
async function openCamera(browser) {
  const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
  const page = (method, params) => browser.send(method, params, sessionId);
  await page('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
  const { frameTree } = await page('Page.getFrameTree');
  return async (html) => {
    await page('Page.setDocumentContent', { frameId: frameTree.frame.id, html });
    await page('Runtime.evaluate', { expression: 'document.fonts.ready.then(() => true)', awaitPromise: true });
    const shot = await page('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: WIDTH, height: HEIGHT, scale: 1 } });
    return Buffer.from(shot.data, 'base64');
  };
}

function pngSize(file) {
  const head = readFileSync(file).subarray(0, 24);
  if (head.subarray(1, 4).toString('latin1') !== 'PNG') return { width: 0, height: 0 };
  return { width: head.readUInt32BE(16), height: head.readUInt32BE(20) };
}

/** Reduces a photographed picture to few colours and puts it in its place. */
async function reduce(raw, target) {
  // Written next to its place (a rename does not cross volumes), under a name
  // that is not a picture's until it is finished.
  const made = `${target}.part`;
  mkdirSync(dirname(target), { recursive: true });
  try {
    for (const colours of COLOURS) {
      await run('magick', [raw, '-strip', '+dither', '-colors', String(colours), '-define', 'png:compression-level=9', '-define', 'png:exclude-chunk=all', `PNG8:${made}`]);
      if (statSync(made).size <= MAX_BYTES) break;
    }
    const { width, height } = pngSize(made);
    if (width !== WIDTH || height !== HEIGHT) throw new Error(`${target} came out ${width} × ${height}, expected ${WIDTH} × ${HEIGHT}`);
    const bytes = statSync(made).size;
    if (bytes > MAX_BYTES) throw new Error(`${target} is ${bytes} bytes even with ${COLOURS.at(-1)} colours; the limit is ${MAX_BYTES}`);
    renameSync(made, target);
    return bytes;
  } finally {
    rmSync(made, { force: true });
  }
}

// ------------------------------------------------------------------------ run

/** Every file below a directory. */
function filesIn(dir) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? filesIn(join(dir, entry.name)) : [join(dir, entry.name)]));
}

const DEFAULT_OUT = join(website, 'public', 'og');
/** The checksums of the pictures in public/og. Outside public/, so that the build does not publish it. */
const DEFAULT_MANIFEST = join(website, '.cache', 'og-manifest.json');

/**
 * Brings the pictures in line with the content directory.
 *   out       where the pictures go; this script owns the directory
 *   manifest  the list of checksums that belongs to `out` (another `out`
 *             needs a list of its own)
 * Returns { total, drawn, unchanged, removed, largest, seconds }.
 */
export async function drawCovers({ dir = contentDir(website), out = DEFAULT_OUT, manifest: manifestFile = DEFAULT_MANIFEST, force = false, log = () => {} } = {}) {
  const started = Date.now();
  const { covers, skipped } = wantedCovers(dir);
  for (const file of skipped) log(`og: ${file} has no title in its front matter; no picture for it (node website/scripts/content-check.mjs says more)`);

  // Without the list nothing is known about the pictures that are there:
  // all of them are drawn again.
  let manifest = {};
  try {
    const read = JSON.parse(readFileSync(manifestFile, 'utf8'));
    if (read && typeof read === 'object' && !Array.isArray(read)) manifest = read;
  } catch {
    // none yet, or unreadable
  }
  const todo = covers.filter((cover) => force || manifest[cover.name] !== cover.hash || !existsSync(join(out, cover.name)));
  const writeManifest = (entries) => {
    mkdirSync(dirname(manifestFile), { recursive: true });
    writeFileSync(manifestFile, `${JSON.stringify(Object.fromEntries(Object.entries(entries).sort()), null, 2)}\n`);
  };

  // Pictures nobody needs any more, whatever else got into the directory (a
  // half-written picture of a run that was stopped, the list an older version
  // of this script kept here), and the directories they leave empty.
  const wanted = new Set(covers.map((cover) => join(out, cover.name)));
  let removed = 0;
  for (const file of filesIn(out)) {
    if (wanted.has(file)) continue;
    rmSync(file);
    if (file.endsWith('.png')) removed += 1;
    else log(`og: removed ${relative(repo, file)}, which is not a sharing picture`);
    try {
      rmdirSync(dirname(file));
    } catch {
      // not empty
    }
  }

  const done = Object.fromEntries(covers.filter((cover) => !todo.includes(cover)).map((cover) => [cover.name, cover.hash]));
  let largest = 0;
  if (todo.length) {
    const chrome = process.env.ROAMKEY_CHROME || DEFAULT_CHROME;
    if (!existsSync(chrome)) {
      throw new Error(`${todo.length} picture${todo.length === 1 ? '' : 's'} to draw, but there is no browser at "${chrome}". Install Google Chrome, or name a Chromium-based browser in ROAMKEY_CHROME`);
    }
    try {
      await run('magick', ['-version']);
    } catch {
      throw new Error(`${todo.length} picture${todo.length === 1 ? '' : 's'} to draw, but "magick" (ImageMagick) is not installed`);
    }

    const work = mkdtempSync(join(tmpdir(), 'roamkey-og-'));
    const browser = startBrowser(chrome);
    try {
      const photograph = await openCamera(browser);
      // The browser photographs one after the other; reducing the colours
      // takes longer and runs beside it, a few at a time.
      const running = new Set();
      let failed = null;
      for (const [index, cover] of todo.entries()) {
        if (failed) break;
        const raw = join(work, `${index}.png`);
        writeFileSync(raw, await photograph(cover.html));
        const job = reduce(raw, join(out, cover.name))
          .then((bytes) => {
            largest = Math.max(largest, bytes);
            done[cover.name] = cover.hash;
            rmSync(raw, { force: true });
          })
          .catch((error) => {
            failed ??= error;
          })
          .finally(() => running.delete(job));
        running.add(job);
        if (running.size >= WORKERS) await Promise.race(running);
      }
      await Promise.all(running);
      if (failed) throw failed;
    } finally {
      await browser.close();
      rmSync(work, { recursive: true, force: true });
      // What was finished stays finished, also when a later picture failed.
      writeManifest(done);
    }
  } else if (covers.length && Object.keys(manifest).sort().join('\n') !== Object.keys(done).sort().join('\n')) {
    writeManifest(done);
  }
  // With no article there is no picture, no list, and no directory in public/.
  if (covers.length === 0) {
    rmSync(manifestFile, { force: true });
    try {
      rmdirSync(out);
    } catch {
      // not there
    }
  }

  for (const cover of covers) {
    const file = join(out, cover.name);
    if (existsSync(file)) largest = Math.max(largest, statSync(file).size);
  }
  return { total: covers.length, drawn: todo.length, unchanged: covers.length - todo.length, removed, largest, seconds: (Date.now() - started) / 1000 };
}

async function main() {
  const out = DEFAULT_OUT;
  try {
    const result = await drawCovers({ out, force: process.argv.includes('--force'), log: (line) => console.log(line) });
    console.log(
      `og: ${result.total} sharing picture${result.total === 1 ? '' : 's'} in ${relative(repo, out)}; ` +
        `${result.drawn} drawn, ${result.unchanged} unchanged, ${result.removed} removed` +
        (result.total ? ` (largest ${(result.largest / 1024).toFixed(1)} kB, ${result.seconds.toFixed(1)} s)` : ''),
    );
  } catch (error) {
    console.error(`og: ${error.message}`);
    process.exit(1);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();
