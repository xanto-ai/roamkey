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
//   demo wall    every home page carries the demo as the contract describes it
//                (the still picture and the three steps, the hidden stage with
//                its nine computers, the controls) and its styles in the head;
//                no other page has either; no page has a <style> in its body;
//                "{name}" is in the three status texts and nowhere else
//   site files   sitemap.xml, robots.txt, llms.txt, favicon.svg, og.png
//   styles       no physical left/right properties (Arabic is right-to-left)

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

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
  'theme',
  'a11y',
];

// The demo wall of the home page (demo-contract.md, sections 1, 5 and 8): the
// computers in the order in which they appear, with their column and row
// relative to the host. Kept here on purpose, like the language list; it is
// compared with src/data/demo.ts and with what the build wrote.
const WALL = [
  ['host', 0, 0],
  ['r', 1, 0],
  ['l', -1, 0],
  ['d', 0, 1],
  ['u', 0, -1],
  ['dr', 1, 1],
  ['ur', 1, -1],
  ['dl', -1, 1],
  ['ul', -1, -1],
].map(([id, col, row], order) => ({ id, col, row, order }));
const WALL_LAYOUTS = ['3', '5', '9'];
const WALL_START = 3;

// Texts the demo's script fills in while it runs; "{name}" is a computer.
const NAME_KEYS = ['home.demo.status.on', 'home.demo.status.copied', 'home.demo.status.pasted'];
// Attribute of the demo's outermost element, and the text it carries.
const DEMO_SAYS = {
  'data-say-on': 'home.demo.status.on',
  'data-say-copied': 'home.demo.status.copied',
  'data-say-pasted': 'home.demo.status.pasted',
  'data-say-edge': 'home.demo.status.edge',
  'data-say-released': 'home.demo.status.released',
  'data-say-auto': 'home.demo.status.auto',
  'data-typed': 'home.demo.typed',
};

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
    // A translation must have the placeholders of the English text (below),
    // so this holds for every language once it holds here.
    if (typeof value === 'string' && placeholders(value).includes('name') !== NAME_KEYS.includes(key)) {
      fail(
        `${english.where} › ${key}`,
        NAME_KEYS.includes(key)
          ? 'must contain {name}: the demo puts the name of a computer there'
          : `contains {name}, which only ${NAME_KEYS.join(', ')} may use`,
      );
    }
  }
  for (const key of NAME_KEYS) {
    if (!source.has(key)) fail(english.where, `has no "${key}"`);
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
  checkDemo(where, html, locale, page);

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

// ---------------------------------------------------------------- demo wall

const textCache = new Map();
/** The texts of a language as plain text by key; empty when its file is unreadable. */
function plainTexts(code) {
  if (!textCache.has(code)) {
    let texts = new Map();
    try {
      texts = flatten(JSON.parse(readFileSync(join(stringsDir, `${code}.json`), 'utf8')));
    } catch {
      // Reported by the check of the text files.
    }
    textCache.set(code, texts);
  }
  const texts = textCache.get(code);
  // As the site writes a text into an attribute or a label: without tags.
  return (key) => {
    const value = texts.get(key);
    return typeof value === 'string' ? decode(value.replace(/<[^>]+>/g, '').replace(/&nbsp;/g, ' ')) : null;
  };
}

/** Every opening tag of a page, in order: name, attributes, where it starts. */
function openingTags(html) {
  const out = [];
  for (const match of html.matchAll(/<([a-z][a-z0-9]*)\b([^>]*)>/gi)) {
    out.push({ tag: match[1].toLowerCase(), attrs: attributes(match[2]), at: match.index, end: match.index + match[0].length });
  }
  return out;
}

function checkDemo(where, html, locale, page) {
  // Styles belong in the head: the layout has a place there for what one page
  // needs, and a <style> among the content is not valid HTML.
  const [head, content = ''] = html.split('</head>');
  if (/<style\b/i.test(content)) fail(where, 'has a <style> in its <body>; styles go into the <head>');
  const styled = [...head.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)].some((sheet) => sheet[1].includes('.demo-stage'));

  const body = html.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
  const all = openingTags(body);
  const having = (name, list = all) => list.filter((el) => name in el.attrs);
  const roots = having('data-demo');

  if (page.id !== 'home') {
    if (roots.length) fail(where, 'has the demo wall ([data-demo]), which belongs on the home page only');
    if (html.includes('.demo-stage')) fail(where, 'carries the stylesheet of the demo wall (src/styles/demo.css), which belongs on the home page only');
    if (body.includes('{name}')) fail(where, 'shows a bare "{name}"');
    return;
  }
  if (roots.length !== 1) {
    fail(where, `has ${roots.length} demo walls ([data-demo]), expected 1`);
    return;
  }

  if (!styled) fail(where, 'demo wall: its styles (src/styles/demo.css) are not in a <style> of the <head>');

  const text = plainTexts(locale.code);
  const english = plainTexts('en');
  // What the page should say for a key: the language's text, or English while
  // the language has none (the check of the text files reports that).
  const wording = (key) => text(key) ?? english(key);
  /** The text between an opening tag and the next tag. */
  const labelOf = (el) => decode(body.slice(el.end, body.indexOf('<', el.end))).trim();
  const one = (name, list = all) => {
    const found = having(name, list);
    if (found.length !== 1) fail(where, `demo wall: has ${found.length} elements with ${name}, expected 1`);
    return found[0] ?? null;
  };

  const root = roots[0].attrs;
  if (root['data-demo-state'] !== 'static') fail(where, `demo wall: data-demo-state is "${root['data-demo-state']}" in the built page, expected "static"`);
  if (root['data-layout'] !== String(WALL_START)) fail(where, `demo wall: data-layout is "${root['data-layout']}", expected "${WALL_START}"`);
  if (root['data-active'] !== WALL[0].id) fail(where, `demo wall: data-active is "${root['data-active']}", expected "${WALL[0].id}"`);
  for (const [attribute, key] of Object.entries(DEMO_SAYS)) {
    const value = root[attribute];
    if (!value) fail(where, `demo wall: [data-demo] has no ${attribute} (the text ${key})`);
    else if (value !== wording(key)) fail(where, `demo wall: ${attribute} is not the text ${key}`);
    if (value && value.includes('{name}') !== NAME_KEYS.includes(key)) {
      fail(where, `demo wall: ${attribute} ${NAME_KEYS.includes(key) ? 'has lost its {name}' : 'must not contain {name}'}`);
    }
  }
  // The script fills in the three names; anywhere else "{name}" would show.
  const names = body.split('{name}').length - 1;
  if (names !== NAME_KEYS.length) fail(where, `"{name}" appears ${names} times, expected ${NAME_KEYS.length} (the three status texts of the demo)`);

  const fallback = one('data-demo-fallback');
  const live = one('data-demo-live');
  const stage = one('data-demo-stage');
  const status = one('data-demo-status');
  const skip = one('data-demo-skip');
  const note = one('data-demo-note');
  const end = all.find((el) => el.attrs.id === 'demo-end');
  if (!fallback || !live || !stage || !status || !skip || !note) return;

  const between = (from, to) => all.filter((el) => el.at > from && el.at < to);
  const last = end ? end.at : body.length;

  // What shows without scripts: the still picture and the three steps.
  if ('hidden' in fallback.attrs) fail(where, 'demo wall: [data-demo-fallback] is hidden; it is what shows without scripts');
  const still = between(fallback.at, live.at);
  const pictures = still.filter((el) => el.tag === 'img');
  if (pictures.length !== 1) fail(where, `demo wall: the fallback has ${pictures.length} pictures, expected 1`);
  else {
    const img = pictures[0].attrs;
    if (!/^\/first\/hero\.[\w-]+\.webp$/.test(img.src ?? '')) fail(where, `demo wall: the fallback picture is "${img.src}", expected the first-screen still /first/hero.<set>.webp`);
    if (img.fetchpriority !== 'high') fail(where, 'demo wall: the fallback picture has no fetchpriority="high"');
    if (img.loading === 'lazy') fail(where, 'demo wall: the fallback picture is loaded lazily; it is the largest element of the first screen');
    if (!img.alt) fail(where, 'demo wall: the fallback picture has no alt text');
  }
  const steps = still.filter((el) => el.tag === 'li');
  if (steps.length !== 3 || still.filter((el) => el.tag === 'ol').length !== 1) {
    fail(where, `demo wall: the fallback has ${steps.length} steps (<li> in one <ol>), expected 3`);
  } else {
    steps.forEach((step, index) => {
      const key = `home.demo.steps.s${index + 1}`;
      if (labelOf(step) !== wording(key)) fail(where, `demo wall: step ${index + 1} of the fallback is not the text ${key}`);
    });
  }

  // Everything that needs the script waits inside a hidden element.
  if (!('hidden' in live.attrs)) fail(where, 'demo wall: [data-demo-live] is not hidden in the built page');
  if (!('hidden' in skip.attrs)) fail(where, 'demo wall: a[data-demo-skip] is not hidden in the built page');
  if (skip.tag !== 'a' || skip.attrs.href !== '#demo-end') fail(where, 'demo wall: [data-demo-skip] is not a link to "#demo-end"');
  else if (labelOf(skip) !== wording('home.demo.skip')) fail(where, 'demo wall: the skip link is not the text home.demo.skip');
  const firstFocusable = between(roots[0].at, last).find((el) => ['a', 'button', 'input'].includes(el.tag) || 'tabindex' in el.attrs);
  if (firstFocusable !== skip) fail(where, 'demo wall: a[data-demo-skip] is not the first thing in the demo that takes the focus');
  if (!end) fail(where, 'demo wall: there is no element with id "demo-end" for the skip link');
  else if (end.at < status.at || end.at < note.at) fail(where, 'demo wall: the element with id "demo-end" is not after the demo');
  for (const el of [stage, status, note]) {
    if (el.at < live.at || el.at > last) fail(where, `demo wall: <${el.tag}> of the stage or its controls is outside [data-demo-live]`);
  }

  // The stage.
  if (stage.attrs.tabindex !== '0') fail(where, 'demo wall: [data-demo-stage] has no tabindex="0"');
  if (stage.attrs.dir !== 'ltr') fail(where, 'demo wall: [data-demo-stage] has no dir="ltr" (left stays left in every language)');
  if (stage.attrs['aria-label'] !== wording('home.demo.label')) fail(where, 'demo wall: aria-label of the stage is not the text home.demo.label');
  const described = all.find((el) => el.attrs.id && el.attrs.id === stage.attrs['aria-describedby']);
  if (!described) fail(where, 'demo wall: aria-describedby of the stage names no element of the page');
  else if (labelOf(described) !== wording('home.demo.intro')) fail(where, 'demo wall: the description of the stage is not the text home.demo.intro');

  const computers = having('data-computer');
  const ids = computers.map((el) => el.attrs['data-computer']);
  if (ids.join(',') !== WALL.map((c) => c.id).join(',')) {
    fail(where, `demo wall: the computers are "${ids.join(', ')}", expected "${WALL.map((c) => c.id).join(', ')}"`);
  } else {
    computers.forEach((el, index) => {
      const want = WALL[index];
      const { attrs } = el;
      const name = `computer "${want.id}"`;
      if (el.at < stage.at) fail(where, `demo wall: ${name} is outside the stage`);
      if (attrs['data-col'] !== String(want.col) || attrs['data-row'] !== String(want.row)) {
        fail(where, `demo wall: ${name} is at column ${attrs['data-col']}, row ${attrs['data-row']}; expected ${want.col}, ${want.row}`);
      }
      if ('data-host' in attrs !== (index === 0)) fail(where, `demo wall: ${name} ${index === 0 ? 'has no data-host' : 'has data-host, which only the host carries'}`);
      const absent = want.order >= WALL_START;
      if ('data-absent' in attrs !== absent) fail(where, `demo wall: ${name} ${absent ? 'has no data-absent' : 'has data-absent'} in the layout of ${WALL_START}`);
      if (absent && attrs['aria-hidden'] !== 'true') fail(where, `demo wall: ${name} is not in the first layout and has no aria-hidden="true"`);

      const inside = between(el.at, computers[index + 1]?.at ?? having('data-demo-pointer')[0]?.at ?? last);
      for (const part of ['data-screen', 'data-name', 'data-note']) {
        if (having(part, inside).length !== 1) fail(where, `demo wall: ${name} has ${having(part, inside).length} elements with ${part}, expected 1`);
      }
      for (const act of ['copy', 'paste']) {
        const buttons = inside.filter((part) => part.attrs['data-act'] === act);
        if (buttons.length !== 1) fail(where, `demo wall: ${name} has ${buttons.length} elements with data-act="${act}", expected 1`);
        else if (labelOf(buttons[0]) !== wording(`home.demo.${act}`)) fail(where, `demo wall: the ${act} button of ${name} is not the text home.demo.${act}`);
      }
      const wallpaper = (attrs.style ?? '').match(/url\(([^)]+)\)/)?.[1];
      if (!wallpaper) fail(where, `demo wall: ${name} names no wallpaper`);
      else if (!wallpaper.startsWith('/media/wallpapers/') || !existsSync(fileFor(wallpaper))) fail(where, `demo wall: the wallpaper "${wallpaper}" of ${name} is not in the build`);
    });
  }
  const pointer = one('data-demo-pointer');
  if (pointer && pointer.attrs['aria-hidden'] !== 'true') fail(where, 'demo wall: [data-demo-pointer] has no aria-hidden="true"');
  const input = one('data-demo-input');
  if (input && (input.tag !== 'input' || input.attrs.tabindex !== '-1' || !input.attrs['aria-label'])) {
    fail(where, 'demo wall: [data-demo-input] must be an <input tabindex="-1"> with an aria-label');
  }

  // The controls below the stage.
  const radios = all.filter((el) => el.tag === 'input' && el.attrs.name === 'demo-layout');
  if (radios.map((el) => el.attrs.value).join(',') !== WALL_LAYOUTS.join(',') || radios.some((el) => el.attrs.type !== 'radio')) {
    fail(where, `demo wall: the layout choices are "${radios.map((el) => el.attrs.value).join(', ')}", expected three radio buttons ${WALL_LAYOUTS.join(', ')}`);
  } else {
    const checked = radios.filter((el) => 'checked' in el.attrs).map((el) => el.attrs.value);
    if (checked.join(',') !== String(WALL_START)) fail(where, `demo wall: the checked layout is "${checked.join(', ')}", expected ${WALL_START}`);
    const group = all.filter((el) => el.tag === 'fieldset' && el.at < radios[0].at && el.at > live.at).at(-1);
    const legend = group && between(group.at, radios[0].at).find((el) => el.tag === 'legend');
    if (!legend) fail(where, 'demo wall: the layout choices are not in a <fieldset> with a <legend>');
    else if (labelOf(legend) !== wording('home.demo.layout.label')) fail(where, 'demo wall: the legend of the layout choices is not the text home.demo.layout.label');
    radios.forEach((radio, index) => {
      const before = all[all.indexOf(radio) - 1];
      const after = all[all.indexOf(radio) + 1];
      if (before?.tag !== 'label') fail(where, `demo wall: the layout choice ${radio.attrs.value} is not inside a <label>`);
      else if (!after || labelOf(after) !== wording(`home.demo.layout.l${WALL_LAYOUTS[index]}`)) {
        fail(where, `demo wall: the label of the layout choice ${radio.attrs.value} is not the text home.demo.layout.l${WALL_LAYOUTS[index]}`);
      }
    });
  }
  for (const act of ['copy', 'paste']) {
    const button = one(`data-demo-${act}`);
    if (!button) continue;
    if (button.tag !== 'button' || button.attrs.type !== 'button') fail(where, `demo wall: [data-demo-${act}] is not a <button type="button">`);
    else if (labelOf(button) !== wording(`home.demo.${act}`)) fail(where, `demo wall: the ${act} button is not the text home.demo.${act}`);
    if (button.at < stage.at || button.at > last) fail(where, `demo wall: the ${act} button is not below the stage`);
  }
  if (status.attrs['aria-live'] !== 'polite') fail(where, 'demo wall: [data-demo-status] has no aria-live="polite"');
  if (labelOf(note) !== wording('home.demo.note')) fail(where, 'demo wall: [data-demo-note] is not the text home.demo.note');
}

