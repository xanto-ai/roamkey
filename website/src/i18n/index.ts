// Texts, addresses and language versions.
//
// Every text of the site is in strings/<code>.json; strings/en.json is the
// original. A text may contain these placeholders, written as {name}:
//
//   {version}        current public version, from data/release.json
//   {date}           its release date, written the way the language writes dates
//   {updated}        the date the page last changed
//   {publisher}      the publisher's name as this language writes it
//   {publisherFull}  the same, with the original name in brackets where they differ
//   {email}          the contact address
//   {homeUrl} {downloadUrl} {factsUrl} {faqUrl} {privacyUrl}
//                    the page in the language of the text
//   {englishUrl}     the English version of the page being shown
//   {day} {product} {n}
//                    filled in by the component that shows the text: a date
//                    written the way the language writes dates, the product
//                    version an article was written for, a footnote number
//   {checksumsUrl}   the checksum file of the current version
//   any key of LINKS in data/site.ts ({repoUrl}, {guideUrl}, …)
//
// One placeholder is not filled in here:
//
//   {name}           the name of a computer in the demo on the home page. The
//                    demo's script fills it in while it runs, so the built page
//                    still contains "{name}". Only the texts listed in
//                    RUNTIME_PLACEHOLDERS below may use it.
//
// The only HTML allowed in a text is <a>, <strong>, <code> and <kbd>.
// scripts/check.mjs compares every language with English key by key.

import { execFileSync } from 'node:child_process';
import release from '../data/release.json';
import {
  CONTACT_EMAIL,
  LINKS,
  MEDIA,
  PUBLISHER_LATIN,
  PUBLISHER_NATIVE,
  SITE_URL,
  type MediaName,
} from '../data/site';
import {
  DEFAULT_LOCALE,
  INDEXABLE_PAGES,
  LOCALES,
  PAGE_SLUG,
  getLocale,
  type Locale,
  type PageId,
  type PageKind,
} from './locales';

type Tree = { [key: string]: string | string[] | Tree };
type Flat = Map<string, string>;

const files = import.meta.glob<Tree>('./strings/*.json', { eager: true, import: 'default' });

function flatten(tree: Tree, prefix = '', out: Flat = new Map()): Flat {
  for (const [key, value] of Object.entries(tree)) {
    if (key === '_keep') continue;
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === 'string') out.set(path, value);
    else if (value && !Array.isArray(value)) flatten(value, path, out);
  }
  return out;
}

const tables = new Map<string, Flat>();
for (const [path, tree] of Object.entries(files)) {
  const code = path.replace(/^.*\/([^/]+)\.json$/, '$1');
  tables.set(code, flatten(tree));
}

const english = tables.get(DEFAULT_LOCALE.code);
if (!english) throw new Error('src/i18n/strings/en.json is missing');

const warned = new Set<string>();
function warnOnce(id: string, message: string): void {
  if (warned.has(id)) return;
  warned.add(id);
  console.warn(`[i18n] ${message}`);
}

/** True when the language has its own text file (otherwise it shows English). */
export function hasOwnTexts(code: string): boolean {
  return tables.has(code);
}

function lookup(code: string, key: string): string {
  const table = tables.get(code);
  if (!table) {
    warnOnce(
      `file:${code}`,
      `strings/${code}.json does not exist yet: the "${code}" pages are built with the English text. scripts/check.mjs reports this as an error.`,
    );
  } else {
    const own = table.get(key);
    if (own !== undefined) return own;
    warnOnce(`key:${code}:${key}`, `strings/${code}.json has no "${key}": using the English text.`);
  }
  const fallback = english!.get(key);
  if (fallback === undefined) throw new Error(`Unknown text key "${key}"`);
  return fallback;
}

// ---------------------------------------------------------------- addresses

/** Address of a page, e.g. `/zh-hans/download/`. English is at the root. */
export function pagePath(locale: Locale, page: PageId): string {
  if (page === 'notfound' && !locale.prefix) return '/404.html';
  const parts = [locale.prefix, PAGE_SLUG[page]].filter(Boolean);
  return parts.length ? `/${parts.join('/')}/` : '/';
}

export function absolute(path: string): string {
  return new URL(path, SITE_URL).href;
}

/**
 * Address of a content page: the list of a section, or one article of it.
 * Section and address name are the same in every language.
 */
