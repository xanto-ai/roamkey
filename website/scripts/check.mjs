#!/usr/bin/env node
// Checks the text files and the built site against the rules the site is
// built to (see website/README.md). Run it after a build:
//
//   node website/scripts/check.mjs                      all 18 languages
//   node website/scripts/check.mjs --locales en,zh-hans only these languages
//   node website/scripts/check.mjs --dist <directory>   another build output
//
// It prints every problem with the place it was found and exits with status 1
// when there is at least one. Nothing is changed.
//
// Before anything else it runs the publishing check of the articles
// (scripts/content-check.mjs, which prints its own lines); a problem there
// fails this check too, so scripts/deploy.sh cannot publish past it. The
// environment variable ROAMKEY_CONTENT_DIR names another content directory
// than website/content, for rehearsals.
//
// What it looks at:
//   articles     the source files, by scripts/content-check.mjs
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
//   content      the list of every section and every article in each of its
//                languages, as content-contract.md describes them: the marks
//                of the page, its headings and anchors, sources, neighbours,
//                page information and structured data, the sharing picture
//                (1200 × 630, 60 kB at most; nothing but PNG pictures in
//                dist/og), the pictures in the page's language with their
//                sizes, captions and stills (media-contract.md, section 3),
//                no script of its own; the newest articles on the home page; the menu of the sections
//                in the header and the footer; the pages at old addresses
//   site files   sitemap.xml, robots.txt, llms.txt, the feeds, favicon.svg,
//                og.png
//   styles       no physical left/right properties (Arabic is right-to-left)

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { SECTIONS, contentDir } from '../src/data/content-dir.mjs';
import { hasMarker, pictureSize } from '../src/markdown/plugins.mjs';
import { checkContent, formatProblem, localDay } from './content-check.mjs';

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
  'content',
];

// The content sections (content-contract.md, sections 4 to 6 and 11).
const ARTICLE_TYPE = { docs: 'TechArticle', guides: 'TechArticle', blog: 'BlogPosting', changelog: 'BlogPosting', compare: 'Article' };
const FEED_SECTIONS = ['blog', 'changelog'];
const FEED_SIZE = 20;
const LATEST_SIZE = 3;
const RELATED_SIZE = 3;
const COVER = { width: 1200, height: 630, bytes: 60 * 1024 };
// The languages whose pages show the Chinese set of the pictures that exist in
// English and Chinese only ("media" in src/i18n/locales.ts); every other
// language shows the English one. The Chinese pictures are in simplified Chinese, so the pages in
// traditional Chinese show the English set, as the home page does.
const CHINESE_PICTURES = ['zh-hans'];
// A rule of src/styles/article.css: where it is, the sheet is.
const ARTICLE_STYLES = '.article-layout';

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

// From the repository root; a place outside it (another content directory) as it is.
const rel = (path) => {
  const short = relative(repo, path) || '.';
  return short.startsWith('..') ? path : short;
};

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

// ------------------------------------------------------------------ content

// Only ASCII whitespace: U+00A0 and U+202F (French punctuation) must stay as the pages carry them.
const collapse = (text) => text.replace(/[ \t\n\r\f\v]+/g, ' ').replace(/^ | $/g, '');
/** What a reader sees of a piece of HTML: without tags, entities decoded. */
const visible = (html) => collapse(decode(html.replace(/<[^>]+>/g, ' ').replace(/&nbsp;/g, ' ')));

let contentErrors = 0;
/** What the articles say the site must contain; null while the articles themselves have errors. */
let content = null;
/** Addresses the articles may show as examples (facts.json). */
let exampleAddresses = [];

const bySlug = (a, b) => (a.slug < b.slug ? -1 : a.slug > b.slug ? 1 : 0);
const byDate = (a, b) => (a.published === b.published ? bySlug(a, b) || SECTIONS.indexOf(a.section) - SECTIONS.indexOf(b.section) : a.published < b.published ? 1 : -1);
const byOrder = (a, b) => (a.order ?? 0) - (b.order ?? 0) || bySlug(a, b);

/**
 * Runs the publishing check on the source files and, when they pass, works
 * out from them what the build must contain. From the sources on purpose: the
 * build is compared with what was written, not with itself.
 */
function checkSources() {
  const dir = contentDir(website);
  if (!existsSync(dir)) {
    fail(rel(dir), 'does not exist: there is no content directory to build from');
    return;
  }
  const ctx = checkContent(dir);
  for (const problem of [...ctx.errors, ...ctx.warnings]) console.log(formatProblem(problem));
  contentErrors = ctx.errors.length;
  if (Array.isArray(ctx.facts?.exampleAddresses)) exampleAddresses = ctx.facts.exampleAddresses;
  if (contentErrors) return;

  // The publishing check passed, so every address is in the registry.
  const registry = new Map(ctx.media.data.pictures.map((entry) => [entry.address, entry]));
  const visit = (node, see) => {
    see(node);
    for (const child of node.children ?? []) visit(child, see);
  };
  /** The pictures of a language file in order: the entry of the registry and the description. */
  const picturesOf = ({ parsed }) => {
    const out = [];
    visit(parsed.tree, (node) => {
      if (node.type !== 'image' && node.type !== 'imageReference') return;
      const address = node.type === 'image' ? node.url : parsed.definitions.get(node.identifier);
      out.push({ ...registry.get(address), alt: node.alt ?? '' });
    });
    return out;
  };

  const articles = ctx.articles.map((article) => {
    const original = article.files.get(article.original);
    const { data, tree, footnotes } = original.parsed;
    const depths = [];
    visit(tree, (node) => {
      if (node.type === 'heading') depths.push(node.depth);
    });
    return {
      section: article.section,
      slug: article.slug,
      id: article.id,
      // In the order of the language menu.
      languages: LOCALES.filter((l) => article.declared.includes(l.code)).map((l) => l.code),
      defaultLanguage: article.original,
      published: data.published,
      updated: data.updated,
      order: data.order,
      checked: data.checked,
      outdated: data.outdated === true,
      related: data.related ?? [],
      headings: depths.map((depth, index) => ({ depth, anchor: article.anchors[index] })),
      pictures: new Map([...article.files].map(([code, file]) => [code, picturesOf(file)])),
      sources: footnotes.size > 0,
      text: new Map([...article.files].map(([code, file]) => [code, file.parsed.data])),
    };
  });
  const inLanguage = (code) => articles.filter((a) => a.languages.includes(code));
  content = {
    dir,
    articles,
    redirects: Array.isArray(ctx.redirects) ? ctx.redirects : [],
    /** The articles of a section in a language, in the order of its list. */
    list: (section, code) => inLanguage(code).filter((a) => a.section === section).sort(section === 'docs' ? byOrder : byDate),
    latest: (code) => inLanguage(code).filter((a) => a.section !== 'docs').sort(byDate).slice(0, LATEST_SIZE),
    feed: (code) => inLanguage(code).filter((a) => FEED_SECTIONS.includes(a.section)).sort(byDate).slice(0, FEED_SIZE),
  };
}

