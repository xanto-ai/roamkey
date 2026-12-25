#!/usr/bin/env node
// The publishing check: reads the articles and data files in website/content
// (or the directory named by ROAMKEY_CONTENT_DIR) and applies the rules of
// specs/010-content-publishing/contracts/content-contract.md, section 7, and
// of specs/014-article-media/contracts/media-contract.md, section 4 (K13).
//
//   node website/scripts/content-check.mjs          print every problem
//   node website/scripts/content-check.mjs --json   the same as JSON
//
// One line per problem:
//
//   content-check: <rule> <file>[:<line>] <what is wrong>
//
// Rules K01 to K13 are errors: with one of them the script ends with status 1
// and nothing may be published. W01 and W02 are hints and do not stop
// anything. scripts/check.mjs runs this check before it looks at the build, so
// scripts/deploy.sh cannot get past it.
//
// Nothing is changed and no secret is read. Markdown is parsed with the
// parser Astro itself renders the articles with (it is found through the
// `astro` package; no package is added for it), so the check sees the same
// blocks, links and headings as the build. The front matter is read with
// `yaml`.
//
// Every rule is a function of its own (`rules`, and the named exports below),
// so tests/content-check.test.mjs can run them one at a time.

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parse as parseYaml } from 'yaml';
import { LANGUAGE_CODES, SECTIONS, contentDir, mediaRegistry } from '../src/data/content-dir.mjs';
import { FOOTNOTE_HEADING_ID, MARKDOWN_FEATURES, anchorsFor, hasMarker, linkKind } from '../src/markdown/plugins.mjs';

const here = dirname(fileURLToPath(import.meta.url));
export const website = resolve(here, '..');
export const repo = resolve(website, '..');

// ------------------------------------------------------------ the contract

const SLUG = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const DAY = /^\d{4}-\d{2}-\d{2}$/;
const VERSION = /^\d+\.\d+\.\d+$/;

/** Fields of the front matter: where each is required, and whether a translation translates it. */
const FIELDS = {
  title: { required: SECTIONS, translated: true },
  description: { required: SECTIONS, translated: true },
  author: { required: SECTIONS },
  published: { required: SECTIONS },
  updated: { required: SECTIONS },
  coverAlt: { required: SECTIONS, translated: true },
  product: { required: ['docs', 'guides', 'changelog'] },
  order: { required: ['docs'], only: ['docs'] },
  guide: { required: ['docs'], only: ['docs'] },
  checked: { required: [], only: ['compare'] },
  outdated: { required: [] },
  related: { required: [] },
  languages: { required: [] },
  topic: { required: [] },
};

// Length limits, in columns: a character of a wide script (Chinese, Japanese,
// Korean) counts as two, so one limit fits every language. The original keeps
// to the contract's numbers; a translation gets some room, because the same
// sentence is longer in German or Russian than in English.
const LIMITS = {
  original: { title: 70, descriptionMin: 50, descriptionMax: 160 },
  translation: { title: 90, descriptionMin: 40, descriptionMax: 200 },
};

/** Pages that exist without an article (site-contract.md, section 2). */
const FIXED_PAGES = new Set(['/', '/download/', '/facts/', '/faq/', '/privacy/']);

const LEAD_SECTIONS = ['docs', 'guides'];
const LEAD_WORDS = 60;
const LEAD_HAN = 120;
const CHINESE = ['zh-hans', 'zh-hant'];

/** Share of an article's five-word runs found in another one that counts as a copy (research.md, R8). */
export const DUPLICATE_SHARE = 0.4;
const SHINGLE = 5;
/** Shorter texts are not compared: a handful of runs says nothing. */
const SHINGLE_MIN = 20;

const REVIEW_DAYS = 90;
const NOT_VERIFIED = /\bNot verified\b/;

/** An article with more words than this needs two pictures, in different sections (media-contract.md, section 4). */
const PICTURE_WORDS = 1000;
/** The first picture comes within this share of the text. */
const FIRST_PICTURE = 1 / 3;
/** Bytes a file may have: a still window, and an animation. */
const PICTURE_BYTES = { still: 120 * 1024, animated: 1_400_000 };
/** Which files a picture has, by its "languages" in media.json: the part of the file name after the picture's. */
const PICTURE_SETS = { all: LANGUAGE_CODES.map((code) => `.${code}`), 'en-zh': ['.en', '.zh'], none: [''] };

// ----------------------------------------------------------------- Markdown

async function loadParser() {
  const from = (file, id) => createRequire(file).resolve(id);
  try {
    const astro = from(join(website, 'package.json'), 'astro/package.json');
    const processor = from(astro, '@astrojs/markdown-satteri');
    return await import(pathToFileURL(from(processor, 'satteri')).href);
  } catch (error) {
    throw new Error(`content-check: cannot load Astro's Markdown parser; run "pnpm --dir website install" (${error.message})`);
  }
}
const markdown = await loadParser();

const straight = (text) => text.replace(/[\u2018\u2019]/g, "'").replace(/[\u201c\u201d]/g, '"');

/** The words of a node as a reader sees them (code included), quotes straightened. */
export function textOf(node) {
  if (node.type === 'text' || node.type === 'inlineCode' || node.type === 'code') return straight(node.value ?? '');
  if (node.type === 'image') return straight(node.alt ?? '');
  if (node.type === 'break') return ' ';
  if (!node.children) return '';
  const glue = node.type === 'tableRow' ? ' | ' : node.type === 'tableCell' || node.type === 'paragraph' || node.type === 'heading' ? '' : '\n';
  return node.children.map(textOf).join(glue);
}

function walk(node, visit, parents = []) {
  visit(node, parents);
  for (const child of node.children ?? []) walk(child, visit, [...parents, node]);
}

const lineOf = (node) => node?.position?.start?.line;

/**
 * Splits a file into front matter and text and parses both.
 * `data` is null (with `dataError`) when the front matter is missing or is
 * not a YAML mapping. Line numbers are those of the file.
 */
export function parseArticle(text) {
  const tree = markdown.markdownToMdast(text, { features: MARKDOWN_FEATURES });
  const first = tree.children[0];
  const front = first?.type === 'yaml' ? first : null;
  const blocks = tree.children.filter((node) => node.type !== 'yaml' && node.type !== 'toml');
  let data = null;
  let dataError = null;
  if (!front) dataError = 'has no front matter (a block between two "---" lines at the top)';
  else {
    try {
      data = parseYaml(front.value);
      if (!data || typeof data !== 'object' || Array.isArray(data)) {
        data = null;
        dataError = 'front matter is not a list of "field: value" lines';
      }
    } catch (error) {
      dataError = `front matter does not parse: ${error.message.split('\n')[0]}`;
    }
  }
  const frontLines = front ? front.value.split('\n') : [];
  const fieldLine = (name) => {
    const at = frontLines.findIndex((line) => line.startsWith(`${name}:`));
    return at === -1 ? 1 : at + 2;
  };

  const definitions = new Map();
  const footnotes = new Map();
  walk(tree, (node) => {
    if (node.type === 'definition' && !definitions.has(node.identifier)) definitions.set(node.identifier, node.url);
    if (node.type === 'footnoteDefinition' && !footnotes.has(node.identifier)) footnotes.set(node.identifier, node);
  });

  return { text, tree, blocks, data, dataError, fieldLine, definitions, footnotes };
}

/** The text of a file without its front matter. */
export function bodyOf(text) {
  return text.replace(/^\uFEFF?---\r?\n[\s\S]*?\r?\n---[ \t]*(?:\r?\n|$)/, '');
}

/** The heading texts of an article as the build's renderer reads them, in order. */
export function headingTexts(text) {
  const tree = markdown.markdownToHast(bodyOf(text), { features: MARKDOWN_FEATURES });
  const out = [];
  const content = (node) => (node.type === 'text' ? node.value : (node.children ?? []).map(content).join(''));
  walk(tree, (node) => {
    if (node.type === 'element' && /^h[1-6]$/.test(node.tagName) && node.properties?.id !== FOOTNOTE_HEADING_ID) out.push(content(node));
  });
  return out;
}

