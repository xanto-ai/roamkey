// What the site adds to Astro's Markdown rendering of the articles in
// website/content (content-contract.md, sections 3 and 4).
//
// Two steps, because Astro keeps the HTML of a Markdown file until the file
// changes, and a translation's anchors depend on another file (the original):
//
//   1. hastPlugins()   runs once per file, inside the Markdown renderer. What
//                      it writes depends on that file alone: `rel` on links
//                      that leave the site, a scrolling frame around tables
//                      (and a plain cell for an empty header cell), sizes on
//                      pictures, and markers where step 2 fills in
//                      what depends on the language of the page.
//   2. localizeHtml()  runs once per page, in PageArticle.astro. It replaces
//                      the markers: the language prefix of links inside the
//                      site, the anchors of the headings (taken from the
//                      original, so all languages share them), the language
//                      set of the demo pictures (".en." or ".zh."), the
//                      heading of the footnote list and the labels of its
//                      back links.
//
// The markers are private-use characters, which no article contains
// (scripts/content-check.mjs refuses them), so replacing them is plain text
// replacement and never touches what the author wrote.
//
// This file has no dependencies and is imported from three places: by
// astro.config.mjs, by the page components, and by scripts/content-check.mjs,
// which must compute the same anchors as the build.

import { closeSync, openSync, readSync } from 'node:fs';
import { join } from 'node:path';

const OPEN = '';
const CLOSE = '';

/** In front of every address inside the site: replaced by "" or "/<prefix>". */
export const PREFIX_MARK = `${OPEN}p${CLOSE}`;
/** The heading of the footnote list. */
export const SOURCES_MARK = `${OPEN}s${CLOSE}`;
/**
 * In the address of a demo picture, in place of the "en" of "/media/name.en.webp":
 * replaced by the picture set of the page's language.
 */
export const PICTURE_MARK = `${OPEN}m${CLOSE}`;
const PICTURE_ADDRESS = /^(\/media\/[A-Za-z0-9-]+)\.en\.([A-Za-z0-9]+)$/;
const PICTURE_MARKED = new RegExp(`/media/([A-Za-z0-9-]+)\\.${PICTURE_MARK}\\.`, 'g');
const headingMark = (index) => `${OPEN}h${index}${CLOSE}`;
const HEADING_MARK = new RegExp(`${OPEN}h(\\d+)${CLOSE}`, 'g');
const BACK_MARK = new RegExp(`${OPEN}b(\\d+(?:-\\d+)?)${CLOSE}`, 'g');

/** True when a text contains one of the markers; articles must not. */
export const hasMarker = (text) => text.includes(OPEN) || text.includes(CLOSE);

/**
 * Parser settings shared by the build and by content-check.mjs. GFM (tables,
 * footnotes) and smart punctuation are Astro's defaults; written out here so
 * the check parses exactly what the build renders.
 */
export const MARKDOWN_FEATURES = {
  gfm: { footnotes: { label: SOURCES_MARK, backLabel: `${OPEN}b{reference}${CLOSE}` } },
  smartPunctuation: true,
};

/** The id the Markdown renderer gives the heading of the footnote list. */
export const FOOTNOTE_HEADING_ID = 'footnote-label';

// Ids the page itself uses; an anchor must not take one of them.
const RESERVED_IDS = new Set(['main', FOOTNOTE_HEADING_ID]);

// ------------------------------------------------------------------ anchors

/**
 * The anchor for a heading text: lower case, letters and digits of any script
 * kept, everything else turned into single hyphens.
 */
export function slugify(text) {
  return text
    .normalize('NFKC')
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\p{M}]+/gu, '-')
    .replace(/^-+|-+$/g, '');
}

/**
 * The anchors of an article, one per heading, in order. `texts` are the
 * heading texts of the original (English unless the article says otherwise);
 * every language version uses this same list by position.
 */
