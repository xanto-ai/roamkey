#!/usr/bin/env node
// Checks the text files and the built site against the rules the site is
// built to (see website/README.md). Run it after a build:
//
//   node website/scripts/check.mjs                      all 18 languages
//   node website/scripts/check.mjs --locales en,zh-hans only these languages
//   node website/scripts/check.mjs --dist <directory>   another build output
//
// It prints every problem with the place it was found and exits with status 1
// when there is at least one. Nothing is changed. No npm packages are used.
//
// What it looks at:
//   text files   every language has its file, the same keys as en.json, no
//                value left in English (unless listed in _keep), the same
//                placeholders and HTML tags as the English value
//   pages        all 6 pages of every language exist; language and direction;
//                title and description present and not repeated; canonical
//                address; 18 + 1 language versions; sharing tags; structured
//                data that parses, has what the page needs and no ratings
//   links        every address inside the site leads to a file (and to an
//                existing id when it has a #fragment); pictures have sizes;
//                download links are the ones in data/release.json
//   site files   sitemap.xml, robots.txt, llms.txt, favicon.svg, og.png
//   styles       no physical left/right properties (Arabic is right-to-left)

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');
const repo = resolve(website, '..');

// ------------------------------------------------------------- the contract

const SITE = 'https://roamkey.ai';

// code, hreflang, direction (site-contract.md, section 1). Kept here on
// purpose: the check compares the build with the contract, not with itself.
const LOCALES = [
  ['en', 'en', 'ltr'],
  ['zh-hans', 'zh-Hans', 'ltr'],
  ['zh-hant', 'zh-Hant', 'ltr'],
  ['ja', 'ja', 'ltr'],
  ['ko', 'ko', 'ltr'],
  ['de', 'de', 'ltr'],
  ['fr', 'fr', 'ltr'],
  ['es', 'es', 'ltr'],
  ['pt-br', 'pt-BR', 'ltr'],
  ['it', 'it', 'ltr'],
  ['nl', 'nl', 'ltr'],
  ['pl', 'pl', 'ltr'],
  ['ru', 'ru', 'ltr'],
  ['tr', 'tr', 'ltr'],
  ['ar', 'ar', 'rtl'],
  ['hi', 'hi', 'ltr'],
  ['id', 'id', 'ltr'],
  ['vi', 'vi', 'ltr'],
].map(([code, hreflang, dir]) => ({ code, hreflang, dir, prefix: code === 'en' ? '' : code }));

const PAGES = [
  { id: 'home', slug: '', indexable: true },
  { id: 'download', slug: 'download', indexable: true },
  { id: 'facts', slug: 'facts', indexable: true },
  { id: 'faq', slug: 'faq', indexable: true },
  { id: 'privacy', slug: 'privacy', indexable: true },
  { id: 'notfound', slug: '404', indexable: false },
];

const GROUPS = [
  'meta',
  'nav',
  'footer',
  'hint',
  'home',
  'download',
  'facts',
  'faq',
  'privacy',
  'notfound',
  'a11y',
];

const ALLOWED_TAGS = ['a', 'strong', 'code', 'kbd'];

const CRAWLERS = [
  'Googlebot',
  'Bingbot',
  'GPTBot',
  'OAI-SearchBot',
  'ChatGPT-User',
  'ClaudeBot',
  'Claude-SearchBot',
  'Claude-User',
  'PerplexityBot',
  'Perplexity-User',
  'Google-Extended',
  'Applebot',
  'Applebot-Extended',
];

// Texts that go into attributes, titles or plain labels: no HTML in them.
const PLAIN_ONLY = [
  /^meta\./,
  /^nav\./,
  /^hint\./,
  /^a11y\./,
  /^notfound\./,
  /\.imageAlt$/,
  /\.title$/,
  /\.label$/,
  /\.q$/,
  /^download\.button\./,
  /^download\.table\./,
  /^home\.support\.(row|cell)\./,
];

// ------------------------------------------------------------------ helpers

const problems = [];
const fail = (where, message) => problems.push({ where, message });

const args = process.argv.slice(2);
function option(name) {
  const index = args.indexOf(name);
  if (index === -1) return null;
  const value = args[index + 1];
  if (!value || value.startsWith('--')) {
    console.error(`check: ${name} needs a value`);
    process.exit(2);
  }
  return value;
}

