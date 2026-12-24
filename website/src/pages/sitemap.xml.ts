// /sitemap.xml: the 5 indexable pages × 18 languages, each with the day it last
// changed and its 18 + 1 language versions (site-contract.md, section 7).
import type { APIRoute } from 'astro';
import { INDEXABLE_PAGES, LOCALES, absolute, alternates, lastModified, pagePath } from '../i18n';

const xml = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

export const GET = (() => {
  const entries: string[] = [];
  for (const page of INDEXABLE_PAGES) {
    const links = alternates(page)
      .map(
        (v) =>
          `    <xhtml:link rel="alternate" hreflang="${xml(v.hreflang)}" href="${xml(v.href)}"/>`,
      )
      .join('\n');
    for (const locale of LOCALES) {
      entries.push(
        [
          '  <url>',
          `    <loc>${xml(absolute(pagePath(locale, page)))}</loc>`,
          `    <lastmod>${lastModified(locale, page)}</lastmod>`,
          links,
          '  </url>',
        ].join('\n'),
      );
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
