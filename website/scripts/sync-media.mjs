#!/usr/bin/env node
// Copies the demo pictures, the pictures of the window in the articles, the
// icon and the wallpapers of the demo wall into website/public/media, and has the sharing pictures of the articles drawn
// into website/public/og (scripts/og.mjs; only what changed is drawn, and
// with no article there is nothing to draw).
//
// The demo pictures live in docs/assets/tour (made by docs/tour/build.mjs), the
// pictures of the window, one per language, in website/media/windows (made by
// docs/tour/shots.mjs; while there are none, they are skipped), the icon in
// assets/icons/png and the wallpapers in docs/tour/wallpapers (they go to
// public/media/wallpapers). The website does not keep a second copy in git:
// public/media is ignored and filled by this script before every build.
//
//   node website/scripts/sync-media.mjs          copy the pictures, the icon and the wallpapers;
//                                                 draw the sharing pictures of new or changed articles
//   node website/scripts/sync-media.mjs --og     also draw public/og.png again
//   node website/scripts/sync-media.mjs --first  also make public/first/hero.*.webp again
//
// public/og.png (the 1200 × 630 picture shown when a page is shared) is kept
// in git, so a build does not need the tools that draw it. Run with --og after
// the icon or the wording changes; it needs `rsvg-convert` (librsvg) and
// `magick` (ImageMagick), the same tools docs/tour uses.
//
// public/first holds the smaller still pictures of the first screen (the hero,
// 1280 × 720, WebP). They are kept in git for the same reason. Run with --first
// after the hero pictures in docs/assets/tour change; it needs `cwebp` (libwebp).

import { execFileSync } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');
const repo = resolve(website, '..');

const tour = join(repo, 'docs', 'assets', 'tour');
const windows = join(website, 'media', 'windows');
const icon = join(repo, 'assets', 'icons', 'png', 'roamkey-512.png');
const iconSvg = join(repo, 'roamkey-gtk', 'resources', 'com.roamkey.RoamKey.svg');
const media = join(website, 'public', 'media');
const wallpapers = join(repo, 'docs', 'tour', 'wallpapers');
const WALLPAPER_DIR = 'wallpapers';

function fail(message) {
  console.error(`sync-media: ${message}`);
  process.exit(1);
}

/** Copies a file unless the copy is already there and unchanged. */
function copyIfChanged(from, to) {
  if (existsSync(to)) {
    const old = statSync(to);
    const now = statSync(from);
    if (old.size === now.size && old.mtimeMs >= now.mtimeMs) return false;
  }
  copyFileSync(from, to);
  return true;
}

function copyMedia() {
  if (!existsSync(tour)) fail(`${tour} does not exist`);
  if (!existsSync(icon)) fail(`${icon} does not exist`);
  mkdirSync(media, { recursive: true });

  const wanted = readdirSync(tour).filter((name) => /\.(webp|jpg)$/.test(name));
  if (wanted.length === 0) fail(`no pictures found in ${tour}`);

  const shots = existsSync(windows) ? readdirSync(windows).filter((name) => name.endsWith('.webp')) : [];
  if (shots.length === 0) console.log(`sync-media: no pictures of the window in ${windows} yet; skipped`);
  const twice = shots.filter((name) => wanted.includes(name));
  if (twice.length) fail(`${twice.join(', ')} is both in ${tour} and in ${windows}`);

  let copied = 0;
  let bytes = 0;
  for (const from of [...wanted.map((name) => join(tour, name)), ...shots.map((name) => join(windows, name))]) {
    bytes += statSync(from).size;
    if (copyIfChanged(from, join(media, basename(from)))) copied += 1;
  }
  copyFileSync(icon, join(media, 'roamkey-512.png'));

  // Remove pictures that no longer exist in either directory. The wallpapers
  // have their own directory, looked after by copyWallpapers().
  const keep = new Set([...wanted, ...shots, 'roamkey-512.png', WALLPAPER_DIR]);
  let removed = 0;
  for (const name of readdirSync(media)) {
    if (keep.has(name)) continue;
    rmSync(join(media, name));
    removed += 1;
  }

  console.log(
    `sync-media: ${wanted.length + shots.length} pictures (${(bytes / 1e6).toFixed(1)} MB) and the icon in public/media; ` +
      `${copied} copied, ${removed} removed`,
  );
}