const dist = resolve(option('--dist') ?? join(website, 'dist'));
const wanted = option('--locales');
let selected = LOCALES;
if (wanted) {
  const codes = wanted
    .split(',')
    .map((code) => code.trim().toLowerCase())
    .filter(Boolean);
  const unknown = codes.filter((code) => !LOCALES.some((l) => l.code === code));
  if (unknown.length || codes.length === 0) {
    console.error(
      `check: unknown language "${unknown.join(', ')}". Known: ${LOCALES.map((l) => l.code).join(', ')}`,
    );
    process.exit(2);
  }
  selected = LOCALES.filter((l) => codes.includes(l.code));
}
const everything = selected.length === LOCALES.length;

const rel = (path) => relative(repo, path) || '.';

function pagePath(locale, page) {
  if (page.id === 'notfound' && !locale.prefix) return '/404.html';
  const parts = [locale.prefix, page.slug].filter(Boolean);
  return parts.length ? `/${parts.join('/')}/` : '/';
}

/** The file in dist that an address inside the site leads to. */
function fileFor(path) {
  const clean = decodeURIComponent(path.split('?')[0]);
  return join(dist, clean.endsWith('/') ? `${clean}index.html` : clean);
}

function decode(text) {
  return text
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, dec) => String.fromCodePoint(Number(dec)))
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