/** Links, pictures, footnote references and inline code below a node. */
function inlines(root, parsed, { nested = true } = {}) {
  const out = { links: [], images: [], refs: [], codes: [], blocks: [] };
  const visit = (node, top) => {
    if (!nested && !top && node.type === 'list') return;
    if (node.type === 'link') out.links.push({ url: node.url, line: lineOf(node) });
    else if (node.type === 'linkReference') out.links.push({ url: parsed.definitions.get(node.identifier) ?? '', line: lineOf(node) });
    else if (node.type === 'image') out.images.push({ url: node.url, alt: node.alt ?? '', line: lineOf(node) });
    else if (node.type === 'imageReference') out.images.push({ url: parsed.definitions.get(node.identifier) ?? '', alt: node.alt ?? '', line: lineOf(node) });
    else if (node.type === 'footnoteReference') out.refs.push({ id: node.identifier, line: lineOf(node) });
    else if (node.type === 'inlineCode') out.codes.push(node.value);
    else if (node.type === 'code') out.blocks.push(`${node.lang ?? ''}\n${node.value}`);
    for (const child of node.children ?? []) visit(child, false);
  };
  visit(root, true);
  return out;
}

/**
 * The units the wording and fact rules read one at a time: a paragraph, a
 * heading, a list item (without the lists nested in it), a table row, a code
 * block, a footnote.
 */
export function unitsOf(parsed) {
  const units = [];
  const add = (kind, node, extra = {}) => {
    const own = kind === 'item' ? { ...node, children: node.children.filter((child) => child.type !== 'list') } : node;
    const found = inlines(own, parsed);
    units.push({
      kind,
      node,
      line: lineOf(node) ?? 1,
      text: textOf(own),
      refs: found.refs,
      sourced: found.refs.length > 0 || found.links.some((link) => linkKind(link.url) === 'outside'),
      ...extra,
    });
  };
  const visit = (node, inFootnote) => {
    switch (node.type) {
      case 'paragraph':
        if (!inFootnote) add('paragraph', node);
        break;
      case 'heading':
        add('heading', node);
        break;
      case 'code':
        add('code', node);
        break;
      case 'list':
        for (const item of node.children) {
          if (!inFootnote) add('item', item);
          for (const child of item.children) if (child.type !== 'paragraph') visit(child, inFootnote);
        }
        break;
      case 'table':
        node.children.forEach((row, index) => add('row', row, { header: index === 0 }));
        break;
      case 'footnoteDefinition':
        add('footnote', node);
        for (const child of node.children) visit(child, true);
        break;
      default:
        for (const child of node.children ?? []) visit(child, inFootnote);
    }
  };
  for (const block of parsed.blocks) visit(block, false);
  return units;
}

// ------------------------------------------------------------------ loading

function readJson(file, fallback, problems) {
  if (!existsSync(file)) return fallback;
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch (error) {
    problems.push({ file, message: `is not valid JSON: ${error.message}` });
    return fallback;
  }
}