const sectionPage = (section) => ({ id: `section ${section}`, kind: 'section', section, slug: section, indexable: true });
const articlePage = (article) => ({
  id: `article ${article.id}`,
  kind: 'article',
  section: article.section,
  article,
  slug: article.id,
  indexable: true,
  languages: article.languages,
  defaultLanguage: article.defaultLanguage,
});
/** The content pages a language has: the five lists, and the articles that exist in it. */
function contentPages(locale) {
  if (!content) return [];
  return [...SECTIONS.map(sectionPage), ...content.articles.filter((a) => a.languages.includes(locale.code)).map(articlePage)];
}
/** The languages a page exists in, and the one "x-default" points to. */
const versionsOf = (page) => LOCALES.filter((l) => !page.languages || page.languages.includes(l.code));
const defaultOf = (page) => LOCALES.find((l) => l.code === (page.defaultLanguage ?? 'en')) ?? LOCALES[0];
const coverOf = (article, code) => `/og/${article.section}/${article.slug}.${code}.png`;

/** The files a picture of the registry has on a page: that of the page's language where there is one. */
function pictureOn(locale, { name, languages, animated }) {
  const own = { all: `.${locale.code}`, 'en-zh': CHINESE_PICTURES.includes(locale.code) ? '.zh' : '.en', none: '' }[languages];
  return { src: `/media/${name}${own}.webp`, still: animated ? `/media/${name}${own}.jpg` : null };
}

/** Where an old address leads in a language, or null when the article does not exist in it. */
function redirectTarget(locale, to) {
  const [section, slug] = to.split('/').filter(Boolean);
  if (SECTIONS.includes(section) && slug) {
    const article = content.articles.find((a) => a.section === section && a.slug === slug);
    if (!article || !article.languages.includes(locale.code)) return null;
  }
  return `${locale.prefix ? `/${locale.prefix}` : ''}${to}`;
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
    if (crumbs && page.kind === 'article') {
      const wanted = [`${SITE}${pagePath(locale, PAGES[0])}`, `${SITE}${pagePath(locale, sectionPage(page.section))}`, canonical];
      if (items.map((item) => item.item).join(' ') !== wanted.join(' ')) fail(where, `BreadcrumbList is "${items.map((item) => item.item).join(', ')}", expected home, section, this page`);
    }
  } else if (byType('BreadcrumbList').length) {
    fail(where, 'has a BreadcrumbList, which this page should not have');
  }

  for (const type of new Set(Object.values(ARTICLE_TYPE))) {
    if (byType(type).length && !(page.kind === 'article' && ARTICLE_TYPE[page.section] === type)) fail(where, `has ${type} data, which this page should not have`);
  }
  if (page.kind === 'section') need('CollectionPage');
  else if (byType('CollectionPage').length) fail(where, 'has CollectionPage data, which belongs on the list of a section only');
  if (page.kind === 'article') {
    const type = ARTICLE_TYPE[page.section];
    const node = need(type);
    const text = page.article.text.get(locale.code) ?? {};
    const team = plainTexts(locale.code)('content.team') ?? plainTexts('en')('content.team');
    const cover = `${SITE}${coverOf(page.article, locale.code)}`;
    if (node) {
      for (const field of ['headline', 'description', 'inLanguage', 'datePublished', 'dateModified', 'author', 'publisher', 'mainEntityOfPage', 'image']) {
        if (node[field] === undefined || node[field] === '') fail(where, `${type} has no ${field}`);
      }
      const says = (field, value, wanted) => {
        if (value !== undefined && value !== wanted) fail(where, `${type} ${field} is ${JSON.stringify(value)}, expected ${JSON.stringify(wanted)}`);
      };
      says('headline', node.headline, text.title);
      says('description', node.description, text.description);
      says('inLanguage', node.inLanguage, locale.hreflang);
      says('datePublished', node.datePublished, page.article.published);
      says('dateModified', node.dateModified, page.article.updated);
      if (node.author && (node.author['@type'] !== 'Organization' || node.author.name !== team)) {
        fail(where, `${type} author is not the organization "${team}"`);
      }
      if (node.publisher && node.publisher['@id'] !== publisher?.['@id'] && node.publisher.name !== publisher?.name) fail(where, `${type} publisher is not the publisher of the site`);
      if (node.image && ![].concat(node.image).includes(cover)) fail(where, `${type} image is not ${cover}`);
    }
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

    // An article written for a few languages lists those and no other.
    const versions = versionsOf(page);
    if (alternates.length !== versions.length + 1) {
      fail(where, `lists ${alternates.length} language versions, expected ${versions.length} + 1`);
    }
    for (const other of versions) {
      const expected = `${SITE}${pagePath(other, page)}`;
      const found = alternates.filter((a) => a.hreflang === other.hreflang);
      if (found.length !== 1) fail(where, `lists hreflang="${other.hreflang}" ${found.length} times, expected once`);
      else if (found[0].href !== expected) fail(where, `hreflang="${other.hreflang}" points to "${found[0].href}", expected "${expected}"`);
    }
    const fallback = alternates.filter((a) => a.hreflang === 'x-default');
    const expectedDefault = `${SITE}${pagePath(defaultOf(page), page)}`;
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
  const picture = page.kind === 'article' ? `${SITE}${coverOf(page.article, locale.code)}` : `${SITE}/og.png`;
  if (meta('og:image') && meta('og:image') !== picture) fail(where, `og:image is "${meta('og:image')}", expected "${picture}"`);
  if (page.indexable && meta('og:url') !== canonical) fail(where, `og:url is "${meta('og:url')}", expected "${canonical}"`);

  // Every page names the feed of its language.
  const feed = `${SITE}${locale.prefix ? `/${locale.prefix}` : ''}/feed.xml`;
  const feeds = links.filter((l) => l.rel === 'alternate' && l.type === 'application/atom+xml');
  if (feeds.length !== 1 || feeds[0].href !== feed) fail(where, `does not name the feed of its language once (<link rel="alternate" type="application/atom+xml" href="${feed}">)`);
  else if (!feeds[0].title) fail(where, 'the link to the feed has no title');

  checkStructuredData(where, html, locale, page, canonical);
  checkDemo(where, html, locale, page);
  checkMenus(where, html, locale);
  if (page.kind) checkContentPage(where, loaded, locale, page, { title, description, meta });
  else {
    if (html.includes(ARTICLE_STYLES)) fail(where, 'carries the stylesheet of the articles (src/styles/article.css), which belongs on the content pages only');
    if (page.id === 'home') checkLatest(where, html, locale);
    else if (/\sdata-latest\b/.test(html)) fail(where, 'has the list of the latest articles ([data-latest]), which belongs on the home page only');
  }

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

  if (hasMarker(html)) fail(where, 'contains a marker of src/markdown/plugins.mjs that was not filled in');

  // Nothing from inside a private network belongs on a public page.
  const text = html.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
  // (An article may show one of the example addresses of facts.json.)
  const privateAddress = [...text.matchAll(/\b(10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})\b/g)].find(
    (match) => !exampleAddresses.includes(match[0]),
  );
  if (privateAddress) fail(where, `contains the private network address ${privateAddress[0]}`);

  return true;
}