function attributes(source) {
  const out = {};
  for (const match of source.matchAll(/([\w:-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g)) {
    out[match[1].toLowerCase()] = decode(match[2] ?? match[3] ?? match[4] ?? '');
  }
  return out;
}

/** All elements with this tag name, as attribute maps. */
function elements(html, tag) {
  const out = [];
  for (const match of html.matchAll(new RegExp(`<${tag}\\b([^>]*)>`, 'gi'))) {
    out.push(attributes(match[1]));
  }
  return out;
}

function flatten(tree, prefix = '', out = new Map()) {
  for (const [key, value] of Object.entries(tree)) {
    if (prefix === '' && key === '_keep') continue;
    const path = prefix ? `${prefix}.${key}` : key;
    if (value && typeof value === 'object' && !Array.isArray(value)) flatten(value, path, out);
    else out.set(path, value);
  }
  return out;
}

const placeholders = (text) => [...text.matchAll(/\{([A-Za-z][A-Za-z0-9]*)\}/g)].map((m) => m[1]);
const tags = (text) => [...text.matchAll(/<\/?[A-Za-z][^>]*>/g)].map((m) => m[0]);

/** What is in `a` but not in `b`, counting repeats. */
function missingFrom(a, b) {
  const pool = [...b];
  const out = [];
  for (const item of a) {
    const index = pool.indexOf(item);
    if (index === -1) out.push(item);
    else pool.splice(index, 1);
  }
  return out;
}

// --------------------------------------------------------------- text files

const stringsDir = join(website, 'src', 'i18n', 'strings');

function readTexts(code) {
  const file = join(stringsDir, `${code}.json`);
  const where = rel(file);
  if (!existsSync(file)) return { where, missing: true };
  try {
    return { where, tree: JSON.parse(readFileSync(file, 'utf8')) };
  } catch (error) {
    fail(where, `is not valid JSON: ${error.message}`);
    return { where, broken: true };
  }
}

function checkMarkup(where, key, value) {
  const found = tags(value);
  const stack = [];
  for (const tag of found) {
    const name = tag.match(/^<\/?([A-Za-z0-9]+)/)[1].toLowerCase();
    if (!ALLOWED_TAGS.includes(name)) {
      fail(`${where} › ${key}`, `uses <${name}>; only ${ALLOWED_TAGS.map((t) => `<${t}>`).join(', ')} are allowed`);
      continue;
    }
    if (tag.startsWith('</')) {
      if (stack.pop() !== name) fail(`${where} › ${key}`, `has a </${name}> that closes nothing`);
    } else {
      stack.push(name);
    }
  }
  if (stack.length) fail(`${where} › ${key}`, `does not close <${stack.join('>, <')}>`);

  const bare = value.replace(/<\/?[A-Za-z][^>]*>/g, '');
  if (/[<>]/.test(bare)) fail(`${where} › ${key}`, 'contains a stray "<" or ">"');
  if (/&(?!(amp|lt|gt|quot|nbsp|#\d+|#x[0-9a-f]+);)/i.test(value)) {
    fail(`${where} › ${key}`, 'contains a bare "&"; write "&amp;" or reword');
  }
  if (found.length && PLAIN_ONLY.some((pattern) => pattern.test(key))) {
    fail(`${where} › ${key}`, 'must be plain text: it is used in an attribute, a title or a label');
  }
  // The markers are matched in upper case only: "todo" is an everyday word in
  // Spanish and Portuguese.
  if (/\b(TODO|FIXME|TBD|XXX)\b/.test(value) || /\blorem ipsum\b/i.test(value)) {
    fail(`${where} › ${key}`, 'looks like placeholder text');
  }
}

function checkTexts() {
  const english = readTexts('en');
  if (english.missing) {
    fail(english.where, 'the English original is missing');
    return { keys: 0 };
  }
  if (english.broken) return { keys: 0 };

  const groups = Object.keys(english.tree).filter((key) => key !== '_keep');
  for (const group of GROUPS) {
    if (!groups.includes(group)) fail(english.where, `has no top-level group "${group}"`);
  }
  for (const group of groups) {
    if (!GROUPS.includes(group)) fail(english.where, `has an unknown top-level group "${group}"`);
  }
  if (!Array.isArray(english.tree._keep) || english.tree._keep.length !== 0) {
    fail(`${english.where} › _keep`, 'must be an empty list in the English file');
  }

  const source = flatten(english.tree);
  for (const [key, value] of source) {
    if (typeof value !== 'string') fail(`${english.where} › ${key}`, 'must be a text');
    else if (!value.trim()) fail(`${english.where} › ${key}`, 'is empty');
    else checkMarkup(english.where, key, value);
  }

  for (const locale of selected) {
    if (locale.code === 'en') continue;
    const texts = readTexts(locale.code);
    if (texts.missing) {
      fail(texts.where, 'the file does not exist: this language is not translated, its pages show English');
      continue;
    }
    if (texts.broken) continue;

    const { where, tree } = texts;
    const keep = tree._keep;
    if (!Array.isArray(keep) || keep.some((entry) => typeof entry !== 'string')) {
      fail(`${where} › _keep`, 'must be a list of keys');
    }
    const kept = new Set(Array.isArray(keep) ? keep : []);
    const own = flatten(tree);

    for (const key of own.keys()) {
      if (!source.has(key)) fail(`${where} › ${key}`, 'is not a key of en.json; remove it');
    }
    for (const key of kept) {
      if (!source.has(key)) fail(`${where} › _keep`, `lists "${key}", which is not a key of en.json`);
      else if (own.get(key) !== source.get(key)) {
        fail(`${where} › _keep`, `lists "${key}", but its value differs from English; remove it from _keep`);
      }
    }

    for (const [key, original] of source) {
      if (typeof original !== 'string') continue;
      const place = `${where} › ${key}`;
      if (!own.has(key)) {
        fail(place, 'key is missing');
        continue;
      }
      const value = own.get(key);
      if (typeof value !== 'string') {
        fail(place, 'must be a text');
        continue;
      }
      if (!value.trim()) {
        fail(place, 'is empty');
        continue;
      }
      if (value === original && !kept.has(key)) {
        fail(place, 'is not translated: the value is the same as English (translate it, or list the key in _keep if it must stay)');
      }

      const lost = missingFrom(placeholders(original), placeholders(value));
      const added = missingFrom(placeholders(value), placeholders(original));
      if (lost.length) fail(place, `placeholder missing: ${lost.map((p) => `{${p}}`).join(', ')}`);
      if (added.length) fail(place, `placeholder not in English: ${added.map((p) => `{${p}}`).join(', ')}`);

      const lostTags = missingFrom(tags(original), tags(value));
      const addedTags = missingFrom(tags(value), tags(original));
      if (lostTags.length) fail(place, `HTML tag missing or changed: ${lostTags.join(' ')}`);
      if (addedTags.length) fail(place, `HTML tag not in English: ${addedTags.join(' ')}`);

      checkMarkup(where, key, value);
    }
  }
  return { keys: source.size };
}

// -------------------------------------------------------------------- pages

const release = JSON.parse(readFileSync(join(website, 'src', 'data', 'release.json'), 'utf8'));
const releaseLinks = new Set([
  release.assets.macos.url,
  release.assets.windows.url,
  release.checksumsUrl,
]);

const pageCache = new Map();
function loadPage(file) {
  if (!pageCache.has(file)) {
    if (!existsSync(file) || !statSync(file).isFile()) {
      pageCache.set(file, null);
    } else {
      const html = readFileSync(file, 'utf8');
      const ids = new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => decode(m[1])));
      pageCache.set(file, { html, ids });
    }
  }
  return pageCache.get(file);
}

let linkCount = 0;

function checkLink(where, address, page) {
  linkCount += 1;
  if (address === '' || address.startsWith('mailto:') || address.startsWith('data:')) return;
  if (address.startsWith('#')) {
    const id = decodeURIComponent(address.slice(1));
    if (id && !page.ids.has(id)) fail(where, `link to "${address}", but the page has no element with that id`);
    return;
  }

  let path = null;
  if (address.startsWith(`${SITE}/`) || address === SITE) path = address.slice(SITE.length) || '/';
  else if (address.startsWith('/') && !address.startsWith('//')) path = address;

  if (path === null) {
    if (address.startsWith('http://')) fail(where, `link to "${address}" is not https`);
    else if (!address.startsWith('https://')) fail(where, `link to "${address}" is neither inside the site nor https`);
    if (address.includes('/releases/download/') && !releaseLinks.has(address)) {
      fail(where, `download link "${address}" is not in src/data/release.json`);
    }
    return;
  }

  const [target, fragment] = path.split('#');
  if (target.startsWith('/b/')) return; // answered by the server, no file
  const file = fileFor(target);
  const found = existsSync(file) && statSync(file).isFile();
  if (!found) {
    fail(where, `broken link "${address}": ${rel(file)} does not exist`);
    return;
  }
  if (fragment && file.endsWith('.html')) {
    const targetPage = loadPage(file);
    const id = decodeURIComponent(fragment);
    if (targetPage && !targetPage.ids.has(id)) {
      fail(where, `broken link "${address}": ${rel(file)} has no element with id "${id}"`);
    }
  }
}

function deepKeys(value, out = new Set()) {
  if (Array.isArray(value)) value.forEach((item) => deepKeys(item, out));
  else if (value && typeof value === 'object') {
    for (const [key, inner] of Object.entries(value)) {
      out.add(key);
      deepKeys(inner, out);
    }
  }
  return out;
}

function checkStructuredData(where, html, locale, page, canonical) {
  const blocks = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)];
  if (blocks.length === 0) {
    fail(where, 'has no structured data');
    return;
  }
  const nodes = [];
  for (const block of blocks) {
    try {
      const data = JSON.parse(block[1]);
      if (data['@context'] !== 'https://schema.org') fail(where, 'structured data has no schema.org @context');
      nodes.push(...(Array.isArray(data['@graph']) ? data['@graph'] : [data]));
    } catch (error) {
      fail(where, `structured data does not parse: ${error.message}`);
      return;
    }
  }

  for (const banned of ['aggregateRating', 'review', 'reviewRating', 'ratingValue', 'interactionStatistic']) {
    if (deepKeys(nodes).has(banned)) fail(where, `structured data contains "${banned}", which must not be there`);
  }

  const byType = (type) => nodes.filter((node) => node['@type'] === type);
  const need = (type) => {
    const found = byType(type);
    if (found.length === 0) fail(where, `structured data has no ${type}`);
    return found[0];
  };

  const publisher = need('Organization');
  if (publisher && !publisher.name) fail(where, 'Organization has no name');
  need('WebSite');

  const wantsSoftware = page.id === 'home' || page.id === 'download';
  if (wantsSoftware) {
    const app = need('SoftwareApplication');
    if (app) {
      for (const field of ['name', 'applicationCategory', 'operatingSystem', 'softwareVersion', 'license', 'downloadUrl', 'url', 'offers']) {
        if (app[field] === undefined || app[field] === '') fail(where, `SoftwareApplication has no ${field}`);
      }
      if (app.softwareVersion !== release.version) {
        fail(where, `SoftwareApplication says version ${app.softwareVersion}, release.json says ${release.version}`);
      }
      if (String(app.offers?.price) !== '0') fail(where, 'SoftwareApplication offers.price is not 0');
      const urls = [].concat(app.downloadUrl ?? []);
      for (const url of urls) {
        if (url.includes('/releases/download/') && !releaseLinks.has(url)) {
          fail(where, `SoftwareApplication downloadUrl "${url}" is not in src/data/release.json`);
        }
      }
    }
  } else if (byType('SoftwareApplication').length) {
    fail(where, 'has SoftwareApplication data, which belongs on the home and download pages only');
  }

  if (page.indexable && page.id !== 'home') {
    const crumbs = need('BreadcrumbList');
    const items = crumbs?.itemListElement ?? [];
    if (crumbs && items.length < 2) fail(where, 'BreadcrumbList has fewer than 2 entries');
    if (crumbs && items.at(-1)?.item !== canonical) fail(where, 'BreadcrumbList does not end at this page');
  } else if (byType('BreadcrumbList').length) {
    fail(where, 'has a BreadcrumbList, which this page should not have');
  }

  if (page.id === 'faq') {
    const faq = need('FAQPage');
    const questions = faq?.mainEntity ?? [];
    if (faq && questions.length < 8) fail(where, `FAQPage has ${questions.length} questions; at least 8 are required`);
    for (const question of questions) {
      if (!question.name || !question.acceptedAnswer?.text) fail(where, 'FAQPage has a question without text or answer');
      else if (/<[a-z]/i.test(question.acceptedAnswer.text)) fail(where, 'FAQPage answer contains HTML');
    }
  }
}

