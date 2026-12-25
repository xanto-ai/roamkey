// The content sections: which articles exist, in which languages, in what
// order, and what stands next to each of them (content-contract.md, sections
// 4 to 6). Every page, list and feed asks this file; nothing else reads the
// collections.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { getCollection } from 'astro:content';
import { LOCALES, absolute, contentPath, getLocale, type ContentRef, type Translator } from '../i18n';
import type { Locale } from '../i18n/locales';
import { anchorsFor, localizeHtml, pictureSize, writtenHeadings } from '../markdown/plugins.mjs';
import { SECTIONS as SECTION_NAMES, contentDir, mediaRegistry } from './content-dir.mjs';
import { SITE_URL } from './site';

export type Section = 'docs' | 'compare' | 'guides' | 'blog' | 'changelog';
export const SECTIONS = SECTION_NAMES as Section[];

/** The sections a feed carries, and the number of entries it holds. */
export const FEED_SECTIONS: Section[] = ['blog', 'changelog'];
export const FEED_SIZE = 20;
/** How many articles the home page lists, and an article's "related" block. */
export const LATEST_SIZE = 3;
export const RELATED_SIZE = 3;

/** schema.org type of an article, by section (contract, section 5). */
export const ARTICLE_TYPE: Record<Section, string> = {
  docs: 'TechArticle',
  guides: 'TechArticle',
  blog: 'BlogPosting',
  changelog: 'BlogPosting',
  compare: 'Article',
};

interface Heading {
  depth: number;
  slug: string;
  text: string;
}

/** One language of an article. */
export interface ArticleVersion {
  locale: Locale;
  title: string;
  description: string;
  coverAlt: string;
  /** As the Markdown renderer left it: markers still in place (see markdown/plugins.mjs). */
  html: string;
  headings: Heading[];
}

/** One article, across its languages. */
export interface Article {
  section: Section;
  /** Address name, the same in every language. */
  slug: string;
  /** `<section>/<address name>`. */
  id: string;
  /** Codes of the languages it exists in, in the order of the language menu. */
  languages: string[];
  /** The original: English, or the first of the languages the article declares. */
  defaultLanguage: string;
  published: string;
  updated: string;
  product?: string;
  order?: number;
  checked?: string;
  outdated: boolean;
  related: string[];
  /** One per heading, the same in every language (from the original's headings). */
  anchors: string[];
  versions: Map<string, ArticleVersion>;
}

export interface Redirect {
  from: string;
  to: string;
  date: string;
}

// The build runs with website/ as the working directory (see i18n/index.ts).
const root = contentDir(process.cwd());

const bySlug = (a: Article, b: Article) => (a.slug < b.slug ? -1 : a.slug > b.slug ? 1 : 0);
/** Newest first; the same day by address name. */
const byDate = (a: Article, b: Article) =>
  a.published === b.published ? bySlug(a, b) || SECTIONS.indexOf(a.section) - SECTIONS.indexOf(b.section) : a.published < b.published ? 1 : -1;
const byOrder = (a: Article, b: Article) => (a.order ?? 0) - (b.order ?? 0) || bySlug(a, b);