export function anchorsFor(texts) {
  const used = new Set(RESERVED_IDS);
  return texts.map((text, index) => {
    const base = slugify(text) || `section-${index + 1}`;
    let anchor = base;
    for (let n = 2; used.has(anchor) || anchor.startsWith('user-content-'); n += 1) anchor = `${base}-${n}`;
    used.add(anchor);
    return anchor;
  });
}

/**
 * The headings an article wrote, from the list Astro returns for a rendered
 * file (the heading of the footnote list is the renderer's, not the author's).
 */
export function writtenHeadings(headings) {
  return headings.filter((heading) => new RegExp(`^${OPEN}h\\d+${CLOSE}$`).test(heading.slug));
}

// ------------------------------------------------------------------ links

/**
 * What kind of address a link has.
 *   inside    "/docs/x/" or "/docs/x/#anchor": a page of this site
 *   fragment  "#anchor": a place on the same page
 *   outside   "https://…"
 *   other     anything else (mailto:, http:, relative paths, "//host")
 */
export function linkKind(url) {
  if (url.startsWith('#')) return 'fragment';
  if (url.startsWith('/') && !url.startsWith('//')) return 'inside';
  if (/^https:\/\//i.test(url)) return 'outside';
  return 'other';
}

// ----------------------------------------------------------------- pictures

/** Width and height of a JPEG, PNG or WebP file, or null when unreadable. */
export function pictureSize(file) {
  let fd;
  try {
    fd = openSync(file, 'r');
    const head = Buffer.alloc(64 * 1024);
    const length = readSync(fd, head, 0, head.length, 0);
    const bytes = head.subarray(0, length);
    if (bytes.subarray(1, 4).toString('latin1') === 'PNG') {
      return { width: bytes.readUInt32BE(16), height: bytes.readUInt32BE(20) };
    }
    if (bytes.subarray(0, 4).toString('latin1') === 'RIFF' && bytes.subarray(8, 12).toString('latin1') === 'WEBP') {
      const kind = bytes.subarray(12, 16).toString('latin1');
      if (kind === 'VP8X') return { width: 1 + bytes.readUIntLE(24, 3), height: 1 + bytes.readUIntLE(27, 3) };
      if (kind === 'VP8 ') return { width: bytes.readUInt16LE(26) & 0x3fff, height: bytes.readUInt16LE(28) & 0x3fff };
      if (kind === 'VP8L') {
        const bits = bytes.readUInt32LE(21);
        return { width: 1 + (bits & 0x3fff), height: 1 + ((bits >> 14) & 0x3fff) };
      }
      return null;
    }
    if (bytes[0] === 0xff && bytes[1] === 0xd8) {
      // JPEG: walk the segments to the first start-of-frame.
      let at = 2;
      while (at + 9 < bytes.length) {
        if (bytes[at] !== 0xff) return null;
        const marker = bytes[at + 1];
        const size = bytes.readUInt16BE(at + 2);
        if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8 && marker !== 0xcc) {
          return { width: bytes.readUInt16BE(at + 7), height: bytes.readUInt16BE(at + 5) };
        }
        at += 2 + size;
      }
    }
    return null;
  } catch {
    return null;
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

// ------------------------------------------------------- step 1: per file

/**
 * The plugins for the Markdown renderer.
 * `publicDir` is website/public: pictures are measured there.
 */
export function hastPlugins({ publicDir }) {
  const sizes = new Map();
  const sizeOf = (src) => {
    if (!sizes.has(src)) sizes.set(src, pictureSize(join(publicDir, decodeURIComponent(src))));
    return sizes.get(src);
  };

  // A function, so that every file starts counting its headings at 0.
  return [
    () => {
      let headings = 0;
      return {
        name: 'roamkey-article',
        element: [
          {
            filter: ['h1', 'h2', 'h3', 'h4', 'h5', 'h6'],
            visit(node, ctx) {
              if (node.properties?.id === FOOTNOTE_HEADING_ID) {
                // Shown as the "Sources" heading, not only read out.
                ctx.setProperty(node, 'className', null);
                return;
              }
              // Astro keeps an id that is already there and reports it as the
              // heading's slug, which is how the page finds the marker again.
              ctx.setProperty(node, 'id', headingMark(headings));
              headings += 1;
            },
          },
          {
            filter: ['a'],
            visit(node, ctx) {
              const href = node.properties?.href;
              if (typeof href !== 'string') return;
              const kind = linkKind(href);
              if (kind === 'inside') ctx.setProperty(node, 'href', PREFIX_MARK + href);
              // A source is a reference, so no "nofollow"; "noopener" only
              // keeps the other site from reaching back into this page.
              else if (kind === 'outside') ctx.setProperty(node, 'rel', 'noopener');
            },
          },
          {
            filter: ['table'],
            visit(node, ctx) {
              // A wide table scrolls inside its frame instead of widening the
              // page; the frame takes the focus so the keyboard can scroll it.
              ctx.wrapNode(node, {
                type: 'element',
                tagName: 'div',
                properties: { className: ['table-scroll'], tabIndex: 0 },
                children: [],
              });
            },
          },
          {
            filter: ['th'],
            visit(node, ctx) {
              // The corner of a comparison table ("| | RoamKey | Other |") has
              // nothing to say: an empty header cell is announced as a header
              // without a name, a plain cell is not.
              if (ctx.textContent(node).trim() === '' && (node.children ?? []).every((child) => child.type === 'text')) {
                ctx.replaceNode(node, { type: 'element', tagName: 'td', properties: {}, children: [] });
              }
            },
          },
          {
            filter: ['img'],
            visit(node, ctx) {
              const src = node.properties?.src;
              if (typeof src !== 'string' || !src.startsWith('/')) return;
              // The size keeps the text from jumping when the picture arrives.
              // It is measured on the file the article names; the same picture
              // in another language has the same size.
              const size = sizeOf(src);
              if (size) {
                ctx.setProperty(node, 'width', size.width);
                ctx.setProperty(node, 'height', size.height);
              }
              ctx.setProperty(node, 'loading', 'lazy');
              ctx.setProperty(node, 'decoding', 'async');
              // An article names the English demo picture in every language
              // (translations keep the addresses); which language's picture a
              // page shows is decided for the page, in step 2.
              const demo = src.match(PICTURE_ADDRESS);
              if (demo) ctx.setProperty(node, 'src', `${demo[1]}.${PICTURE_MARK}.${demo[2]}`);
            },
          },
          {
            filter: ['section'],
            visit(node, ctx) {
              if (node.properties && 'dataFootnotes' in node.properties) ctx.setProperty(node, 'dataSources', '');
            },
          },
        ],
      };
    },
  ];
}

// ------------------------------------------------------- step 2: per page

const escapeHtml = (text) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/**
 * Fills in the markers of step 1 for one page.
 *   prefix     "" for English, "/zh-hans" and so on for the others
 *   anchors    anchorsFor() of the original's headings
 *   sources    the heading of the footnote list, in the page's language
 *   backLabel  (reference) => the label of a footnote's back link
 *   pictureSet (name) => "en" or the set of the page's language ("zh"), for
 *              the demo picture /media/<name>.en.<type>; English when left out
 */
export function localizeHtml(html, { prefix, anchors, sources, backLabel, pictureSet = () => 'en' }) {
  return html
    .replace(PICTURE_MARKED, (_, name) => `/media/${name}.${pictureSet(name)}.`)
    .replaceAll(PREFIX_MARK, prefix)
    .replace(HEADING_MARK, (_, index) => anchors[Number(index)] ?? `section-${Number(index) + 1}`)
    .replaceAll(SOURCES_MARK, escapeHtml(sources))
    .replace(BACK_MARK, (_, reference) => escapeHtml(backLabel(reference)));
}