function checkPages() {
  let count = 0;
  for (const locale of selected) {
    const seen = { title: new Map(), description: new Map() };
    for (const page of [...PAGES, ...contentPages(locale)]) {
      if (checkPage(locale, page, seen)) count += 1;
    }
  }
  count += checkRedirects();

  // Without a list of the articles nobody can say which pages belong.
  if (everything && content) {
    // No page outside the contract, and none forgotten.
    const expected = new Set(LOCALES.flatMap((l) => [...PAGES, ...contentPages(l)].map((p) => fileFor(pagePath(l, p)))));
    for (const redirect of content.redirects) {
      for (const locale of LOCALES) {
        if (redirectTarget(locale, redirect.to)) expected.add(fileFor(`${locale.prefix ? `/${locale.prefix}` : ''}${redirect.from}`));
      }
    }
    const walk = (dir) =>
      readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory() ? walk(join(dir, entry.name)) : [join(dir, entry.name)],
      );
    const built = walk(dist).filter((file) => file.endsWith('.html'));
    for (const file of built) {
      if (!expected.has(file)) fail(rel(file), 'is not one of the pages of the contract');
    }
    if (built.length !== expected.size) {
      fail(rel(dist), `has ${built.length} pages, expected ${expected.size} (18 languages × (6 pages + 5 lists), the articles and the old addresses)`);
    }
  }
  return count;
}

// ------------------------------------------------------------ content pages

/** The header has the menu of the sections, the footer their links and the feed. */
function checkMenus(where, html, locale) {
  const prefix = locale.prefix ? `/${locale.prefix}` : '';
  const part = (open, close) => {
    const from = html.indexOf(open);
    const to = from === -1 ? -1 : html.indexOf(close, from);
    return to === -1 ? null : html.slice(from, to);
  };
  const header = part('<header', '</header>');
  const footer = part('<footer', '</footer>');
  if (!header) fail(where, 'has no <header>');
  if (!footer) fail(where, 'has no <footer>');
  for (const section of SECTIONS) {
    const address = `${prefix}/${section}/`;
    if (header) {
      // Inside a <details>, which opens without a script: the "Resources"
      // menu of wide screens, and the one menu narrow screens have.
      const menus = [...header.matchAll(/<details\b[\s\S]*?<\/details>/g)].map((match) => match[0]);
      const found = menus.filter((menu) => elements(menu, 'a').some((a) => a.href === address)).length;
      if (found < 2) fail(where, `the header has ${found} menu${found === 1 ? "" : "s"} (<details>) with a link to ${address}, expected 2 (wide and narrow screens)`);
    }
    if (footer && !elements(footer, 'a').some((a) => a.href === address)) fail(where, `the footer has no link to ${address}`);
  }
  if (footer && !elements(footer, 'a').some((a) => a.href === `${prefix}/feed.xml`)) fail(where, `the footer has no link to ${prefix}/feed.xml`);
}

/** The items of a list of articles ([data-item]) inside a piece of a page, compared with the articles expected there. */
function checkItems(where, what, html, locale, articles) {
  const pieces = html.split(/(?=<[a-z0-9]+\b[^>]*\sdata-item\b)/i).slice(1);
  if (pieces.length !== articles.length) {
    fail(where, `${what} has ${pieces.length} items ([data-item]), expected ${articles.length}`);
    return;
  }
  articles.forEach((article, index) => {
    const piece = pieces[index];
    const name = `${what}, item ${index + 1}`;
    const address = pagePath(locale, articlePage(article));
    const text = article.text.get(locale.code) ?? {};
    const shown = visible(piece);
    if (!elements(piece, 'a').some((a) => a.href === address)) fail(where, `${name} does not link to ${address} (the order is wrong, or an article is missing)`);
    if (!shown.includes(collapse(String(text.title)))) fail(where, `${name} does not show the title of ${article.id}`);
    if (!shown.includes(collapse(String(text.description)))) fail(where, `${name} does not show the description of ${article.id}`);
    if (!elements(piece, 'time').some((time) => time.datetime === article.published)) fail(where, `${name} has no <time datetime="${article.published}">`);
  });
}