export function contentPath(locale: Locale, section: string, slug?: string): string {
  return `/${[locale.prefix, section, slug].filter(Boolean).join('/')}/`;
}

/** Which content page is being shown (data/content.ts builds these). */
export interface ContentRef {
  section: string;
  /** Address name of the article; absent on the list page of a section. */
  slug?: string;
  /** Codes of the languages the page exists in: an article may declare fewer than 18. */
  languages: string[];
  /** The language the default version (`x-default`) points to. */
  defaultLanguage: string;
  /** The day the page last changed (YYYY-MM-DD). */
  updated: string;
}

export interface Alternate {
  hreflang: string;
  href: string;
}

/** The 18 language versions of a page (itself included) and the default one. */
export function alternates(page: PageId): Alternate[] {
  const list = LOCALES.map((l) => ({ hreflang: l.hreflang, href: absolute(pagePath(l, page)) }));
  list.push({ hreflang: 'x-default', href: absolute(pagePath(DEFAULT_LOCALE, page)) });
  return list;
}

/** The language versions of a content page and its default one. */
export function contentAlternates(content: ContentRef): Alternate[] {
  const list = LOCALES.filter((l) => content.languages.includes(l.code)).map((l) => ({
    hreflang: l.hreflang,
    href: absolute(contentPath(l, content.section, content.slug)),
  }));
  list.push({
    hreflang: 'x-default',
    href: absolute(contentPath(getLocale(content.defaultLanguage), content.section, content.slug)),
  });
  return list;
}

// -------------------------------------------------------------------- dates

export function formatDate(iso: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale.dateTag, {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
    timeZone: 'UTC',
  }).format(new Date(`${iso}T00:00:00Z`));
}

export function formatSize(bytes: number, locale: Locale): string {
  return new Intl.NumberFormat(locale.dateTag, {
    style: 'unit',
    unit: 'megabyte',
    maximumFractionDigits: 1,
  }).format(bytes / 1_000_000);
}

const buildDate = new Date().toISOString().slice(0, 10);
const gitDates = new Map<string, string | null>();

function gitDate(path: string): string | null {
  if (!gitDates.has(path)) {
    let date: string | null = null;
    try {
      // The build runs with website/ as the working directory.
      const out = execFileSync('git', ['log', '-1', '--format=%cI', '--', path], {
        cwd: process.cwd(),
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'ignore'],
      }).trim();
      if (out) date = new Date(out).toISOString().slice(0, 10);
    } catch {
      date = null;
    }
    gitDates.set(path, date);
  }
  return gitDates.get(path) ?? null;
}

const PAGE_SOURCES: Record<PageId, string[]> = {
  home: ['src/components/PageHome.astro', 'src/data/release.json', 'src/data/support.ts'],
  download: ['src/components/PageDownload.astro', 'src/data/release.json'],
  facts: ['src/components/PageFacts.astro', 'src/data/release.json', 'src/data/support.ts'],
  faq: ['src/components/PageFaq.astro'],
  privacy: ['src/components/PagePrivacy.astro'],
  notfound: ['src/components/PageNotFound.astro'],
};

/**
 * The day a page last changed (YYYY-MM-DD): the newest commit that touched its
 * text file, its component or the data it shows. Files that are not committed
 * yet count as changed on the day of the build.
 */
export function lastModified(locale: Locale, page: PageId | 'section'): string {
  const textFile = `src/i18n/strings/${hasOwnTexts(locale.code) ? locale.code : 'en'}.json`;
  // The list of a section that has no article yet: its texts and its component.
  const sources = page === 'section' ? ['src/components/PageSection.astro'] : PAGE_SOURCES[page];
  let newest = '';
  for (const path of [textFile, ...sources]) {
    const date = gitDate(path);
    if (date === null) return buildDate;
    if (date > newest) newest = date;
  }
  return newest || buildDate;
}

// -------------------------------------------------------------------- texts

export function publisherName(locale: Locale): string {
  return locale.chinese ? PUBLISHER_NATIVE : PUBLISHER_LATIN;
}

export function publisherFull(locale: Locale): string {
  return locale.chinese ? PUBLISHER_NATIVE : `${PUBLISHER_LATIN} (${PUBLISHER_NATIVE})`;
}