/** The private-data patterns of this clone: `git config --get-all publish.forbidden`. */
export function forbiddenPatterns(cwd = repo) {
  try {
    const out = execFileSync('git', ['config', '--get-all', 'publish.forbidden'], { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    return out.split('\n').map((line) => line.trim()).filter(Boolean);
  } catch {
    return []; // not configured, or not a git clone: the rule has nothing to add
  }
}

/** The original of a picture file of the articles, which sync-media copies to public/media; null when there is none. */
export function mediaSource(name) {
  const places = [join(website, 'media', 'windows', name), join(repo, 'docs', 'assets', 'tour', name)];
  return places.find((place) => existsSync(place) && statSync(place).isFile()) ?? null;
}

/** True when a `/media/…` address names a picture the site has (or will have after sync-media). */
export function mediaExists(url) {
  const name = decodeURIComponent(url.slice('/media/'.length));
  if (!name || name.includes('..')) return false;
  if (mediaSource(name)) return true;
  const places = [join(website, 'public', 'media', name)];
  if (name === 'roamkey-512.png') places.push(join(repo, 'assets', 'icons', 'png', name));
  if (name.startsWith('wallpapers/')) places.push(join(repo, 'docs', 'tour', name));
  return places.some((place) => existsSync(place) && statSync(place).isFile());
}

/**
 * The calendar day on this machine, YYYY-MM-DD. The day an author writes into
 * "published" is the one on the wall, which is ahead of UTC in half the world.
 */
export function localDay(now = new Date()) {
  const two = (n) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

/** sha256 of an article over all its language files; the `updated` line does not count. */
export function articleHash(article) {
  const hash = createHash('sha256');
  for (const code of [...article.files.keys()].sort()) {
    hash.update(`${code}\n${article.files.get(code).text.replace(/^updated:.*\r?\n/m, '')}\n`);
  }
  return hash.digest('hex');
}

/**
 * Reads a content directory: every article with every file found in its
 * directory, and the data files. Nothing is judged here.
 *
 * Options (all optional; the defaults are what the command line uses):
 *   release     { version }, default src/data/release.json
 *   today       YYYY-MM-DD, default the current day on this machine
 *   forbidden   regular expressions (as text) for private data
 *   mediaExists (url) => boolean
 *   mediaSource (file name) => the path of the original of a picture, or null
 */
export function loadContent(dir, options = {}) {
  const broken = [];
  const articles = [];
  const strays = [];
  for (const section of SECTIONS) {
    const base = join(dir, section);
    if (!existsSync(base)) continue;
    for (const entry of readdirSync(base, { withFileTypes: true })) {
      if (entry.name.startsWith('.')) continue;
      if (!entry.isDirectory()) {
        strays.push(join(base, entry.name));
        continue;
      }
      const folder = join(base, entry.name);
      const files = new Map();
      const extra = [];
      for (const file of readdirSync(folder, { withFileTypes: true })) {
        if (file.name.startsWith('.')) continue;
        const code = file.name.endsWith('.md') ? file.name.slice(0, -3) : null;
        if (file.isFile() && code && LANGUAGE_CODES.includes(code)) {
          const path = join(folder, file.name);
          const text = readFileSync(path, 'utf8');
          files.set(code, { code, path, text, parsed: parseArticle(text) });
        } else extra.push(join(folder, file.name));
      }
      // The languages an article is for, as its files say (the original first).
      const stated = [...files.values()].map((f) => f.parsed.data?.languages).find((list) => Array.isArray(list) && list.length);
      const declared = stated ? stated.filter((code) => typeof code === 'string') : LANGUAGE_CODES;
      const original = stated ? declared[0] : 'en';
      articles.push({ section, slug: entry.name, id: `${section}/${entry.name}`, dir: folder, files, extra, declared, original, limited: Boolean(stated) });
    }
  }
  for (const article of articles) {
    const source = article.files.get(article.original);
    article.anchors = source ? anchorsFor(headingTexts(source.text)) : [];
  }

  const facts = readJson(join(dir, 'facts.json'), null, broken);
  const media = { file: mediaRegistry(dir, website), broken: [] };
  media.data = readJson(media.file, null, media.broken);
  return {
    dir,
    articles,
    strays,
    broken,
    products: readJson(join(dir, 'products.json'), null, broken),
    facts,
    redirects: readJson(join(dir, 'redirects.json'), [], broken),
    published: readJson(join(dir, 'published.json'), { articles: {}, pendingNotify: [] }, broken),
    topics: readJson(join(dir, 'topics.json'), [], broken),
    media,
    release: options.release ?? JSON.parse(readFileSync(join(website, 'src', 'data', 'release.json'), 'utf8')),
    today: options.today ?? localDay(),
    forbidden: options.forbidden ?? forbiddenPatterns(),
    mediaExists: options.mediaExists ?? mediaExists,
    mediaSource: options.mediaSource ?? mediaSource,
    errors: [],
    warnings: [],
  };
}

const fail = (ctx, rule, file, line, message) => ctx.errors.push({ rule, file, line: line ?? null, message });
const hint = (ctx, rule, file, line, message) => ctx.warnings.push({ rule, file, line: line ?? null, message });

const originalOf = (article) => article.files.get(article.original);
/** The original, when it is English: the word lists of the fact and wording rules are English. */
const englishOriginal = (article) => (article.original === 'en' ? article.files.get('en') : undefined);

// A character of a wide script takes two columns.
const WIDE = /[\u1100-\u115f\u2e80-\u303e\u3041-\u33ff\u3400-\u4dbf\u4e00-\u9fff\ua000-\ua4cf\uac00-\ud7a3\uf900-\ufaff\ufe30-\ufe4f\uff00-\uff60\uffe0-\uffe6\u{20000}-\u{3fffd}]/u;
export const columns = (text) => [...text].reduce((sum, char) => sum + (WIDE.test(char) ? 2 : 1), 0);

function compile(ctx, rule, file, pattern, flags = 'giu') {
  try {
    return new RegExp(pattern, flags);
  } catch (error) {
    fail(ctx, rule, file, null, `the pattern ${JSON.stringify(pattern)} is not a regular expression: ${error.message}`);
    return null;
  }
}

function productMatcher(ctx) {
  const names = (ctx.products ?? []).flatMap((product) => product.names ?? []);
  if (names.length === 0) return () => null;
  const escaped = names.sort((a, b) => b.length - a.length).map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  // Names are matched as written (Barrier, not "barrier") and as whole words.
  const pattern = new RegExp(`(?<![\\p{L}\\p{N}])(?:${escaped.join('|')})(?![\\p{L}\\p{N}])`, 'u');
  return (text) => text.match(pattern)?.[0] ?? null;
}

// ---------------------------------------------------------------- K01 fields

export function k01Fields(ctx) {
  const rule = 'K01-fields';
  for (const { file, message } of ctx.broken) fail(ctx, rule, file, null, message);
  if (ctx.products === null) fail(ctx, rule, join(ctx.dir, 'products.json'), null, 'is missing: the names of other products cannot be recognised');
  else if (!Array.isArray(ctx.products) || ctx.products.some((p) => typeof p?.id !== 'string' || !Array.isArray(p?.names))) {
    fail(ctx, rule, join(ctx.dir, 'products.json'), null, 'must be a list of { "id", "names": [..] }');
  }
  if (ctx.facts === null) fail(ctx, rule, join(ctx.dir, 'facts.json'), null, 'is missing: product facts cannot be checked');
  else {
    for (const key of ['versions', 'numbers', 'deny']) {
      if (!Array.isArray(ctx.facts[key])) fail(ctx, rule, join(ctx.dir, 'facts.json'), null, `"${key}" must be a list`);
    }
  }

  const orders = new Map();
  for (const article of ctx.articles) {
    const original = originalOf(article);
    for (const file of article.files.values()) {
      const { data, dataError, fieldLine } = file.parsed;
      if (!data) {
        fail(ctx, rule, file.path, 1, dataError);
        continue;
      }
      const isOriginal = file === original;
      const at = (name) => fieldLine(name);
      const bad = (name, message) => fail(ctx, rule, file.path, at(name), `${name}: ${message}`);

      for (const name of Object.keys(data)) {
        if (!FIELDS[name]) fail(ctx, rule, file.path, at(name), `unknown field "${name}"`);
        else if (FIELDS[name].only && !FIELDS[name].only.includes(article.section)) {
          bad(name, `belongs to ${FIELDS[name].only.join(', ')} only, not to ${article.section}`);
        }
      }
      for (const [name, spec] of Object.entries(FIELDS)) {
        if (spec.required.includes(article.section) && (data[name] === undefined || data[name] === null || data[name] === '')) {
          fail(ctx, rule, file.path, 1, `required field "${name}" is missing`);
        }
      }

      const limits = isOriginal ? LIMITS.original : LIMITS.translation;
      for (const name of ['title', 'description', 'coverAlt']) {
        if (data[name] !== undefined && (typeof data[name] !== 'string' || !data[name].trim())) bad(name, 'must be a text');
      }
      if (typeof data.title === 'string' && columns(data.title) > limits.title) {
        bad('title', `is ${columns(data.title)} columns wide, at most ${limits.title} are allowed${isOriginal ? '' : ' in a translation'}`);
      }
      if (typeof data.description === 'string' && data.description.trim()) {
        const width = columns(data.description);
        if (width < limits.descriptionMin || width > limits.descriptionMax) {
          bad('description', `is ${width} columns wide, it must be ${limits.descriptionMin} to ${limits.descriptionMax}${isOriginal ? '' : ' in a translation'}`);
        }
      }
      if (data.author !== undefined && data.author !== 'team') bad('author', 'must be "team"');
      for (const name of ['published', 'updated', 'checked']) {
        if (data[name] === undefined) continue;
        if (typeof data[name] !== 'string' || !DAY.test(data[name]) || Number.isNaN(Date.parse(`${data[name]}T00:00:00Z`))) bad(name, 'must be a day written as YYYY-MM-DD');
        else if (data[name] > ctx.today) bad(name, `${data[name]} is in the future`);
      }
      if (DAY.test(data.published ?? '') && DAY.test(data.updated ?? '') && data.updated < data.published) {
        bad('updated', `${data.updated} is earlier than published (${data.published})`);
      }
      if (data.product !== undefined && (typeof data.product !== 'string' || !VERSION.test(data.product))) bad('product', 'must be a version such as 0.19.0');
      if (data.order !== undefined && !Number.isInteger(data.order)) bad('order', 'must be a whole number');
      if (data.guide !== undefined && (!Array.isArray(data.guide) || data.guide.length === 0 || data.guide.some((g) => typeof g !== 'string' || !g))) {
        bad('guide', 'must be a list of section anchors of the guide, such as [arranging-computers]');
      }
      if (data.outdated !== undefined && typeof data.outdated !== 'boolean') bad('outdated', 'must be true or false');
      if (data.topic !== undefined && typeof data.topic !== 'string') bad('topic', 'must be the id of a topic');
      if (data.languages !== undefined) {
        const list = data.languages;
        if (!Array.isArray(list) || list.length === 0) bad('languages', 'must be a list of language codes, the original first');
        else {
          for (const code of list) if (!LANGUAGE_CODES.includes(code)) bad('languages', `"${code}" is not one of the site's language codes`);
          if (new Set(list).size !== list.length) bad('languages', 'names a language twice');
        }
      }
      if (data.related !== undefined) {
        if (!Array.isArray(data.related) || data.related.some((id) => typeof id !== 'string')) bad('related', 'must be a list of "<section>/<address name>"');
        else {
          if (data.related.length > 3) bad('related', `names ${data.related.length} articles, at most 3 are allowed`);
          for (const id of data.related) {
            if (id === article.id) bad('related', 'names the article itself');
            else if (!ctx.articles.some((other) => other.id === id)) bad('related', `"${id}" is not an article`);
          }
        }
      }

      if (isOriginal) {
        const known = ctx.published?.articles?.[article.id];
        if (known && data.published !== known.published) {
          bad('published', `is ${data.published}, but the article was first published on ${known.published}; that day must not change`);
        }
        if (typeof data.topic === 'string' && Array.isArray(ctx.topics) && ctx.topics.length && !ctx.topics.some((t) => t.id === data.topic)) {
          bad('topic', `"${data.topic}" is not in topics.json`);
        }
        if (article.section === 'docs' && Number.isInteger(data.order)) {
          const other = orders.get(data.order);
          if (other) bad('order', `${data.order} is already used by ${other}`);
          else orders.set(data.order, article.id);
        }
      }
    }
  }

  // The topic list: a written topic names its article.
  const topicsFile = join(ctx.dir, 'topics.json');
  if (!Array.isArray(ctx.topics)) fail(ctx, rule, topicsFile, null, 'must be a list');
  else {
    const seen = new Set();
    for (const topic of ctx.topics) {
      const name = `topic "${topic?.id}"`;
      if (typeof topic?.id !== 'string' || !topic.id) fail(ctx, rule, topicsFile, null, 'has a topic without an id');
      else if (seen.has(topic.id)) fail(ctx, rule, topicsFile, null, `${name} is listed twice`);
      seen.add(topic?.id);
      if (!['pending', 'published', 'dropped'].includes(topic?.status)) fail(ctx, rule, topicsFile, null, `${name}: status must be pending, published or dropped`);
      if (topic?.section !== undefined && !SECTIONS.includes(topic.section)) fail(ctx, rule, topicsFile, null, `${name}: "${topic.section}" is not a section`);
      if (topic?.needsPicture !== undefined && (typeof topic.needsPicture !== 'string' || !topic.needsPicture.trim())) {
        fail(ctx, rule, topicsFile, null, `${name}: needsPicture must say which picture is missing; remove the field when it is there`);
      }
      if (topic?.status === 'published' && !ctx.articles.some((article) => article.id === topic.article)) {
        fail(ctx, rule, topicsFile, null, `${name} is marked published, but its article "${topic.article ?? ''}" does not exist`);
      }
    }
  }
}

// ------------------------------------------------------------- K02 languages

export function k02Languages(ctx) {
  const rule = 'K02-languages';
  for (const stray of ctx.strays) fail(ctx, rule, stray, null, 'does not belong here: a section holds one directory per article');
  for (const article of ctx.articles) {
    for (const extra of article.extra) fail(ctx, rule, extra, null, `is not a language file of the article (expected ${LANGUAGE_CODES[0]}.md, ${LANGUAGE_CODES[1]}.md, …)`);
    for (const code of article.declared) {
      if (!LANGUAGE_CODES.includes(code)) continue; // K01 names the bad code
      if (!article.files.has(code)) {
        fail(ctx, rule, join(article.dir, `${code}.md`), null, `is missing: ${article.id} needs ${article.limited ? `its ${article.declared.length} declared languages` : 'all 18 languages'}`);
      }
    }
    for (const code of article.files.keys()) {
      if (!article.declared.includes(code)) fail(ctx, rule, article.files.get(code).path, null, `is not among the languages the article declares (${article.declared.join(', ')})`);
    }
  }
}

// ------------------------------------------------------------- K03 structure

function shape(node) {
  const inner = () => (node.children ?? []).map(shape).join(',');
  switch (node.type) {
    case 'heading':
      return `h${node.depth}`;
    case 'paragraph':
      return 'p';
    case 'list':
      return `${node.ordered ? 'ol' : 'ul'}(${inner()})`;
    case 'listItem':
      return `li[${inner()}]`;
    case 'table':
      return `table(${node.children.map((row) => row.children.length).join(',')})`;
    case 'code':
      return 'code';
    case 'blockquote':
      return `quote[${inner()}]`;
    case 'footnoteDefinition':
      return `footnote ${node.identifier}[${inner()}]`;
    case 'thematicBreak':
      return 'rule';
    case 'definition':
      return `definition ${node.identifier}`;
    default:
      return node.type;
  }
}

const describe = (text) => {
  const short = text.replace(/\((li\[[^\]]*\],?)+\)/g, (list) => ` with ${list.split('li[').length - 1} items`).replace(/table\(([\d,]+)\)/g, (_, rows) => `table of ${rows.split(',').length} rows × ${rows.split(',')[0]} columns`);
  return short.length > 70 ? `${short.slice(0, 67)}…` : short;
};

/** Digits a block shows, each as a bare digit string: "1,000", "1.000" and "1 000" are all "1000". */
export function numbersOf(node) {
  const texts = [];
  walk(node, (child) => {
    if (child.type === 'text') texts.push(child.value);
  });
  return (texts.join(' ').match(/\d+(?:[.,'\u00a0\u202f\u2009]\d+| \d{3}(?!\d))*/g) ?? []).map((number) => number.replace(/\D/g, ''));
}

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

const show = (list) => list.map((item) => JSON.stringify(item.length > 60 ? `${item.slice(0, 57)}…` : item)).join(', ');

export function k03Structure(ctx) {
  const rule = 'K03-structure';
  for (const article of ctx.articles) {
    const original = originalOf(article);
    for (const file of article.files.values()) {
      if (hasMarker(file.text)) fail(ctx, rule, file.path, null, 'contains a private-use character (U+E000 or U+E001), which the site reserves for itself');
    }
    if (!original) continue; // K02 reports the missing original

    // The original's own structure (contract, section 3).
    let depth = 1;
    walk(original.parsed.tree, (node) => {
      if (node.type === 'html') fail(ctx, rule, original.path, lineOf(node), 'contains HTML; articles are written in Markdown only');
      if (node.type === 'heading') {
        if (node.depth === 1) fail(ctx, rule, original.path, lineOf(node), 'has a first-level heading; the title field is the page\'s only one, headings start at "##"');
        else if (node.depth > depth + 1) fail(ctx, rule, original.path, lineOf(node), `heading level jumps from ${depth === 1 ? 'the title' : `h${depth}`} to h${node.depth}`);
        depth = Math.max(node.depth, 2);
      }
    });

    for (const file of article.files.values()) {
      if (file === original) continue;
      const where = `${file.code}: `;
      const from = original.parsed;
      const to = file.parsed;

      // Fields a translation leaves as they are.
      if (from.data && to.data) {
        for (const [name, spec] of Object.entries(FIELDS)) {
          if (spec.translated) continue;
          if (JSON.stringify(from.data[name]) !== JSON.stringify(to.data[name])) {
            fail(ctx, rule, file.path, to.fieldLine(name), `${where}field "${name}" is ${JSON.stringify(to.data[name])}, the original has ${JSON.stringify(from.data[name])}`);
          }
        }
      }

      const a = from.blocks;
      const b = to.blocks;
      const firstDifference = a.findIndex((block, index) => !b[index] || shape(block) !== shape(b[index]));
      if (a.length !== b.length || firstDifference !== -1) {
        const index = firstDifference === -1 ? a.length : firstDifference;
        const mine = b[index] ? describe(shape(b[index])) : 'nothing';
        const theirs = a[index] ? describe(shape(a[index])) : 'nothing';
        fail(
          ctx,
          rule,
          file.path,
          lineOf(b[index]) ?? lineOf(b.at(-1)),
          `${where}block ${index + 1} is ${mine}, the original has ${theirs} there (${b.length} blocks here, ${a.length} in ${article.original}.md)`,
        );
        continue; // everything after a shifted block would be reported as well
      }

      let same = 0;
      let words = 0;
      a.forEach((block, index) => {
        const other = b[index];
        const place = `${where}block ${index + 1}`;
        const line = lineOf(other);
        const x = inlines(block, from);
        const y = inlines(other, to);
        const compare = (what, left, right) => {
          const lost = missingFrom(left, right);
          const added = missingFrom(right, left);
          if (lost.length) fail(ctx, rule, file.path, line, `${place}: ${what} of the original missing or changed: ${show(lost)}`);
          if (added.length) fail(ctx, rule, file.path, line, `${place}: ${what} not in the original: ${show(added)}`);
        };
        compare('code block', x.blocks, y.blocks);
        compare('inline code', x.codes, y.codes);
        compare('link address', x.links.map((l) => l.url), y.links.map((l) => l.url));
        compare('picture address', x.images.map((i) => i.url), y.images.map((i) => i.url));
        compare('footnote reference', x.refs.map((r) => r.id), y.refs.map((r) => r.id));
        // A translation may add digits (a date written with its month as a
        // number); it may not lose or change one of the original's.
        const lost = missingFrom(numbersOf(block), numbersOf(other));
        if (lost.length) fail(ctx, rule, file.path, line, `${place}: number of the original missing or changed: ${lost.join(', ')} (write numbers with Western digits)`);

        if (block.type === 'paragraph') {
          const text = textOf(block);
          const count = text.split(/\s+/).filter(Boolean).length;
          words += count;
          if (text === textOf(other)) same += count;
        }
      });
      if (words >= 40 && same / words > 0.8) fail(ctx, rule, file.path, null, `${where}the text is the same as the original; it has not been translated`);
    }
  }
}

// ----------------------------------------------------------------- K04 links

export function k04Links(ctx) {
  const rule = 'K04-links';
  const byPath = new Map(ctx.articles.map((article) => [`/${article.section}/${article.slug}/`, article]));
  const old = new Map((Array.isArray(ctx.redirects) ? ctx.redirects : []).map((r) => [r?.from, r?.to]));

  for (const article of ctx.articles) {
    const original = originalOf(article);
    if (!original) continue;
    // A translation has the same addresses (K03), so the original stands for all.
    for (const block of original.parsed.blocks) {
      for (const link of inlines(block, original.parsed).links) {
        const { url, line } = link;
        const kind = linkKind(url);
        const bad = (message) => fail(ctx, rule, original.path, line, `link "${url}": ${message}`);
        if (kind === 'outside' || /^mailto:/i.test(url)) continue;
        if (kind === 'fragment') {
          const anchor = decodeURIComponent(url.slice(1));
          if (!article.anchors.includes(anchor) && !anchor.startsWith('user-content-')) bad(`the article has no heading with the anchor "${anchor}" (it has: ${article.anchors.join(', ') || 'none'})`);
          continue;
        }
        if (kind === 'other') {
          bad(/^http:/i.test(url) ? 'must be https' : 'is neither a page of this site ("/docs/name/") nor an https address');
          continue;
        }

        const [path, anchor, ...rest] = url.split('#');
        if (rest.length || /[?\s]/.test(path)) {
          bad('is not a plain address');
          continue;
        }
        const first = path.split('/')[1];
        if (LANGUAGE_CODES.includes(first) && first !== 'en' && !SECTIONS.includes(first)) {
          bad(`starts with the language prefix "/${first}/"; write the address without it, the page adds the prefix of its own language`);
          continue;
        }
        if (!path.endsWith('/')) {
          bad('must end with "/"');
          continue;
        }
        if (old.has(path)) {
          bad(`is an old address; link to "${old.get(path)}"`);
          continue;
        }
        const target = byPath.get(path);
        if (target) {
          const absent = article.declared.filter((code) => !target.declared.includes(code));
          if (absent.length) bad(`${target.id} does not exist in ${absent.join(', ')}, where this article does`);
          if (anchor && !target.anchors.includes(decodeURIComponent(anchor))) {
            bad(`${target.id} has no heading with the anchor "${anchor}" (it has: ${target.anchors.join(', ') || 'none'})`);
          }
        } else if (!FIXED_PAGES.has(path) && !SECTIONS.some((section) => path === `/${section}/`)) {
          bad('there is no such page');
        }
        // An anchor on a page that is not an article is checked in the built
        // site by scripts/check.mjs.
      }
    }
  }
}

// ------------------------------------------------------------------- K05 alt

export function k05Alt(ctx) {
  const rule = 'K05-alt';
  for (const article of ctx.articles) {
    for (const file of article.files.values()) {
      for (const block of file.parsed.blocks) {
        for (const image of inlines(block, file.parsed).images) {
          if (!image.alt.trim()) fail(ctx, rule, file.path, image.line, `picture "${image.url}" has no description (write it between the square brackets)`);
          if (file !== originalOf(article)) continue;
          if (!image.url.startsWith('/media/')) fail(ctx, rule, file.path, image.line, `picture "${image.url}" is not one of the site's pictures under /media/`);
          else if (!ctx.mediaExists(image.url)) fail(ctx, rule, file.path, image.line, `picture "${image.url}" does not exist (website/content/media.json lists the pictures there are)`);
        }
      }
    }
  }
}

// --------------------------------------------------------------- K06 sources

export function k06Sources(ctx) {
  const rule = 'K06-sources';
  const mentions = productMatcher(ctx);
  for (const article of ctx.articles) {
    const original = originalOf(article);
    if (!original) continue;
    const { data, footnotes } = original.parsed;
    if (article.section === 'compare' && data && !data.checked) {
      fail(ctx, rule, original.path, 1, 'a comparison needs the field "checked": the day the facts about the other product were checked');
    }

    const used = new Set();
    walk(original.parsed.tree, (node) => {
      if (node.type === 'footnoteReference') used.add(node.identifier);
      // A reference without a definition is not a reference to the parser:
      // it stays in the text as it was typed.
      if (node.type !== 'text') return;
      for (const [typed] of node.value.matchAll(/\[\^[^\]\s]+\]/g)) {
        fail(ctx, rule, original.path, lineOf(node), `footnote ${typed} has no definition (add a line "${typed}: <source>" at the end)`);
      }
    });
    for (const [id, node] of footnotes) {
      const links = inlines(node, original.parsed).links;
      if (!links.some((link) => linkKind(link.url) === 'outside')) {
        fail(ctx, rule, original.path, lineOf(node), `footnote [^${node.label ?? id}] names no source: it needs an https:// link`);
      }
      if (!used.has(id)) fail(ctx, rule, original.path, lineOf(node), `footnote [^${node.label ?? id}] is not referred to anywhere`);
    }

    // The word lists are English; an article written in another language is
    // left to the independent fact check.
    if (!englishOriginal(article)) continue;
    for (const unit of unitsOf(original.parsed)) {
      if (unit.kind === 'row' && article.section === 'compare' && !unit.header) {
        if (unit.refs.length === 0 && !NOT_VERIFIED.test(unit.text)) {
          fail(ctx, rule, original.path, unit.line, `table row "${unit.text.slice(0, 50)}" has no footnote; give the source, or write "Not verified"`);
        }
        continue;
      }
      if (!['paragraph', 'item', 'row'].includes(unit.kind) || unit.header) continue;
      const product = mentions(unit.text);
      if (product && !unit.sourced) {
        fail(ctx, rule, original.path, unit.line, `mentions ${product} without a source: add a footnote or a link to the outside in the same ${unit.kind === 'row' ? 'table row' : unit.kind === 'item' ? 'list item' : 'paragraph'}`);
      }
    }
  }
}

// ------------------------------------------------------------- K07 duplicate

const titleKey = (title) => title.normalize('NFKC').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');

function shingles(parsed) {
  const words = unitsOf(parsed)
    .filter((unit) => unit.kind !== 'code')
    .flatMap((unit) => unit.text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? []);
  const out = new Set();
  for (let i = 0; i + SHINGLE <= words.length; i += 1) out.add(words.slice(i, i + SHINGLE).join(' '));
  return out;
}

export function k07Duplicate(ctx) {
  const rule = 'K07-duplicate';
  // Of two articles that say the same, the newer one is the copy: the one
  // that is not published yet, or was published later.
  const age = (article) => {
    const known = ctx.published?.articles?.[article.id];
    return `${known ? '0' : '1'} ${originalOf(article)?.parsed.data?.published ?? ''} ${article.id}`;
  };
  const oldestFirst = [...ctx.articles].sort((a, b) => (age(a) < age(b) ? -1 : 1));

  // The same title twice in one language.
  for (const code of LANGUAGE_CODES) {
    const seen = new Map();
    for (const article of oldestFirst) {
      const file = article.files.get(code);
      const title = file?.parsed.data?.title;
      if (typeof title !== 'string' || !titleKey(title)) continue;
      const other = seen.get(titleKey(title));
      if (other) fail(ctx, rule, file.path, file.parsed.fieldLine('title'), `has the same title as ${other.id} (${code}): "${title}"`);
      else seen.set(titleKey(title), article);
    }
  }

  // Long stretches of the same text in two English originals.
  const texts = oldestFirst
    .map((article) => ({ article, file: englishOriginal(article) }))
    .filter((entry) => entry.file)
    .map((entry) => ({ ...entry, runs: shingles(entry.file.parsed) }))
    .filter((entry) => entry.runs.size >= SHINGLE_MIN);
  for (let i = 0; i < texts.length; i += 1) {
    for (let j = i + 1; j < texts.length; j += 1) {
      const [older, newer] = [texts[i], texts[j]];
      let shared = 0;
      for (const run of newer.runs) if (older.runs.has(run)) shared += 1;
      const share = shared / newer.runs.size;
      if (share >= DUPLICATE_SHARE) {
        fail(ctx, rule, newer.file.path, null, `${Math.round(share * 100)}% of the text is also in ${older.article.id}; ${Math.round(DUPLICATE_SHARE * 100)}% or more counts as a duplicate`);
      }
    }
  }
}

// ----------------------------------------------------------------- K08 facts

/** Sentences of a unit: fact patterns are tried on one at a time. A table row is split into its cells. */
const sentences = (unit) =>
  unit.text
    .split(unit.kind === 'row' ? /\s*\|\s*/ : /(?<=[.!?:;])\s+|\n+/)
    .map((part) => part.trim())
    .filter(Boolean);

/** The units of an original that the fact rules read, with the title and the description in front. */
function factUnits(article, original, mentions) {
  const { data } = original.parsed;
  const front = ['title', 'description']
    .filter((name) => typeof data?.[name] === 'string')
    .map((name) => ({ kind: 'field', text: straight(data[name]), line: original.parsed.fieldLine(name) }));
  const body = unitsOf(original.parsed).filter(
    // A table of a comparison holds facts about the other product next to
    // RoamKey's, and a unit that names another product is about that product:
    // both have their sources (K06) and are left to the fact check by a person.
    (unit) => !(article.section === 'compare' && unit.kind === 'row') && unit.kind !== 'footnote' && !mentions(unit.text),
  );
  return [...front.filter((unit) => !mentions(unit.text)), ...body];
}

export function k08Facts(ctx) {
  const rule = 'K08-facts';
  if (!ctx.facts) return; // K01 reports the missing file
  const factsFile = join(ctx.dir, 'facts.json');
  const mentions = productMatcher(ctx);
  const versions = new Set([ctx.release.version, ...(Array.isArray(ctx.facts.versions) ? ctx.facts.versions : [])]);
  const numbers = (Array.isArray(ctx.facts.numbers) ? ctx.facts.numbers : []).map((n) => ({ ...n, regex: compile(ctx, rule, factsFile, n.pattern) })).filter((n) => n.regex);
  const deny = (Array.isArray(ctx.facts.deny) ? ctx.facts.deny : [])
    .map((d) => ({ ...d, regex: compile(ctx, rule, factsFile, d.pattern, 'iu'), except: d.unless ? compile(ctx, rule, factsFile, d.unless, 'iu') : null }))
    .filter((d) => d.regex);

  for (const article of ctx.articles) {
    const original = englishOriginal(article);
    if (!original) continue;
    const product = original.parsed.data?.product;
    if (typeof product === 'string' && VERSION.test(product) && !versions.has(product)) {
      fail(ctx, rule, original.path, original.parsed.fieldLine('product'), `product: ${product} is not a public version (public: ${[...versions].join(', ')})`);
    }

    for (const unit of factUnits(article, original, mentions)) {
      for (const match of unit.text.matchAll(/(?<![\d.])\d+\.\d+\.\d+(?!\.?\d)/g)) {
        if (!versions.has(match[0])) fail(ctx, rule, original.path, unit.line, `version ${match[0]} is not a public version (public: ${[...versions].join(', ')})`);
      }
      if (unit.kind === 'code') continue;
      for (const number of numbers) {
        // "$release" stands for the current version (release.json), which is compared as text.
        const expected = number.value === '$release' ? ctx.release.version : number.value;
        const differs = (found) => (Number.isNaN(Number(expected)) ? found !== String(expected) : Number(found) !== Number(expected));
        for (const match of unit.text.matchAll(number.regex)) {
          const found = match.slice(1).find((group) => group !== undefined);
          if (found !== undefined && differs(found)) {
            fail(ctx, rule, original.path, unit.line, `"${match[0].trim()}": ${number.message} (${number.id}: found ${found}, expected ${expected})`);
          }
        }
      }
      for (const sentence of sentences(unit)) {
        for (const entry of deny) {
          if (entry.regex.test(sentence) && !(entry.except && entry.except.test(sentence))) {
            fail(ctx, rule, original.path, unit.line, `"${sentence.length > 90 ? `${sentence.slice(0, 87)}…` : sentence}": ${entry.message} (${entry.id})`);
          }
        }
      }
    }
  }
}

// ------------------------------------------------------------------ K09 lead

export function k09Lead(ctx) {
  const rule = 'K09-lead';
  for (const article of ctx.articles) {
    if (!LEAD_SECTIONS.includes(article.section)) continue;
    for (const file of article.files.values()) {
      const first = file.parsed.blocks[0];
      const isOriginal = file === originalOf(article);
      if (!first || first.type !== 'paragraph' || first.children.every((child) => child.type === 'image')) {
        // A translation with another first block is K03's to report.
        if (isOriginal) fail(ctx, rule, file.path, lineOf(first) ?? 1, 'the first block must be a paragraph that answers the title\'s question');
        continue;
      }
      const text = textOf(first);
      if (file.code === 'en') {
        const words = text.split(/\s+/).filter(Boolean).length;
        if (words > LEAD_WORDS) fail(ctx, rule, file.path, lineOf(first), `the first paragraph has ${words} words; it must answer within ${LEAD_WORDS}`);
      } else if (CHINESE.includes(file.code)) {
        const han = (text.match(/\p{Script=Han}/gu) ?? []).length;
        if (han > LEAD_HAN) fail(ctx, rule, file.path, lineOf(first), `the first paragraph has ${han} Chinese characters; it must answer within ${LEAD_HAN}`);
      }
    }
  }
}

// --------------------------------------------------------------- K10 wording

export function k10Wording(ctx) {
  const rule = 'K10-wording';
  const wording = ctx.facts?.wording;
  if (!wording) return;
  const factsFile = join(ctx.dir, 'facts.json');
  const performance = (wording.performance ?? []).map((p) => compile(ctx, rule, factsFile, p, 'iu')).filter(Boolean);
  const affiliation = (wording.affiliation ?? []).map((p) => compile(ctx, rule, factsFile, p, 'iu')).filter(Boolean);
  const affiliationUnless = wording.affiliationUnless ? compile(ctx, rule, factsFile, wording.affiliationUnless, 'iu') : null;
  const words = (wording.disparaging ?? []).map((word) => ({
    word,
    regex: new RegExp(`(?<![\\p{L}\\p{N}])${word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/ /g, '\\s+')}(?![\\p{L}\\p{N}])`, 'iu'),
  }));

  for (const article of ctx.articles) {
    const original = englishOriginal(article);
    if (!original) continue;
    const { data } = original.parsed;
    const units = [
      ...['title', 'description'].filter((name) => typeof data?.[name] === 'string').map((name) => ({ kind: 'field', text: straight(data[name]), line: original.parsed.fieldLine(name) })),
      ...unitsOf(original.parsed).filter((unit) => unit.kind !== 'code'),
    ];
    for (const unit of units) {
      for (const regex of performance) {
        const found = unit.text.match(regex);
        if (found) fail(ctx, rule, original.path, unit.line, `"${found[0]}": a performance figure; the site quotes none that was not measured`);
      }
      for (const { word, regex } of words) {
        if (regex.test(unit.text)) fail(ctx, rule, original.path, unit.line, `"${word}": a disparaging word; say what the difference is instead`);
      }
      for (const sentence of sentences(unit)) {
        for (const regex of affiliation) {
          const found = sentence.match(regex);
          if (found && !(affiliationUnless && affiliationUnless.test(sentence))) {
            fail(ctx, rule, original.path, unit.line, `"${found[0]}": reads as a partnership or endorsement; RoamKey is not affiliated with other products`);
          }
        }
      }
    }
  }
}

// --------------------------------------------------------------- K11 private

const PRIVATE_ADDRESS = /(?<![\d.])(?:10\.\d{1,3}\.\d{1,3}\.\d{1,3}|192\.168\.\d{1,3}\.\d{1,3}|172\.(?:1[6-9]|2\d|3[01])\.\d{1,3}\.\d{1,3})(?![\d.]*\d)/g;
const LOCAL_NAME = /(?<![\p{L}\p{N}.-])[a-z0-9][a-z0-9-]*\.local(?![\p{L}\p{N}-])/giu;

/** Private addresses and `.local` names in a text that are not on the list of example addresses. */
export function privateDataIn(text, examples = []) {
  const allowed = new Set(examples.map((example) => example.toLowerCase()));
  return [...(text.match(PRIVATE_ADDRESS) ?? []), ...(text.match(LOCAL_NAME) ?? [])].filter((found) => !allowed.has(found.toLowerCase()));
}

function textFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name.startsWith('.')) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...textFiles(path));
    else if (/\.(md|json|jsonl|txt)$/.test(entry.name)) out.push(path);
  }
  return out;
}

export function k11Private(ctx) {
  const rule = 'K11-private';
  const examples = Array.isArray(ctx.facts?.exampleAddresses) ? ctx.facts.exampleAddresses : [];
  const forbidden = ctx.forbidden
    .map((pattern) => {
      try {
        return new RegExp(pattern, 'iu');
      } catch {
        try {
          return new RegExp(pattern, 'i');
        } catch {
          return null; // a broken pattern in the local git configuration is not the article's fault
        }
      }
    })
    .filter(Boolean);
  const loaded = new Map(ctx.articles.flatMap((article) => [...article.files.values()].map((file) => [file.path, file.text])));

  for (const path of existsSync(ctx.dir) ? textFiles(ctx.dir) : []) {
    // The list of example addresses is the one place that may name them.
    if (path === join(ctx.dir, 'facts.json')) continue;
    const text = loaded.get(path) ?? readFileSync(path, 'utf8');
    text.split('\n').forEach((line, index) => {
      for (const found of privateDataIn(line, examples)) {
        fail(ctx, rule, path, index + 1, `"${found}" looks like ${found.toLowerCase().endsWith('.local') ? 'a host name' : 'an address'} inside a private network; use a documentation address (192.0.2.x) or one listed in facts.json "exampleAddresses"`);
      }
      // Which pattern matched is not printed: the patterns are private too.
      if (forbidden.some((regex) => regex.test(line))) fail(ctx, rule, path, index + 1, 'matches one of the private-data patterns of this clone (git config --get-all publish.forbidden)');
    });
  }
}

// ------------------------------------------------------------------ K12 slug

const ADDRESS = /^\/([a-z]+)\/([a-z0-9]+(?:-[a-z0-9]+)*)\/$/;

export function k12Slug(ctx) {
  const rule = 'K12-slug';
  const redirectsFile = join(ctx.dir, 'redirects.json');
  const byPath = new Map(ctx.articles.map((article) => [`/${article.section}/${article.slug}/`, article]));
  const seen = new Map();
  for (const article of ctx.articles) {
    if (!SLUG.test(article.slug)) fail(ctx, rule, article.dir, null, `"${article.slug}" is not an address name: lower-case letters, digits and single hyphens only`);
    const key = `${article.section}/${article.slug.toLowerCase()}`;
    if (seen.has(key)) fail(ctx, rule, article.dir, null, `has the same address name as ${seen.get(key)}`);
    else seen.set(key, article.id);
    if (article.section === 'changelog') {
      const product = originalOf(article)?.parsed.data?.product;
      if (!/^\d+-\d+-\d+$/.test(article.slug)) fail(ctx, rule, article.dir, null, 'a changelog page is named after its version, such as 0-19-0');
      else if (typeof product === 'string' && product.replace(/\./g, '-') !== article.slug) fail(ctx, rule, article.dir, null, `is named ${article.slug}, but its product field says ${product}`);
    }
  }

  const redirects = Array.isArray(ctx.redirects) ? ctx.redirects : [];
  if (!Array.isArray(ctx.redirects)) fail(ctx, rule, redirectsFile, null, 'must be a list of { "from", "to", "date" }');
  const sources = new Set();
  for (const entry of redirects) {
    const name = `redirect ${JSON.stringify(entry?.from)}`;
    if (typeof entry?.from !== 'string' || !ADDRESS.test(entry.from) || !SECTIONS.includes(entry.from.match(ADDRESS)[1])) {
      fail(ctx, rule, redirectsFile, null, `${name}: "from" must be the old address of an article, such as "/guides/old-name/"`);
      continue;
    }
    if (sources.has(entry.from)) fail(ctx, rule, redirectsFile, null, `${name} is listed twice`);
    sources.add(entry.from);
    if (typeof entry.date !== 'string' || !DAY.test(entry.date)) fail(ctx, rule, redirectsFile, null, `${name}: "date" must be a day written as YYYY-MM-DD`);
    if (byPath.has(entry.from)) fail(ctx, rule, byPath.get(entry.from).dir, null, `has the address ${entry.from}, which redirects.json sends on to ${entry.to}`);
    if (typeof entry.to !== 'string' || !(byPath.has(entry.to) || FIXED_PAGES.has(entry.to) || SECTIONS.some((s) => entry.to === `/${s}/`))) {
      fail(ctx, rule, redirectsFile, null, `${name}: "to" (${JSON.stringify(entry.to)}) is not a page of the site`);
    }
  }
  for (const entry of redirects) {
    if (typeof entry?.to === 'string' && sources.has(entry.to)) fail(ctx, rule, redirectsFile, null, `redirect ${JSON.stringify(entry.from)} leads to ${entry.to}, which is itself an old address; point it at the final one`);
  }

  // A published article that is gone must have left a forwarding address.
  for (const id of Object.keys(ctx.published?.articles ?? {})) {
    if (ctx.articles.some((article) => article.id === id)) continue;
    if (!sources.has(`/${id}/`)) {
      fail(ctx, rule, join(ctx.dir, id), null, `was published and is gone: if it was renamed, add { "from": "/${id}/", "to": "<new address>" } to redirects.json`);
    }
  }
}

// -------------------------------------------------------------- K13 pictures

const isText = (value) => typeof value === 'string' && value.trim() !== '';
const isImage = (node) => node.type === 'image' || node.type === 'imageReference';
const INLINE = new Set(['paragraph', 'heading', 'emphasis', 'strong', 'delete', 'link', 'linkReference']);

/** The text a picture is measured against: headings, paragraphs, lists and tables; no code blocks, footnotes or descriptions of pictures. */
function readingText(node) {
  if (node.type === 'text' || node.type === 'inlineCode') return node.value;
  if (node.type === 'break') return ' ';
  if (['code', 'html', 'yaml', 'footnoteDefinition'].includes(node.type)) return '';
  return (node.children ?? []).map(readingText).join(INLINE.has(node.type) ? '' : '\n');
}
export const wordsIn = (node) => readingText(node).split(/\s+/).filter((word) => /[\p{L}\p{N}]/u.test(word)).length;

/** The fields of an entry of media.json (media-contract.md, section 2), each with the test it must pass and what to say when it does not. */
const PICTURE_FIELDS = {
  name: [(v) => typeof v === 'string' && SLUG.test(v), 'must be lower-case letters, digits and single hyphens'],
  address: [isText, 'must be the address the articles write'],
  kind: [(v) => v === 'window' || v === 'drawing', 'must be "window" (the real window) or "drawing"'],
  animated: [(v) => typeof v === 'boolean', 'must be true or false'],
  languages: [(v) => typeof v === 'string' && Object.hasOwn(PICTURE_SETS, v), `must be ${Object.keys(PICTURE_SETS).map((set) => `"${set}"`).join(', ')}`],
  scale: [(v) => typeof v === 'number' && v > 0, 'must be a number: pixels of the file per pixel on the page'],
  shows: [isText, 'must say what the picture shows'],
  topics: [(v) => Array.isArray(v) && v.length > 0 && v.every(isText), 'must be a list of the subjects the picture fits'],
  product: [(v) => typeof v === 'string' && VERSION.test(v), 'must be a version such as 0.19.0'],
  made: [(v) => typeof v === 'string' && DAY.test(v), 'must be a day written as YYYY-MM-DD'],
  source: [isText, 'must say how the picture was made'],
  license: [isText, 'must name the license'],
};

/** Checks the registry itself and returns its entries by address, or null when it cannot be read. */
function pictureRegistry(ctx, rule) {
  const { file, data, broken } = ctx.media;
  for (const { message } of broken) fail(ctx, rule, file, null, message);
  if (broken.length) return null;
  if (!Array.isArray(data?.pictures)) {
    fail(ctx, rule, file, null, data === null ? 'is missing: the pictures of the articles cannot be recognised' : 'must be { "pictures": [..] }');
    return null;
  }
  const versions = new Set([ctx.release.version, ...(Array.isArray(ctx.facts?.versions) ? ctx.facts.versions : [])]);
  const names = new Set();
  const byAddress = new Map();
  data.pictures.forEach((entry, index) => {
    const bad = (message) => fail(ctx, rule, file, null, `${isText(entry?.name) ? `picture "${entry.name}"` : `entry ${index + 1}`}: ${message}`);
    if (!entry || typeof entry !== 'object' || Array.isArray(entry)) return bad('must be an object');
    if (isText(entry.address)) byAddress.set(entry.address, entry);
    const wrong = new Set();
    for (const [name, [good, message]] of Object.entries(PICTURE_FIELDS)) {
      if (entry[name] !== undefined && good(entry[name])) continue;
      wrong.add(name);
      bad(entry[name] === undefined ? `field "${name}" is missing` : `${name}: ${message}`);
    }
    for (const name of Object.keys(entry)) if (!PICTURE_FIELDS[name]) bad(`unknown field "${name}"`);
    if (!wrong.has('product') && !versions.has(entry.product)) bad(`product: ${entry.product} is not a public version (public: ${[...versions].join(', ')})`);
    if (names.has(entry.name)) bad('is listed twice');
    names.add(entry.name);
    if (['name', 'languages', 'animated'].some((name) => wrong.has(name))) return;

    const sets = PICTURE_SETS[entry.languages];
    const address = `/media/${entry.name}${sets[0]}.webp`;
    if (entry.address !== address) bad(`address: must be "${address}"`);
    // Every language has a file of its own for the stills of the window only.
    if (entry.languages === 'all' && (entry.kind !== 'window' || entry.animated || !entry.name.startsWith('window-'))) {
      bad('languages "all" is for stills of the window, with a name that starts with "window-"');
    }
    const files = sets.flatMap((set) => [`${entry.name}${set}.webp`, ...(entry.animated ? [`${entry.name}${set}.jpg`] : [])]);
    const missing = files.filter((name) => !ctx.mediaSource(name));
    if (missing.length) {
      bad(`${missing.length} of its ${files.length} files ${missing.length === 1 ? 'is' : 'are'} missing in ${entry.languages === 'all' ? 'website/media/windows' : 'docs/assets/tour'}: ${missing.join(', ')}`);
    }
    const most = PICTURE_BYTES[entry.animated ? 'animated' : 'still'];
    for (const name of files.filter((other) => other.endsWith('.webp') && !missing.includes(other))) {
      const { size } = statSync(ctx.mediaSource(name));
      if (size > most) bad(`${name} is ${size} bytes; ${entry.animated ? 'an animation' : 'a still picture'} may have ${most} at most`);
    }
  });
  return byAddress;
}

export function k13Pictures(ctx) {
  const rule = 'K13-pictures';
  const registry = pictureRegistry(ctx, rule);
  if (!registry) return;
  for (const article of ctx.articles) {
    // A translation has the same pictures in the same places (K03).
    const original = originalOf(article);
    if (!original) continue;
    const bad = (line, message) => fail(ctx, rule, original.path, line, message);

    let words = 0;
    let section = 0;
    const pictures = [];
    for (const block of original.parsed.blocks) {
      if (block.type === 'heading') section += 1;
      const alone = block.type === 'paragraph' && block.children.length === 1 && isImage(block.children[0]);
      for (const { url, line } of inlines(block, original.parsed).images) {
        const entry = registry.get(url);
        if (!entry) bad(line, `picture "${url}" is not in media.json; choose one of the addresses listed there`);
        if (!alone) bad(line, `picture "${url}" must stand in a paragraph of its own, outside lists and tables: only there it gets its caption`);
        if (pictures.some((other) => other.url === url)) bad(line, `picture "${url}" is shown a second time; use a picture once in an article`);
        pictures.push({ url, line, entry, section, before: words });
      }
      words += wordsIn(block);
    }

    if (pictures.length === 0) {
      bad(null, `has no picture; ${article.section === 'compare' ? 'a comparison shows at least 1 picture of the real window and 1 animation' : 'every article shows at least 1'} (choose from media.json by "shows" and "topics")`);
      continue;
    }
    // Words are counted in English originals only: other scripts do not all put spaces between them.
    if (englishOriginal(article)) {
      const [first] = pictures;
      if (words > PICTURE_WORDS && new Set(pictures.map((picture) => picture.section)).size < 2) {
        bad(null, `has ${words} words and ${pictures.length === 1 ? 'only 1 picture' : `its ${pictures.length} pictures in one section`}; more than ${PICTURE_WORDS} words need at least 2 pictures, in different sections`);
      }
      if (first.before > words * FIRST_PICTURE) {
        bad(first.line, `the first picture comes after ${first.before} of ${words} words; it must come within the first third (after ${Math.floor(words * FIRST_PICTURE)} at most)`);
      }
    }
    if (article.section === 'compare') {
      const windows = pictures.filter(({ entry }) => entry?.kind === 'window');
      const moving = pictures.filter(({ entry }) => entry?.animated);
      if (windows.length === 0) bad(null, 'a comparison needs at least 1 picture of the real window (kind "window" in media.json)');
      if (moving.length === 0) bad(null, 'a comparison needs at least 1 animation (animated true in media.json)');
      if (windows.length && moving.length && new Set([...windows, ...moving].map(({ url }) => url)).size < 2) {
        bad(windows[0].line, `a comparison needs a picture of the real window and an animation; "${windows[0].url}" cannot count as both`);
      }
    }
  }
}

// --------------------------------------------------------------------- hints

export function w01Product(ctx) {
  for (const article of ctx.articles) {
    if (!LEAD_SECTIONS.includes(article.section)) continue;
    const original = originalOf(article);
    const product = original?.parsed.data?.product;
    if (typeof product === 'string' && product !== ctx.release.version) {
      hint(ctx, 'W01-product', original.path, original.parsed.fieldLine('product'), `was checked against ${product}; the current version is ${ctx.release.version}: read it again and update "product"`);
    }
  }
}

/** Days from one YYYY-MM-DD to another. */
export const daysBetween = (from, to) => Math.round((Date.parse(`${to}T00:00:00Z`) - Date.parse(`${from}T00:00:00Z`)) / 86_400_000);

/** The comparisons whose facts were checked 90 days ago or longer. */
export function dueForReview(ctx) {
  return ctx.articles
    .filter((article) => article.section === 'compare')
    .map((article) => ({ article, file: originalOf(article) }))
    .filter(({ file }) => DAY.test(file?.parsed.data?.checked ?? ''))
    .map(({ article, file }) => ({ article, file, checked: file.parsed.data.checked, days: daysBetween(file.parsed.data.checked, ctx.today) }))
    .filter((entry) => entry.days >= REVIEW_DAYS);
}

export function w02Review(ctx) {
  for (const { file, checked, days } of dueForReview(ctx)) {
    // A page that says already that it may be out of date has only one thing left to do.
    const otherwise = file.parsed.data.outdated === true ? '' : ', or set "outdated: true"';
    hint(ctx, 'W02-review', file.path, file.parsed.fieldLine('checked'), `the facts were checked on ${checked}, ${days} days ago; check them again and update "checked"${otherwise}`);
  }
}

// ----------------------------------------------------------------------- run

export const rules = {
  'K01-fields': k01Fields,
  'K02-languages': k02Languages,
  'K03-structure': k03Structure,
  'K04-links': k04Links,
  'K05-alt': k05Alt,
  'K06-sources': k06Sources,
  'K07-duplicate': k07Duplicate,
  'K08-facts': k08Facts,
  'K09-lead': k09Lead,
  'K10-wording': k10Wording,
  'K11-private': k11Private,
  'K12-slug': k12Slug,
  'K13-pictures': k13Pictures,
  'W01-product': w01Product,
  'W02-review': w02Review,
};

/** Runs every rule on a content directory. See loadContent() for the options. */
export function checkContent(dir, options = {}) {
  const ctx = loadContent(dir, options);
  for (const rule of Object.values(rules)) rule(ctx);
  const order = (a, b) => (a.file === b.file ? (a.line ?? 0) - (b.line ?? 0) || a.rule.localeCompare(b.rule) : a.file < b.file ? -1 : 1);
  ctx.errors.sort(order);
  ctx.warnings.sort(order);
  return ctx;
}

/** A path as the messages show it: from the working directory when it is below it. */
export function shown(path, cwd = process.cwd()) {
  const short = relative(cwd, path);
  return short && !short.startsWith('..') ? short : path;
}

export const formatProblem = (problem) => `content-check: ${problem.rule} ${shown(problem.file)}${problem.line ? `:${problem.line}` : ''} ${problem.message}`;

function main() {
  const dir = contentDir(website);
  if (!existsSync(dir)) {
    console.error(`content-check: ${shown(dir)} does not exist`);
    process.exit(2);
  }
  const ctx = checkContent(dir);
  const files = ctx.articles.reduce((sum, article) => sum + article.files.size, 0);
  if (process.argv.includes('--json')) {
    const plain = (list) => list.map((problem) => ({ ...problem, file: shown(problem.file) }));
    console.log(JSON.stringify({ directory: shown(dir), articles: ctx.articles.length, files, errors: plain(ctx.errors), warnings: plain(ctx.warnings) }, null, 2));
  } else {
    for (const problem of [...ctx.errors, ...ctx.warnings]) console.log(formatProblem(problem));
    const counts = `${ctx.articles.length} article${ctx.articles.length === 1 ? '' : 's'}, ${files} file${files === 1 ? '' : 's'}, ${ctx.warnings.length} hint${ctx.warnings.length === 1 ? '' : 's'}`;
    console.log(ctx.errors.length ? `content-check: FAILED, ${ctx.errors.length} error${ctx.errors.length === 1 ? '' : 's'} (${counts})` : `content-check: OK. ${counts}`);
  }
  process.exit(ctx.errors.length ? 1 : 0);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main();