/** The home page lists the newest articles outside the documentation. */
function checkLatest(where, html, locale) {
  const latest = content ? content.latest(locale.code) : [];
  const at = html.search(/<[a-z0-9]+\b[^>]*\sdata-latest\b/i);
  if (latest.length === 0) {
    if (at !== -1 && content) fail(where, 'has a list of the latest articles ([data-latest]), but there is no article to list');
    return;
  }
  if (at === -1) {
    fail(where, 'has no list of the latest articles ([data-latest])');
    return;
  }
  const end = html.indexOf('</section>', at);
  checkItems(where, 'the list of the latest articles', html.slice(at, end === -1 ? undefined : end), locale, latest);
}

/** The pictures of an article (media-contract.md, section 3). `html` is its text, `pictures` what its file in this language names. */
function checkPictures(where, html, locale, pictures, illustration) {
  const figures = [...html.matchAll(/<figure\b([^>]*)>([\s\S]*?)<\/figure>/g)].map((match) => ({ attrs: attributes(match[1]), inner: match[2] }));
  const images = elements(html, 'img').length;
  if (figures.length !== pictures.length || images !== pictures.length) {
    fail(where, `the text has ${figures.length} <figure> and ${images} <img>, expected ${pictures.length} of each`);
    return;
  }
  figures.forEach(({ attrs, inner }, index) => {
    const wanted = pictures[index];
    const { src, still } = pictureOn(locale, wanted);
    const bad = (message) => fail(where, `picture ${index + 1} (${wanted.name}): ${message}`);
    const there = (path) => {
      if (!existsSync(fileFor(path))) bad(`${path} is not in the build`);
    };
    if (attrs['data-picture'] !== wanted.name || attrs['data-kind'] !== wanted.kind) {
      bad(`<figure> says data-picture="${attrs['data-picture']}" data-kind="${attrs['data-kind']}", expected "${wanted.name}" and "${wanted.kind}"`);
    }
    const [img = {}] = elements(inner, 'img');
    if (img.src !== src) bad(`shows ${img.src}, expected ${src} (the file of this language)`);
    there(src);
    const size = pictureSize(fileFor(src));
    if (size) {
      const [width, height] = [size.width, size.height].map((pixels) => String(Math.round(pixels / wanted.scale)));
      if (img.width !== width || img.height !== height) bad(`has the size ${img.width} × ${img.height}, expected ${width} × ${height} (the file is ${size.width} × ${size.height}, its scale ${wanted.scale}); the text would jump when it arrives`);
    }
    if (img.loading !== 'lazy' || img.decoding !== 'async') bad('is not marked loading="lazy" decoding="async"');

    const links = elements(inner, 'a');
    if (links.length !== 1 || links[0].href !== src) bad(`is not inside one link to ${src}`);
    const sources = elements(inner, 'source');
    if (still) {
      if (sources.length !== 1 || sources[0].srcset !== still || sources[0].media !== '(prefers-reduced-motion: reduce)') {
        bad(`has no single <source media="(prefers-reduced-motion: reduce)" srcset="${still}">: the animation would play for readers who asked for less motion`);
      }
      there(still);
    } else if (sources.length) bad('has a <source>, but it is not an animation');

    const [, caption = '', note = null] = inner.match(/<figcaption aria-hidden="true"><span>([\s\S]*?)<\/span>\s*(?:<small>([\s\S]*?)<\/small>)?<\/figcaption>/) ?? [];
    const plain = (text) => collapse(text.replace(/[\u2018\u2019]/g, "'").replace(/[\u201c\u201d]/g, '"'));
    if (!img.alt) bad('has no description');
    else if (visible(caption) !== collapse(img.alt)) bad(`the caption is "${visible(caption)}", expected the description "${img.alt}"`);
    else if (plain(img.alt) !== plain(wanted.alt)) bad(`the description is "${img.alt}", the article has "${wanted.alt}"`);
    if (wanted.kind === 'drawing' && (note === null || visible(note) !== illustration)) bad(`is a drawing, but its caption does not say so (<small>${illustration}</small>)`);
    if (wanted.kind !== 'drawing' && note !== null) bad('is marked as a drawing, but it shows the real window');
  });
}