function copyWallpapers() {
  if (!existsSync(wallpapers)) fail(`${wallpapers} does not exist`);
  const target = join(media, WALLPAPER_DIR);
  mkdirSync(target, { recursive: true });

  const wanted = readdirSync(wallpapers).filter((name) => name.endsWith('.svg'));
  if (wanted.length === 0) fail(`no wallpapers found in ${wallpapers}`);

  let copied = 0;
  let bytes = 0;
  for (const name of wanted) {
    const from = join(wallpapers, name);
    bytes += statSync(from).size;
    if (copyIfChanged(from, join(target, name))) copied += 1;
  }

  // Remove wallpapers that no longer exist in docs/tour/wallpapers.
  let removed = 0;
  for (const name of readdirSync(target)) {
    if (wanted.includes(name)) continue;
    rmSync(join(target, name));
    removed += 1;
  }

  console.log(
    `sync-media: ${wanted.length} wallpapers (${(bytes / 1e3).toFixed(1)} kB) in public/media/${WALLPAPER_DIR}; ` +
      `${copied} copied, ${removed} removed`,
  );
}

function drawOg() {
  if (!existsSync(iconSvg)) fail(`${iconSvg} does not exist`);
  // The icon's drawing without its XML header and outer <svg> element.
  const inner = readFileSync(iconSvg, 'utf8')
    .replace(/<\?xml[^>]*\?>/, '')
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/<svg[^>]*>/, '')
    .replace(/<\/svg>\s*$/, '');

  const font = "'Helvetica Neue', Helvetica, Arial, 'Liberation Sans', sans-serif";
  const svg = `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#0B2A43"/>
      <stop offset="1" stop-color="#071C2E"/>
    </linearGradient>
    <radialGradient id="glow" cx="0.86" cy="0" r="0.75">
      <stop offset="0" stop-color="#FFB020" stop-opacity="0.26"/>
      <stop offset="1" stop-color="#FFB020" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="blue" cx="0" cy="1" r="0.8">
      <stop offset="0" stop-color="#17466B" stop-opacity="0.95"/>
      <stop offset="1" stop-color="#17466B" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="1200" height="630" fill="url(#bg)"/>
  <rect width="1200" height="630" fill="url(#blue)"/>
  <rect width="1200" height="630" fill="url(#glow)"/>
  <svg x="96" y="167" width="296" height="296" viewBox="0 0 1024 1024">${inner}</svg>
  <text x="456" y="292" font-family="${font}" font-size="112" font-weight="700" fill="#FFFFFF" letter-spacing="-2">RoamKey</text>
  <text x="460" y="360" font-family="${font}" font-size="35" fill="#D6E2EC">One keyboard and mouse.</text>
  <text x="460" y="408" font-family="${font}" font-size="35" fill="#D6E2EC">Every computer on your desk.</text>
  <text x="460" y="480" font-family="${font}" font-size="35" font-weight="700" fill="#FFB020">roamkey.ai</text>
</svg>
`;

  const work = mkdtempSync(join(tmpdir(), 'roamkey-og-'));
  try {
    const source = join(work, 'og.svg');
    const drawn = join(work, 'og.png');
    writeFileSync(source, svg);
    execFileSync('rsvg-convert', ['-w', '1200', '-h', '630', source, '-o', drawn]);
    const target = join(website, 'public', 'og.png');
    execFileSync('magick', [drawn, '-strip', '-define', 'png:compression-level=9', target]);
    console.log(`sync-media: drew public/og.png (${(statSync(target).size / 1000).toFixed(0)} kB)`);
  } catch (error) {
    fail(`could not draw og.png; are rsvg-convert and magick installed? ${error.message}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

function makeFirst() {
  const out = join(website, 'public', 'first');
  mkdirSync(out, { recursive: true });
  for (const lang of ['en', 'zh']) {
    const source = join(tour, `hero.${lang}.jpg`);
    if (!existsSync(source)) fail(`${source} does not exist`);
    const target = join(out, `hero.${lang}.webp`);
    try {
      execFileSync('cwebp', ['-quiet', '-q', '80', source, '-o', target]);
    } catch (error) {
      fail(`could not make ${target}; is cwebp (libwebp) installed? ${error.message}`);
    }
    console.log(`sync-media: made public/first/hero.${lang}.webp (${(statSync(target).size / 1000).toFixed(1)} kB)`);
  }
}

/** The sharing picture of every article: public/og/<section>/<name>.<language>.png. */
function drawCovers() {
  try {
    execFileSync(process.execPath, [join(here, 'og.mjs')], { stdio: 'inherit' });
  } catch {
    // og.mjs has said what is wrong (no browser, no ImageMagick, a picture too large).
    fail('the sharing pictures of the articles could not be drawn (see the line above)');
  }
}

copyMedia();
copyWallpapers();
drawCovers();
if (process.argv.includes('--og')) drawOg();
if (process.argv.includes('--first')) makeFirst();