async function load(): Promise<Article[]> {
  const articles: Article[] = [];
  for (const section of SECTIONS) {
    // A section without a directory has no articles (and asking Astro for an
    // empty collection prints a warning).
    if (!existsSync(join(root, section))) continue;
    const groups = new Map<string, Map<string, Awaited<ReturnType<typeof getCollection>>[number]>>();
    for (const entry of await getCollection(section)) {
      // The id is "<address name>/<language>".
      const [slug, code] = entry.id.split('/');
      if (!groups.has(slug)) groups.set(slug, new Map());
      groups.get(slug)!.set(code, entry);
    }

    for (const [slug, files] of groups) {
      const id = `${section}/${slug}`;
      // An article for a few languages only names them; the first is its original.
      const own = ([...files.values()][0].data as { languages?: string[] }).languages;
      const declared = own ?? LOCALES.map((l) => l.code);
      const defaultLanguage = own ? own[0] : 'en';
      const original = files.get(defaultLanguage);
      if (!original) {
        throw new Error(`Article ${id} has no ${defaultLanguage}.md, which is its original (run node website/scripts/content-check.mjs)`);
      }
      const data = original.data as {
        published: string;
        updated: string;
        product?: string;
        order?: number;
        checked?: string;
        outdated?: boolean;
        related?: string[];
      };

      const versions = new Map<string, ArticleVersion>();
      // A file whose language the article does not declare is left out;
      // content-check.mjs reports it (K02).
      for (const locale of LOCALES) {
        const file = files.get(locale.code);
        if (!file || !declared.includes(locale.code)) continue;
        if (!file.rendered) throw new Error(`Article ${id} (${locale.code}) was not rendered`);
        const text = file.data as { title: string; description: string; coverAlt: string };
        versions.set(locale.code, {
          locale,
          title: text.title,
          description: text.description,
          coverAlt: text.coverAlt,
          html: file.rendered.html,
          headings: (file.rendered.metadata?.headings ?? []) as Heading[],
        });
      }

      articles.push({
        section,
        slug,
        id,
        languages: [...versions.keys()],
        defaultLanguage,
        published: data.published,
        updated: data.updated,
        product: data.product,
        order: data.order,
        checked: data.checked,
        outdated: data.outdated === true,
        related: data.related ?? [],
        anchors: anchorsFor(writtenHeadings(versions.get(defaultLanguage)!.headings).map((h) => h.text)),
        versions,
      });
    }
  }
  return articles;
}

let loaded: Promise<Article[]> | undefined;
/** Every article. Read once per build. */
export function allArticles(): Promise<Article[]> {
  loaded ??= load();
  return loaded;
}

/** The articles of a section that exist in a language, in the order of its list. */
export function sectionArticles(articles: Article[], section: Section, code: string): Article[] {
  return articles
    .filter((a) => a.section === section && a.languages.includes(code))
    .sort(section === 'docs' ? byOrder : byDate);
}

/** The newest articles outside the documentation, for the home page. */
export function latestArticles(articles: Article[], code: string, count = LATEST_SIZE): Article[] {
  return articles
    .filter((a) => a.section !== 'docs' && a.languages.includes(code))
    .sort(byDate)
    .slice(0, count);
}

/** The entries of a language's feed, newest first. */
export function feedArticles(articles: Article[], code: string): Article[] {
  return articles
    .filter((a) => FEED_SECTIONS.includes(a.section) && a.languages.includes(code))
    .sort(byDate)
    .slice(0, FEED_SIZE);
}

/** The documentation pages before and after one, in the order of the list. */
export function neighbours(articles: Article[], article: Article, code: string): { prev?: Article; next?: Article } {
  if (article.section !== 'docs') return {};
  const list = sectionArticles(articles, 'docs', code);
  const at = list.indexOf(article);
  return { prev: list[at - 1], next: list[at + 1] };
}

/**
 * Up to three articles to read next: the ones the article names, or else the
 * ones around it in the list of its section.
 */
export function relatedArticles(articles: Article[], article: Article, code: string): Article[] {
  if (article.related.length) {
    return article.related
      .map((id) => articles.find((a) => a.id === id && a.languages.includes(code)))
      .filter((a): a is Article => Boolean(a) && a !== article)
      .slice(0, RELATED_SIZE);
  }
  const list = sectionArticles(articles, article.section, code);
  const at = list.indexOf(article);
  const out: Article[] = [];
  for (let step = 1; out.length < RELATED_SIZE && (at - step >= 0 || at + step < list.length); step += 1) {
    if (list[at + step]) out.push(list[at + step]);
    if (out.length < RELATED_SIZE && list[at - step]) out.push(list[at - step]);
  }
  return out;
}

/** The newest change among the articles of a list, or null when it is empty. */
export function newestUpdate(list: Article[]): string | null {
  return list.reduce<string | null>((newest, a) => (newest === null || a.updated > newest ? a.updated : newest), null);
}

/** What the page layout needs to know about an article's page. */
export function articleRef(article: Article): ContentRef {
  return {
    section: article.section,
    slug: article.slug,
    languages: article.languages,
    defaultLanguage: article.defaultLanguage,
    updated: article.updated,
  };
}

/** The same for the list of a section; `updated` is the newest article's, or the fallback. */
export function sectionRef(section: Section, list: Article[], fallback: string): ContentRef {
  return {
    section,
    languages: LOCALES.map((l) => l.code),
    defaultLanguage: 'en',
    updated: newestUpdate(list) ?? fallback,
  };
}