export interface Translator {
  locale: Locale;
  page: PageKind;
  /** Set on the pages of the content sections. */
  content?: ContentRef;
  /** The text for `key`, placeholders filled in. May contain the allowed HTML. */
  t(key: string, extra?: Record<string, string>): string;
  /** The text with its HTML removed, for attributes and structured data. */
  plain(key: string, extra?: Record<string, string>): string;
  /** Address of another page in this language. */
  url(page: PageId, hash?: string): string;
  /** Address of a section's list, or of one of its articles, in this language. */
  section(section: string, slug?: string): string;
  /**
   * Address of the page being shown, in another language. An article that
   * does not exist in that language leads to the list of its section there.
   */
  here(other: Locale): string;
  /** The language versions of the page being shown, and the default one. */
  versions(): Alternate[];
}

export function stripTags(html: string): string {
  return html
    .replace(/<[^>]+>/g, '')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&nbsp;/g, ' ');
}

/**
 * Placeholders that a script in the browser fills in, and the texts that may
 * use each of them. The build leaves them in the text as they are.
 */
const RUNTIME_PLACEHOLDERS = new Map<string, readonly string[]>([
  ['name', ['home.demo.status.on', 'home.demo.status.copied', 'home.demo.status.pasted']],
]);

export function useTranslations(code: string, page: PageKind, content?: ContentRef): Translator {
  const locale = getLocale(code);
  const url = (target: PageId, hash?: string) => pagePath(locale, target) + (hash ? `#${hash}` : '');
  if ((page === 'section' || page === 'article') !== Boolean(content)) {
    throw new Error(`useTranslations: a "${page}" page ${content ? 'takes no' : 'needs a'} content reference`);
  }
  const here = (other: Locale): string => {
    if (!content) return pagePath(other, page as PageId);
    const exists = !content.slug || content.languages.includes(other.code);
    return contentPath(other, content.section, exists ? content.slug : undefined);
  };

  const values: Record<string, string> = {
    ...LINKS,
    version: release.version,
    checksumsUrl: release.checksumsUrl,
    date: formatDate(release.date, locale),
    updated: formatDate(content ? content.updated : lastModified(locale, page as PageId), locale),
    publisher: publisherName(locale),
    publisherFull: publisherFull(locale),
    email: CONTACT_EMAIL,
    homeUrl: url('home'),
    downloadUrl: url('download'),
    factsUrl: url('facts'),
    faqUrl: url('faq'),
    privacyUrl: url('privacy'),
    englishUrl: here(DEFAULT_LOCALE),
  };

  const t = (key: string, extra?: Record<string, string>): string =>
    lookup(code, key).replace(/\{([A-Za-z][A-Za-z0-9]*)\}/g, (placeholder, name: string) => {
      const value = extra?.[name] ?? values[name];
      if (value !== undefined) return value;
      const allowedIn = RUNTIME_PLACEHOLDERS.get(name);
      if (allowedIn?.includes(key)) return placeholder;
      if (allowedIn) {
        throw new Error(
          `Text "${key}" (${code}) uses {${name}}, which is filled in by the browser and allowed only in ${allowedIn.join(', ')}`,
        );
      }
      throw new Error(`Text "${key}" (${code}) uses the unknown placeholder {${name}}`);
    });

  return {
    locale,
    page,
    content,
    t,
    plain: (key, extra) => stripTags(t(key, extra)),
    url,
    section: (section, slug) => contentPath(locale, section, slug),
    here,
    versions: () => (content ? contentAlternates(content) : alternates(page as PageId)),
  };
}

// -------------------------------------------------------------------- media

export interface Picture {
  still: string;
  /** A smaller still for the first screen (only the hero has one). */
  first?: string;
  animation: string;
  width: number;
  height: number;
}

/** A demo picture in the language's set (English unless a Chinese one exists). */
export function picture(locale: Locale, name: MediaName): Picture {
  const info = MEDIA[name];
  const base = info.localized ? `/media/${name}.${locale.media}` : `/media/${name}`;
  const first = 'first' in info && info.first ? `/first/${name}.${locale.media}.webp` : undefined;
  return { still: `${base}.jpg`, first, animation: `${base}.webp`, width: info.width, height: info.height };
}

export { INDEXABLE_PAGES, LOCALES, DEFAULT_LOCALE, getLocale };