function checkPage(locale, page, seen) {
  const path = pagePath(locale, page);
  const file = fileFor(path);
  const where = rel(file);
  const loaded = loadPage(file);
  if (!loaded) {
    fail(where, `page is missing (${locale.code}, ${page.id})`);
    return false;
  }
  const { html } = loaded;

  const root = elements(html, 'html')[0] ?? {};
  if (root.lang !== locale.hreflang) fail(where, `<html lang> is "${root.lang}", expected "${locale.hreflang}"`);
  if (root.dir !== locale.dir) fail(where, `<html dir> is "${root.dir}", expected "${locale.dir}"`);

  const title = decode((html.match(/<title>([\s\S]*?)<\/title>/) ?? [])[1] ?? '').trim();
  const metas = elements(html, 'meta');
  const meta = (name) => metas.find((m) => m.name === name || m.property === name)?.content?.trim();
  const description = meta('description');
  if (!title) fail(where, 'has no <title>');
  if (!description) fail(where, 'has no description');

  if (page.indexable) {
    for (const [kind, value] of [['title', title], ['description', description]]) {
      if (!value) continue;
      const other = seen[kind].get(value);
      if (other) fail(where, `has the same ${kind} as ${other}`);
      else seen[kind].set(value, where);
    }
  }

  const links = elements(html, 'link');
  const canonicals = links.filter((l) => l.rel === 'canonical');
  const alternates = links.filter((l) => l.rel === 'alternate' && l.hreflang);
  const canonical = `${SITE}${path}`;
  const robots = meta('robots') ?? '';

  if (page.indexable) {
    if (canonicals.length !== 1) fail(where, `has ${canonicals.length} canonical addresses, expected 1`);
    else if (canonicals[0].href !== canonical) fail(where, `canonical is "${canonicals[0].href}", expected "${canonical}"`);
    if (/noindex/i.test(robots)) fail(where, 'is marked noindex but should be indexable');

    if (alternates.length !== LOCALES.length + 1) {
      fail(where, `lists ${alternates.length} language versions, expected ${LOCALES.length} + 1`);
    }
    for (const other of LOCALES) {
      const expected = `${SITE}${pagePath(other, page)}`;
      const found = alternates.filter((a) => a.hreflang === other.hreflang);
      if (found.length !== 1) fail(where, `lists hreflang="${other.hreflang}" ${found.length} times, expected once`);
      else if (found[0].href !== expected) fail(where, `hreflang="${other.hreflang}" points to "${found[0].href}", expected "${expected}"`);
    }
    const fallback = alternates.filter((a) => a.hreflang === 'x-default');
    const expectedDefault = `${SITE}${pagePath(LOCALES[0], page)}`;
    if (fallback.length !== 1) fail(where, 'has no single hreflang="x-default"');
    else if (fallback[0].href !== expectedDefault) fail(where, `x-default points to "${fallback[0].href}", expected "${expectedDefault}"`);
  } else {
    if (!/noindex/i.test(robots)) fail(where, 'must be marked noindex');
    if (canonicals.length) fail(where, 'must not have a canonical address');
    if (alternates.length) fail(where, 'must not list language versions');
  }

  for (const name of ['og:title', 'og:description', 'og:image', 'og:locale', 'og:type', 'twitter:card']) {
    if (!meta(name)) fail(where, `has no ${name}`);
  }
  if (meta('og:image') && meta('og:image') !== `${SITE}/og.png`) fail(where, `og:image is "${meta('og:image')}"`);
  if (page.indexable && meta('og:url') !== canonical) fail(where, `og:url is "${meta('og:url')}", expected "${canonical}"`);

  checkStructuredData(where, html, locale, page, canonical);

  // Links and pictures.
  for (const anchor of elements(html, 'a')) {
    if (anchor.href === undefined) fail(where, 'has an <a> without href');
    else checkLink(where, anchor.href, loaded);
  }
  for (const link of links) {
    if (link.rel !== 'canonical' && link.rel !== 'alternate' && link.href) checkLink(where, link.href, loaded);
  }
  for (const script of elements(html, 'script')) {
    if (script.src) checkLink(where, script.src, loaded);
  }
  for (const img of elements(html, 'img')) {
    const name = img.src ?? '(no src)';
    if (!img.src) fail(where, 'has an <img> without src');
    else checkLink(where, img.src, loaded);
    if (img['data-anim']) checkLink(where, img['data-anim'], loaded);
    if (!/^\d+$/.test(img.width ?? '') || !/^\d+$/.test(img.height ?? '')) {
      fail(where, `picture ${name} has no width and height`);
    }
    if (img.alt === undefined) fail(where, `picture ${name} has no alt text`);
  }

  // Nothing from inside a private network belongs on a public page.
  const text = html.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
  const privateAddress = text.match(/\b(10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/);
  if (privateAddress) fail(where, `contains the private network address ${privateAddress[0]}`);

  return true;
}

function checkPages() {
  let count = 0;
  for (const locale of selected) {
    const seen = { title: new Map(), description: new Map() };
    for (const page of PAGES) {
      if (checkPage(locale, page, seen)) count += 1;
    }
  }

  if (everything) {
    // No page outside the 108, and none forgotten.
    const expected = new Set(LOCALES.flatMap((l) => PAGES.map((p) => fileFor(pagePath(l, p)))));
    const walk = (dir) =>
      readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)],
      );
    const built = walk(dist).filter((file) => file.endsWith('.html'));
    for (const file of built) {
      if (!expected.has(file)) fail(rel(file), 'is not one of the pages of the contract');
    }
    if (built.length !== expected.size) {
      fail(rel(dist), `has ${built.length} pages, expected ${expected.size} (18 languages × 6 pages)`);
    }
  }
  return count;
}