/** Address of an article's sharing picture, drawn by scripts/og.mjs. */
export function coverUrl(article: Article, code: string): string {
  return `${SITE_URL}/og/${article.section}/${article.slug}.${code}.png`;
}

export interface RenderedArticle {
  /** The text, ready for the page. */
  body: string;
  /** The footnote list (`[data-sources]`), or an empty string. */
  sources: string;
  /** The second-level headings, for the table of contents. */
  toc: { text: string; anchor: string }[];
}

/** What the page needs of an entry of the registry content/media.json (media-contract.md, section 2). */
interface PictureEntry {
  name: string;
  address: string;
  kind: 'window' | 'drawing';
  animated: boolean;
  languages: 'all' | 'en-zh' | 'none';
  scale: number;
}

/**
 * What a page shows for the picture addresses of an article: the file of the
 * page's language, its still for readers who asked for less motion, and the
 * size on the page. The registry and the files are read for every page, so a
 * change to them shows at once, in the development server too.
 */
function picturesFor(locale: Locale) {
  const file = mediaRegistry(root, process.cwd());
  const entries = existsSync(file) ? (JSON.parse(readFileSync(file, 'utf8')) as { pictures: PictureEntry[] }).pictures : [];
  return (address: string) => {
    const entry = entries.find((candidate) => candidate.address === address);
    if (!entry) return null;
    const set = { all: `.${locale.code}`, 'en-zh': `.${locale.media}`, none: '' }[entry.languages];
    const src = `/media/${entry.name}${set}.webp`;
    const size = pictureSize(join(process.cwd(), 'public', src));
    return {
      name: entry.name,
      kind: entry.kind,
      src,
      still: entry.animated ? `/media/${entry.name}${set}.jpg` : null,
      width: size && Math.round(size.width / entry.scale),
      height: size && Math.round(size.height / entry.scale),
    };
  };
}

/** The HTML of an article in one language, with links, anchors and labels filled in. */
export function renderArticle(article: Article, tr: Translator): RenderedArticle {
  const version = article.versions.get(tr.locale.code);
  if (!version) throw new Error(`Article ${article.id} does not exist in ${tr.locale.code}`);
  const html = localizeHtml(version.html, {
    prefix: tr.locale.prefix ? `/${tr.locale.prefix}` : '',
    anchors: article.anchors,
    sources: tr.plain('content.article.sources'),
    backLabel: (reference: string) => tr.plain('content.article.backToRef', { n: reference }),
    picture: picturesFor(tr.locale),
    illustration: tr.plain('content.article.illustration'),
  });
  // The renderer puts the footnotes last, in a section of their own. Articles
  // contain no HTML of their own, so this text cannot occur anywhere else.
  const cut = html.indexOf('<section data-footnotes');
  const toc = writtenHeadings(version.headings)
    .map((heading, index) => ({ depth: heading.depth, text: heading.text, anchor: article.anchors[index] }))
    .filter((heading) => heading.depth === 2 && heading.anchor)
    .map(({ text, anchor }) => ({ text, anchor }));
  return {
    body: cut === -1 ? html : html.slice(0, cut),
    sources: cut === -1 ? '' : html.slice(cut),
    toc,
  };
}

// ---------------------------------------------------------------- redirects

let redirects: Redirect[] | undefined;
/** Old addresses and where they lead now (`redirects.json`), without language prefix. */
export function allRedirects(): Redirect[] {
  if (!redirects) {
    const file = join(root, 'redirects.json');
    redirects = existsSync(file) ? (JSON.parse(readFileSync(file, 'utf8')) as Redirect[]) : [];
  }
  return redirects;
}

/** `/guides/name/` → `guides/name`, with the language prefix in front. */
export function redirectSlug(locale: Locale, path: string): string {
  return [locale.prefix, ...path.split('/').filter(Boolean)].filter(Boolean).join('/');
}

/**
 * The address a redirect leads to in one language, or null when the target is
 * an article that does not exist in that language.
 */
export function redirectTarget(articles: Article[], locale: Locale, to: string): string | null {
  const [section, slug] = to.split('/').filter(Boolean);
  if (SECTIONS.includes(section as Section) && slug) {
    const article = articles.find((a) => a.section === section && a.slug === slug);
    if (!article || !article.languages.includes(locale.code)) return null;
  }
  return `/${redirectSlug(locale, to)}/`;
}

export { absolute, contentPath, getLocale };
