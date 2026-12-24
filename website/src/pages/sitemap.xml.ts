// /sitemap.xml: the 5 indexable pages × 18 languages, the list of every
// content section in every language and every article in each of its
// languages. Each entry has the day it last changed and its language versions
// (site-contract.md, section 7; content-contract.md, section 6). The pages at
// old addresses (redirects.json) are not listed.
import type { APIRoute } from 'astro';
import { SECTIONS, allArticles, articleRef, sectionArticles, sectionRef } from '../data/content';
import {
  INDEXABLE_PAGES,
  LOCALES,
  absolute,
  alternates,
  contentAlternates,
  contentPath,
  getLocale,
  lastModified,
  pagePath,
  type Alternate,
} from '../i18n';

const xml = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function entry(loc: string, lastmod: string, versions: Alternate[]): string {
  return [
    '  <url>',
    `    <loc>${xml(loc)}</loc>`,
    `    <lastmod>${lastmod}</lastmod>`,
    ...versions.map((v) => `    <xhtml:link rel="alternate" hreflang="${xml(v.hreflang)}" href="${xml(v.href)}"/>`),
    '  </url>',
  ].join('\n');
}

export const GET = (async () => {
  const entries: string[] = [];
  for (const page of INDEXABLE_PAGES) {
    const versions = alternates(page);
    for (const locale of LOCALES) {
      entries.push(entry(absolute(pagePath(locale, page)), lastModified(locale, page), versions));
    }
  }

  const articles = await allArticles();
  for (const section of SECTIONS) {
    for (const locale of LOCALES) {
      // The newest change among its articles; an empty list changed when its
      // texts did.
      const ref = sectionRef(section, sectionArticles(articles, section, locale.code), lastModified(locale, 'section'));
      entries.push(entry(absolute(contentPath(locale, section)), ref.updated, contentAlternates(ref)));
    }
  }
  for (const article of articles) {
    const versions = contentAlternates(articleRef(article));
    for (const code of article.languages) {
      entries.push(entry(absolute(contentPath(getLocale(code), article.section, article.slug)), article.updated, versions));
    }
  }

  const body = [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">',
    ...entries,
    '</urlset>',
    '',
  ].join('\n');

  return new Response(body, { headers: { 'Content-Type': 'application/xml; charset=utf-8' } });
}) satisfies APIRoute;