function checkContentPage(where, loaded, locale, page, { title, description, meta }) {
  const { html } = loaded;
  const [head, rest = ''] = html.split('</head>');
  const body = rest.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
  const all = openingTags(body);
  const having = (name, list = all) => list.filter((el) => name in el.attrs);
  const one = (name, list = all) => {
    const found = having(name, list);
    if (found.length !== 1) fail(where, `has ${found.length} elements with ${name}, expected 1`);
    return found.length === 1 ? found[0] : null;
  };
  const none = (name, why) => {
    if (having(name).length) fail(where, `has an element with ${name}, ${why}`);
  };
  const between = (from, to) => all.filter((el) => el.at > from && el.at < to);
  const main = all.find((el) => el.tag === 'main');
  const mainEnd = body.indexOf('</main>');
  if (!main || mainEnd === -1) {
    fail(where, 'has no <main>');
    return;
  }

  // Their styles are in the head, and no script came with them.
  if (![...head.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/gi)].some((sheet) => sheet[1].includes(ARTICLE_STYLES))) {
    fail(where, 'the styles of the articles (src/styles/article.css) are not in a <style> of the <head>');
  }
  const scripts = (text) => [...text.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)].filter((m) => !/application\/ld\+json/.test(m[1])).map((m) => `${m[1].trim()} ${m[2]}`);
  const plain = loadPage(fileFor(pagePath(locale, PAGES.find((p) => p.id === 'privacy'))));
  if (plain) {
    const known = new Set(scripts(plain.html));
    const own = scripts(html).filter((script) => !known.has(script));
    if (own.length) fail(where, `has ${own.length} script${own.length === 1 ? '' : 's'} that the other pages do not have; content pages add none`);
  }

  const texts = plainTexts(locale.code);
  const english = plainTexts('en');
  const wording = (key) => texts(key) ?? english(key);
  const siteName = wording('meta.siteName');
  const headings = [...body.matchAll(/<h1\b[^>]*>([\s\S]*?)<\/h1>/g)].map((match) => visible(match[1]));
  if (headings.length !== 1) fail(where, `has ${headings.length} <h1>, expected 1`);

  if (page.kind === 'section') {
    const lists = all.filter((el) => 'data-section-list' in el.attrs);
    if (lists.length !== 1 || lists[0].attrs['data-section-list'] !== page.section || lists[0].at < main.at || lists[0].at > mainEnd) {
      fail(where, `has no single [data-section-list="${page.section}"] inside <main>`);
      return;
    }
    checkItems(where, 'the list', body.slice(lists[0].at, mainEnd), locale, content.list(page.section, locale.code));
    none('data-article', 'which belongs on the page of an article');
    return;
  }

  const { article } = page;
  const text = article.text.get(locale.code) ?? {};
  const wantedTitle = collapse(String(text.title));
  if (headings.length === 1 && headings[0] !== wantedTitle) fail(where, `<h1> is "${headings[0]}", expected the title "${wantedTitle}"`);
  if (title && !title.startsWith(wantedTitle)) fail(where, `<title> is "${title}", expected it to start with the title of the article`);
  if (title && siteName && !title.endsWith(siteName)) fail(where, `<title> is "${title}", expected it to end with "${siteName}"`);
  if (description && description !== collapse(String(text.description))) fail(where, 'the description is not the description of the article');

  // Page information (contract, section 5).
  const says = (name, wanted) => {
    if (meta(name) !== wanted) fail(where, `${name} is "${meta(name)}", expected "${wanted}"`);
  };
  says('og:type', 'article');
  says('og:title', wantedTitle);
  says('og:description', collapse(String(text.description)));
  says('og:image:alt', collapse(String(text.coverAlt)));
  says('twitter:card', 'summary_large_image');
  says('article:published_time', `${article.published}T00:00:00Z`);
  says('article:modified_time', `${article.updated}T00:00:00Z`);

  // The marks of the page (contract, section 4).
  const root = all.filter((el) => el.tag === 'article' && 'data-article' in el.attrs);
  const rootEnd = body.indexOf('</article>');
  if (root.length !== 1 || rootEnd === -1 || root[0].at < main.at) {
    fail(where, `has ${root.length} <article data-article>, expected 1 inside <main>`);
    return;
  }
  if (root[0].attrs['data-section'] !== article.section || root[0].attrs['data-slug'] !== article.slug) {
    fail(where, `<article> says data-section="${root[0].attrs['data-section']}" data-slug="${root[0].attrs['data-slug']}", expected "${article.section}" and "${article.slug}"`);
  }
  none('data-section-list', 'which belongs on the list of a section');
  const inside = between(root[0].at, rootEnd);

  const info = one('data-article-meta', inside);
  if (info) {
    const next = inside.find((el) => el.at > info.at && 'data-article-body' in el.attrs)?.at ?? rootEnd;
    const fields = between(info.at, next);
    if (having('data-author', fields).length !== 1) fail(where, '[data-article-meta] has no single [data-author]');
    else {
      const author = having('data-author', fields)[0];
      const team = wording('content.team');
      if (visible(body.slice(author.end, body.indexOf('<', author.end))) !== team) fail(where, `[data-author] is not the text content.team ("${team}")`);
    }
    for (const [mark, day] of [['data-published', article.published], ['data-updated', article.updated]]) {
      const times = having(mark, fields).filter((el) => el.tag === 'time');
      if (times.length !== 1 || times[0].attrs.datetime !== day) fail(where, `[data-article-meta] has no single <time ${mark} datetime="${day}">`);
    }
  }

  const content2 = one('data-article-body', inside);
  if (!content2) return;
  const first = inside.find((el) => el.at > content2.at);
  if (['docs', 'guides'].includes(article.section) && first?.tag !== 'p') {
    fail(where, `[data-article-body] starts with <${first?.tag}>, expected the paragraph that answers the title`);
  }
  // Every heading has the anchor of the original, in every language.
  const written = between(content2.at, rootEnd).filter((el) => /^h[2-6]$/.test(el.tag) && el.attrs.id && el.attrs.id !== 'footnote-label' && !('data-toc-title' in el.attrs));
  const bodyEnd = inside.find((el) => el.at > content2.at && ('data-sources' in el.attrs || 'data-related' in el.attrs || 'data-article-cta' in el.attrs))?.at ?? rootEnd;
  const anchors = written.filter((el) => el.at < bodyEnd).map((el) => `${el.tag}#${el.attrs.id}`);
  const wantedAnchors = article.headings.map((heading) => `h${heading.depth}#${heading.anchor}`);
  if (anchors.join(' ') !== wantedAnchors.join(' ')) fail(where, `the headings are "${anchors.join(', ')}", expected "${wantedAnchors.join(', ')}" (the anchors of the original)`);

  const chapters = article.headings.filter((heading) => heading.depth === 2);
  const toc = having('data-toc', inside);
  if (chapters.length >= 2) {
    if (toc.length !== 1 || toc[0].tag !== 'nav') fail(where, `has ${toc.length} <nav data-toc>, expected 1 (the article has ${chapters.length} second-level headings)`);
    else {
      const tocEnd = body.indexOf('</nav>', toc[0].at);
      const listed = between(toc[0].at, tocEnd).filter((el) => el.tag === 'a').map((el) => el.attrs.href);
      const wanted = chapters.map((heading) => `#${heading.anchor}`);
      if (listed.join(' ') !== wanted.join(' ')) fail(where, `<nav data-toc> links to "${listed.join(', ')}", expected "${wanted.join(', ')}"`);
    }
  } else if (toc.length) fail(where, 'has a <nav data-toc>, but the article has fewer than 2 second-level headings');

  if (article.section === 'compare') {
    const checked = one('data-checked', inside);
    if (checked) {
      const time = inside.find((el) => el.at > checked.at && el.tag === 'time');
      if (!time || time.at > content2.at || time.attrs.datetime !== article.checked) fail(where, `[data-checked] has no <time datetime="${article.checked}">`);
    }
  } else none('data-checked', 'which belongs on a comparison only');
  if (article.outdated) one('data-outdated', inside);
  else none('data-outdated', 'but the article is not marked outdated');

  const sources = having('data-sources', inside);
  if (article.sources && sources.length !== 1) fail(where, `has ${sources.length} lists of sources ([data-sources]), expected 1`);
  if (!article.sources && sources.length) fail(where, 'has a list of sources ([data-sources]), but the article has no footnotes');
  const textEnd = inside.find((el) => el.at > content2.at && ('data-related' in el.attrs || 'data-article-cta' in el.attrs))?.at ?? rootEnd;
  for (const link of between(content2.at, textEnd).filter((el) => el.tag === 'a' && /^https:\/\//.test(el.attrs.href ?? '') && !el.attrs.href.startsWith(`${SITE}/`))) {
    const relation = (link.attrs.rel ?? '').split(/\s+/);
    if (!relation.includes('noopener')) fail(where, `the link to ${link.attrs.href} has no rel="noopener"`);
    if (relation.includes('nofollow')) fail(where, `the link to ${link.attrs.href} is marked nofollow; a source is a reference`);
  }

  checkPictures(where, body.slice(content2.at, textEnd), locale, article.pictures.get(locale.code) ?? [], wording('content.article.illustration'));

  // Neighbours in the documentation.
  const list = content.list(article.section, locale.code);
  const position = list.indexOf(article);
  for (const [mark, neighbour] of [['data-prev', list[position - 1]], ['data-next', list[position + 1]]]) {
    const found = having(mark, inside);
    if (article.section !== 'docs' || !neighbour) {
      if (found.length) fail(where, `has a[${mark}], but there is no such page in the documentation`);
    } else if (found.length !== 1 || found[0].tag !== 'a' || found[0].attrs.href !== pagePath(locale, articlePage(neighbour))) {
      fail(where, `has no single a[${mark}] to ${pagePath(locale, articlePage(neighbour))}`);
    }
  }

  // What to read next: the named ones, or else the neighbours in the section.
  const named = article.related.map((id) => content.articles.find((a) => a.id === id && a.languages.includes(locale.code))).filter((a) => a && a !== article);
  const wantedRelated = article.related.length ? named.slice(0, RELATED_SIZE) : null;
  const relatedCount = wantedRelated ? wantedRelated.length : Math.min(RELATED_SIZE, list.length - 1);
  const related = having('data-related', inside);
  if (relatedCount === 0) {
    if (related.length) fail(where, 'has [data-related], but there is nothing to list in it');
  } else if (related.length !== 1) fail(where, `has ${related.length} [data-related], expected 1`);
  else {
    const end = inside.find((el) => el.at > related[0].at && 'data-article-cta' in el.attrs)?.at ?? rootEnd;
    const links = between(related[0].at, end).filter((el) => el.tag === 'a').map((el) => el.attrs.href);
    if (wantedRelated) {
      const wanted = wantedRelated.map((a) => pagePath(locale, articlePage(a)));
      if (links.join(' ') !== wanted.join(' ')) fail(where, `[data-related] links to "${links.join(', ')}", expected "${wanted.join(', ')}"`);
    } else {
      const neighbours = new Set(list.filter((a) => a !== article).map((a) => pagePath(locale, articlePage(a))));
      if (links.length !== relatedCount || new Set(links).size !== links.length || links.some((link) => !neighbours.has(link))) {
        fail(where, `[data-related] links to "${links.join(', ')}", expected ${relatedCount} other article${relatedCount === 1 ? '' : 's'} of the section`);
      }
    }
  }

  const cta = one('data-article-cta', inside);
  const download = pagePath(locale, PAGES.find((p) => p.id === 'download'));
  if (cta && (cta.tag !== 'a' || cta.attrs.href !== download)) fail(where, `a[data-article-cta] leads to "${cta.attrs.href}", expected "${download}"`);
  const feedback = one('data-feedback', inside);
  if (feedback && (feedback.tag !== 'a' || !/^https:\/\//.test(feedback.attrs.href ?? ''))) fail(where, 'a[data-feedback] is not a link to the place for corrections');

  // The sharing picture, drawn by scripts/og.mjs.
  const cover = fileFor(coverOf(article, locale.code));
  if (!existsSync(cover)) fail(where, `its sharing picture ${rel(cover)} does not exist (run node website/scripts/sync-media.mjs, then build)`);
  else {
    const bytes = readFileSync(cover);
    const isPng = bytes.subarray(1, 4).toString('latin1') === 'PNG';
    const width = isPng ? bytes.readUInt32BE(16) : 0;
    const height = isPng ? bytes.readUInt32BE(20) : 0;
    if (width !== COVER.width || height !== COVER.height) fail(rel(cover), `is ${width} × ${height}, expected ${COVER.width} × ${COVER.height}`);
    if (bytes.length > COVER.bytes) fail(rel(cover), `is ${bytes.length} bytes; a sharing picture may be ${COVER.bytes / 1024} kB at most`);
  }
}

/** A page at every old address, in every language the new one exists in. */
function checkRedirects() {
  if (!content) return 0;
  let count = 0;
  for (const redirect of content.redirects) {
    for (const locale of selected) {
      const to = redirectTarget(locale, redirect.to);
      if (!to) continue;
      const from = `${locale.prefix ? `/${locale.prefix}` : ''}${redirect.from}`;
      const file = fileFor(from);
      const where = rel(file);
      const loaded = loadPage(file);
      if (!loaded) {
        fail(where, `the page at the old address ${from} is missing (redirects.json)`);
        continue;
      }
      count += 1;
      const { html } = loaded;
      const root = elements(html, 'html')[0] ?? {};
      if (root.lang !== locale.hreflang || root.dir !== locale.dir) fail(where, `<html> says lang="${root.lang}" dir="${root.dir}", expected "${locale.hreflang}" and "${locale.dir}"`);
      if (!/<title>\s*\S[\s\S]*?<\/title>/.test(html)) fail(where, 'has no <title>');
      const refresh = elements(html, 'meta').find((m) => (m['http-equiv'] ?? '').toLowerCase() === 'refresh');
      if (!refresh || refresh.content.replace(/\s+/g, '') !== `0;url=${to}`) fail(where, `has no <meta http-equiv="refresh" content="0; url=${to}">`);
      const canonicals = elements(html, 'link').filter((l) => l.rel === 'canonical');
      if (canonicals.length !== 1 || canonicals[0].href !== `${SITE}${to}`) fail(where, `its canonical address is not the new one, ${SITE}${to}`);
      if (!/<main\b[^>]*\sdata-redirect\b/.test(html)) fail(where, 'has no <main data-redirect>');
      // For a browser that does not follow the refresh.
      if (!elements(html.split('</head>')[1] ?? '', 'a').some((a) => a.href === to)) fail(where, `has no link to ${to} in its text`);
      if (/<script\b/.test(html)) fail(where, 'has a script; the page at an old address needs none');
      if (!existsSync(fileFor(to))) fail(where, `leads to ${to}, which was not built`);
      for (const anchor of elements(html, 'a')) if (anchor.href) checkLink(where, anchor.href, loaded);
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
  // An article carries the day on its author's wall, which may be ahead of UTC.
  const today = [new Date().toISOString().slice(0, 10), localDay()].sort().at(-1);

  const indexable = PAGES.filter((page) => page.indexable);
  let listed = 0;
  for (const locale of selected) {
    for (const page of [...indexable, ...contentPages(locale)]) {
      listed += 1;
      const versions = versionsOf(page);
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
      // An article says when it changed; the list of a section changed with its newest article.
      const changed =
        page.kind === 'article'
          ? page.article.updated
          : page.kind === 'section'
            ? content.list(page.section, locale.code).reduce((newest, a) => (a.updated > newest ? a.updated : newest), '')
            : '';
      if (changed && entry.lastmod !== changed) fail(where, `${loc} has the lastmod ${entry.lastmod}, expected ${changed}`);
      if (entry.links.length !== versions.length + 1) {
        fail(where, `${loc} lists ${entry.links.length} language versions, expected ${versions.length} + 1`);
      }
      for (const other of versions) {
        const expected = `${SITE}${pagePath(other, page)}`;
        if (!entry.links.some((l) => l.hreflang === other.hreflang && l.href === expected)) {
          fail(where, `${loc} does not list hreflang="${other.hreflang}" as ${expected}`);
        }
      }
      if (!entry.links.some((l) => l.hreflang === 'x-default' && l.href === `${SITE}${pagePath(defaultOf(page), page)}`)) {
        fail(where, `${loc} has no correct x-default`);
      }
    }
  }
  // The pages at old addresses are not listed.
  for (const redirect of content?.redirects ?? []) {
    for (const locale of LOCALES) {
      const loc = `${SITE}${locale.prefix ? `/${locale.prefix}` : ''}${redirect.from}`;
      if (byLoc.has(loc)) fail(where, `lists ${loc}, which is an old address`);
    }
  }

  if (everything && content) {
    const expected = listed;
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
  // Every article, in English: title, address, description.
  for (const article of content?.articles ?? []) {
    const texts = article.text.get('en');
    if (!texts) continue;
    const line = `- [${collapse(String(texts.title))}](${SITE}${pagePath(english, articlePage(article))}): ${collapse(String(texts.description))}`;
    if (!lines.includes(line)) fail(where, `does not list ${article.id} as "${line.slice(0, 80)}…"`);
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

/** True when the tags of an XML text open and close in order. A reader is not needed for more: the feed has no DTD and no CDATA. */
function wellFormed(xml) {
  const stack = [];
  const text = xml.replace(/^<\?xml[^>]*\?>\s*/, '');
  if (/<!|<\?/.test(text)) return false;
  for (const match of text.matchAll(/<(\/?)([A-Za-z][\w:.-]*)((?:\s+[\w:.-]+="[^"<]*")*)\s*(\/?)>|<|&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[0-9a-fA-F]+);)/g)) {
    if (match[2] === undefined) return false; // a "<" that starts no tag, or a bare "&"
    if (match[4]) continue;
    if (!match[1]) stack.push(match[2]);
    else if (stack.pop() !== match[2]) return false;
  }
  return stack.length === 0;
}

/** The feed of every language: Atom 1.0 with the newest posts and release notes. */
function checkFeeds() {
  const stamp = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;
  for (const locale of selected) {
    const prefix = locale.prefix ? `/${locale.prefix}` : '';
    const file = fileFor(`${prefix}/feed.xml`);
    const where = rel(file);
    if (!existsSync(file)) {
      fail(where, 'is missing');
      continue;
    }
    const xml = readFileSync(file, 'utf8');
    if (!wellFormed(xml)) {
      fail(where, 'is not well-formed XML');
      continue;
    }
    const root = xml.match(/<feed\b([^>]*)>/);
    if (!root || attributes(root[1]).xmlns !== 'http://www.w3.org/2005/Atom') {
      fail(where, 'is not an Atom feed (<feed xmlns="http://www.w3.org/2005/Atom">)');
      continue;
    }
    if (attributes(root[1])['xml:lang'] !== locale.hreflang) fail(where, `says xml:lang="${attributes(root[1])['xml:lang']}", expected "${locale.hreflang}"`);
    const [top, ...entries] = xml.split(/<entry>/);
    const field = (block, name) => {
      const found = block.match(new RegExp(`<${name}>([^<]*)</${name}>`));
      return found ? decode(found[1]) : undefined;
    };
    const linksOf = (block) => [...block.matchAll(/<link\b([^>]*)\/>/g)].map((m) => attributes(m[1]));
    const self = `${SITE}${prefix}/feed.xml`;
    const texts = plainTexts(locale.code);
    const title = texts('content.feed.title') ?? plainTexts('en')('content.feed.title');
    if (field(top, 'title') !== title) fail(where, 'its <title> is not the text content.feed.title');
    if (field(top, 'id') !== self) fail(where, `its <id> is "${field(top, 'id')}", expected "${self}"`);
    if (!stamp.test(field(top, 'updated') ?? '')) fail(where, 'has no valid <updated>');
    if (!linksOf(top).some((l) => l.rel === 'self' && l.href === self)) fail(where, `has no <link rel="self" href="${self}">`);
    const blog = `${SITE}${pagePath(locale, sectionPage('blog'))}`;
    if (!linksOf(top).some((l) => l.rel === 'alternate' && l.href === blog)) fail(where, `has no <link rel="alternate" href="${blog}">`);

    if (!content) continue;
    const wanted = content.feed(locale.code);
    if (entries.length !== wanted.length) {
      fail(where, `has ${entries.length} entries, expected ${wanted.length} (the newest ${FEED_SIZE} of ${FEED_SECTIONS.join(' and ')})`);
      continue;
    }
    const newest = wanted.reduce((day, a) => (a.updated > day ? a.updated : day), '');
    if (newest && field(top, 'updated') !== `${newest}T00:00:00Z`) fail(where, `its <updated> is ${field(top, 'updated')}, expected the newest entry's, ${newest}T00:00:00Z`);
    wanted.forEach((article, index) => {
      const block = entries[index];
      const name = `entry ${index + 1}`;
      const address = `${SITE}${pagePath(locale, articlePage(article))}`;
      const text = article.text.get(locale.code) ?? {};
      if (field(block, 'id') !== address) {
        fail(where, `${name} has the <id> "${field(block, 'id')}", expected "${address}" (the order is wrong, or an article is missing)`);
        return;
      }
      if (!linksOf(block).some((l) => l.href === address)) fail(where, `${name} has no <link> to ${address}`);
      if (field(block, 'title') !== collapse(String(text.title))) fail(where, `${name} does not have the title of ${article.id}`);
      if (field(block, 'summary') !== collapse(String(text.description))) fail(where, `${name} does not have the description of ${article.id} as its <summary>`);
      if (field(block, 'published') !== `${article.published}T00:00:00Z`) fail(where, `${name} has the <published> ${field(block, 'published')}, expected ${article.published}T00:00:00Z`);
      if (field(block, 'updated') !== `${article.updated}T00:00:00Z`) fail(where, `${name} has the <updated> ${field(block, 'updated')}, expected ${article.updated}T00:00:00Z`);
      if (!/<author>\s*<name>[^<]+<\/name>/.test(block)) fail(where, `${name} has no <author>`);
    });
  }
}

/** dist/og holds the sharing pictures of the articles and nothing else. */
function checkCovers() {
  const dir = join(dist, 'og');
  if (!existsSync(dir)) return;
  const wanted = content ? new Set(content.articles.flatMap((a) => a.languages.map((code) => fileFor(coverOf(a, code))))) : null;
  const walk = (at) => readdirSync(at, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? walk(join(at, entry.name)) : [join(at, entry.name)]));
  for (const file of walk(dir)) {
    // Whatever is in public/og is published: a list, a note or a half-written
    // file has no business there.
    const isPng = file.endsWith('.png') && readFileSync(file).subarray(1, 4).toString('latin1') === 'PNG';
    if (!isPng) fail(rel(file), 'is not a PNG picture; dist/og holds the sharing pictures of the articles only (node website/scripts/og.mjs cleans public/og)');
    else if (wanted && everything && !wanted.has(file)) fail(rel(file), 'is a sharing picture of no article (node website/scripts/og.mjs removes it)');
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

checkSources();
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
  checkFeeds();
  checkCovers();
  checkAssets();
  for (const name of ['sitemap.xml', 'llms.txt', ...selected.map((l) => join(l.prefix, 'feed.xml'))]) {
    const file = join(dist, name);
    if (existsSync(file) && hasMarker(readFileSync(file, 'utf8'))) fail(rel(file), 'contains a marker of src/markdown/plugins.mjs that was not filled in');
  }
}
checkStyles();

if (contentErrors) {
  // Listed above, one "content-check:" line each. What the build should
  // contain is not known while the articles are wrong, so the content pages
  // were not looked at.
  fail(rel(contentDir(website)), `the articles have ${contentErrors} error${contentErrors === 1 ? '' : 's'} (the "content-check:" lines above); the content pages of the build were not checked`);
}
if (problems.length) {
  for (const { where, message } of problems) console.log(`  ✗ ${where}: ${message}`);
  const places = new Set(problems.map((p) => p.where.split(' › ')[0].split(':')[0]));
  console.log(`check: FAILED, ${problems.length} problem${problems.length === 1 ? '' : 's'} in ${places.size} file${places.size === 1 ? '' : 's'}`);
  process.exit(1);
}

const articleCount = content.articles.length;
console.log(
  `check: OK. ${selected.length} language${selected.length === 1 ? '' : 's'}, ${keys} text keys each, ${pages} pages, ${linkCount} links and pictures, ${articleCount} article${articleCount === 1 ? '' : 's'}`,
);