// --------------------------------------------------------------- site files

function checkSitemap() {
  const file = join(dist, 'sitemap.xml');
  const where = rel(file);
  if (!existsSync(file)) return fail(where, 'is missing');
  const xml = readFileSync(file, 'utf8');
  const entries = [...xml.matchAll(/<url>([\s\S]*?)<\/url>/g)].map((match) => {
    const block = match[1];
    return {
      loc: decode((block.match(/<loc>([^<]*)<\/loc>/) ?? [])[1] ?? ''),
      lastmod: (block.match(/<lastmod>([^<]*)<\/lastmod>/) ?? [])[1],
      links: [...block.matchAll(/<xhtml:link\b([^>]*)\/>/g)].map((m) => attributes(m[1])),
    };
  });
  const byLoc = new Map(entries.map((entry) => [entry.loc, entry]));
  const today = new Date().toISOString().slice(0, 10);

  const indexable = PAGES.filter((page) => page.indexable);
  for (const locale of selected) {
    for (const page of indexable) {
      const loc = `${SITE}${pagePath(locale, page)}`;
      const entry = byLoc.get(loc);
      if (!entry) {
        fail(where, `does not list ${loc}`);
        continue;
      }
      if (!/^\d{4}-\d{2}-\d{2}$/.test(entry.lastmod ?? '') || Number.isNaN(Date.parse(entry.lastmod))) {
        fail(where, `${loc} has no valid lastmod`);
      } else if (entry.lastmod > today) {
        fail(where, `${loc} has a lastmod in the future (${entry.lastmod})`);
      }
      if (entry.links.length !== LOCALES.length + 1) {
        fail(where, `${loc} lists ${entry.links.length} language versions, expected ${LOCALES.length} + 1`);
      }
      for (const other of LOCALES) {
        const expected = `${SITE}${pagePath(other, page)}`;
        if (!entry.links.some((l) => l.hreflang === other.hreflang && l.href === expected)) {
          fail(where, `${loc} does not list hreflang="${other.hreflang}" as ${expected}`);
        }
      }
      if (!entry.links.some((l) => l.hreflang === 'x-default' && l.href === `${SITE}${pagePath(LOCALES[0], page)}`)) {
        fail(where, `${loc} has no correct x-default`);
      }
    }
  }

  if (everything) {
    const expected = LOCALES.length * indexable.length;
    if (entries.length !== expected) fail(where, `lists ${entries.length} pages, expected ${expected}`);
    for (const entry of entries) {
      if (!entry.loc.startsWith(`${SITE}/`)) fail(where, `lists "${entry.loc}", which is not on ${SITE}`);
      else if (!existsSync(fileFor(entry.loc.slice(SITE.length)))) fail(where, `lists ${entry.loc}, which was not built`);
      else if (entry.loc.includes('/404')) fail(where, `lists the not-indexable page ${entry.loc}`);
    }
  }
}