/** src/data/demo.ts says where the computers are; the contract says the same. */
async function checkDemoData() {
  const file = join(website, 'src', 'data', 'demo.ts');
  const where = rel(file);
  if (!existsSync(file)) return fail(where, 'is missing: the demo wall has no computers');
  let data;
  try {
    data = await import(pathToFileURL(file).href);
  } catch (error) {
    return fail(where, `cannot be read (this needs the Node version of package.json): ${error.message}`);
  }
  const listed = data.COMPUTERS.map((c) => `${c.id} ${c.col} ${c.row} ${c.order}`).join(', ');
  const wanted = WALL.map((c) => `${c.id} ${c.col} ${c.row} ${c.order}`).join(', ');
  if (listed !== wanted) fail(where, `lists the computers as "${listed}" (id, column, row, order); the contract says "${wanted}"`);
  if (data.HOST !== WALL[0].id) fail(where, `names "${data.HOST}" as the host, expected "${WALL[0].id}"`);
  if (data.LAYOUTS.join(',') !== WALL_LAYOUTS.join(',')) fail(where, `offers the layouts ${data.LAYOUTS.join(', ')}, expected ${WALL_LAYOUTS.join(', ')}`);
  if (data.DEFAULT_LAYOUT !== WALL_START) fail(where, `starts with ${data.DEFAULT_LAYOUT} computers, expected ${WALL_START}`);
  for (const computer of data.COMPUTERS) {
    const drawing = join(repo, 'docs', 'tour', 'wallpapers', `${computer.wallpaper}.svg`);
    if (!existsSync(drawing)) fail(where, `"${computer.id}" shows the wallpaper "${computer.wallpaper}", but ${rel(drawing)} does not exist`);
    else if (statSync(drawing).size > 3072) fail(rel(drawing), `is ${statSync(drawing).size} bytes; a wallpaper may be 3 kB at most`);
  }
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

  const sheets = join(website, 'src', 'styles');
  for (const name of existsSync(sheets) ? readdirSync(sheets).filter((n) => n.endsWith('.css')).sort() : []) {
    const sheet = join(sheets, name);
    scan(sheet, readFileSync(sheet, 'utf8').replace(/\/\*[\s\S]*?\*\//g, (c) => c.replace(/[^\n]/g, ' ')), 1);
  }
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
await checkDemoData();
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