function checkRobots() {
  const file = join(dist, 'robots.txt');
  const where = rel(file);
  if (!existsSync(file)) return fail(where, 'is missing');
  const groups = new Map();
  let current = [];
  let sitemap = null;
  for (const raw of readFileSync(file, 'utf8').split('\n')) {
    const line = raw.trim();
    const match = line.match(/^([A-Za-z-]+):\s*(.*)$/);
    if (!match) {
      current = [];
      continue;
    }
    const [, field, value] = match;
    if (/^user-agent$/i.test(field)) {
      const rules = [];
      groups.set(value, rules);
      current = rules;
    } else if (/^sitemap$/i.test(field)) sitemap = value;
    else current.push(`${field.toLowerCase()}: ${value}`);
  }
  for (const agent of ['*', ...CRAWLERS]) {
    const rules = groups.get(agent);
    if (!rules) fail(where, `has no rules for "${agent}"`);
    else {
      if (!rules.includes('allow: /')) fail(where, `does not allow "/" for "${agent}"`);
      if (rules.some((rule) => rule === 'disallow: /' || rule === 'disallow: /*')) fail(where, `shuts out "${agent}"`);
      if (!rules.includes('disallow: /b/')) fail(where, `does not close /b/ for "${agent}"`);
    }
  }
  if (sitemap !== `${SITE}/sitemap.xml`) fail(where, `Sitemap is "${sitemap}", expected ${SITE}/sitemap.xml`);
}

function checkLlms() {
  const file = join(dist, 'llms.txt');
  const where = rel(file);
  if (!existsSync(file)) return fail(where, 'is missing');
  const text = readFileSync(file, 'utf8');
  const lines = text.split('\n');
  if (!/^# \S/.test(lines[0])) fail(where, 'does not start with a "# title" line');
  if (!lines.some((line) => line.startsWith('> '))) fail(where, 'has no "> summary" line');
  if (!text.includes(release.version)) fail(where, `does not mention version ${release.version}`);
  const english = LOCALES[0];
  for (const page of PAGES.filter((p) => p.indexable)) {
    const url = `${SITE}${pagePath(english, page)}`;
    if (!text.includes(`(${url})`)) fail(where, `does not link to ${url}`);
  }
  for (const match of text.matchAll(/\((https?:\/\/[^)\s]+)\)/g)) {
    const url = match[1];
    if (url.startsWith(`${SITE}/`)) {
      const target = url.slice(SITE.length).split('#')[0];
      if (!existsSync(fileFor(target))) fail(where, `links to ${url}, which was not built`);
    } else if (url.includes('/releases/download/') && !releaseLinks.has(url)) {
      fail(where, `download link ${url} is not in src/data/release.json`);
    }
  }
}

function checkAssets() {
  const icon = join(dist, 'favicon.svg');
  if (!existsSync(icon)) fail(rel(icon), 'is missing');
  const og = join(dist, 'og.png');
  if (!existsSync(og)) return fail(rel(og), 'is missing');
  const head = readFileSync(og).subarray(0, 24);
  const isPng = head.subarray(1, 4).toString('latin1') === 'PNG';
  const width = isPng ? head.readUInt32BE(16) : 0;
  const height = isPng ? head.readUInt32BE(20) : 0;
  if (width !== 1200 || height !== 630) fail(rel(og), `is ${width} × ${height}, expected 1200 × 630`);
}

// ------------------------------------------------------------------- styles

function checkStyles() {
  const physical = [
    [/\b(margin|padding|border|inset)-(left|right)\b/, 'use -inline-start / -inline-end'],
    [/(^|[\s;{])(left|right)\s*:/, 'use inset-inline-start / inset-inline-end'],
    [/\btext-align\s*:\s*(left|right)\b/, 'use text-align: start / end'],
    [/\b(float|clear)\s*:\s*(left|right)\b/, 'use inline-start / inline-end'],
    [/\bborder-(top|bottom)-(left|right)-radius\b/, 'use border-start-start-radius and its siblings'],
  ];
  const scan = (file, css, firstLine) => {
    css.split('\n').forEach((line, index) => {
      const code = line.replace(/\/\*.*?\*\//g, '');
      for (const [pattern, advice] of physical) {
        if (pattern.test(code)) fail(`${rel(file)}:${firstLine + index}`, `physical direction in "${code.trim()}": ${advice}`);
      }
    });
  };

  const sheet = join(website, 'src', 'styles', 'global.css');
  if (existsSync(sheet)) scan(sheet, readFileSync(sheet, 'utf8').replace(/\/\*[\s\S]*?\*\//g, (c) => c.replace(/[^\n]/g, ' ')), 1);
  for (const dir of ['components', 'layouts', 'pages']) {
    const full = join(website, 'src', dir);
    if (!existsSync(full)) continue;
    for (const name of readdirSync(full).filter((n) => n.endsWith('.astro'))) {
      const file = join(full, name);
      const source = readFileSync(file, 'utf8');
      for (const match of source.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)) {
        scan(file, match[1], source.slice(0, match.index).split('\n').length);
      }
      const inline = source.match(/style="[^"]*\b(left|right)\b[^"]*"/);
      if (inline) fail(rel(file), `inline style with a physical direction: ${inline[0]}`);
    }
  }
}

// ---------------------------------------------------------------------- run

console.log(
  `check: ${everything ? 'all 18 languages' : `languages ${selected.map((l) => l.code).join(', ')} (${selected.length} of ${LOCALES.length})`}`,
);

const { keys } = checkTexts();
let pages = 0;
if (!existsSync(dist)) {
  fail(rel(dist), 'does not exist: build the site first (pnpm --dir website build)');
} else {
  pages = checkPages();
  checkSitemap();
  checkRobots();
  checkLlms();
  checkAssets();
}
checkStyles();

if (problems.length) {
  for (const { where, message } of problems) console.log(`  ✗ ${where}: ${message}`);
  const places = new Set(problems.map((p) => p.where.split(' › ')[0].split(':')[0]));
  console.log(`check: FAILED, ${problems.length} problem${problems.length === 1 ? '' : 's'} in ${places.size} file${places.size === 1 ? '' : 's'}`);
  process.exit(1);
}

console.log(
  `check: OK. ${selected.length} language${selected.length === 1 ? '' : 's'}, ${keys} text keys each, ${pages} pages, ${linkCount} links and pictures`,
);
