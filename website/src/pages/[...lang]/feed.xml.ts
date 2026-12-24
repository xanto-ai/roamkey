// /feed.xml and /<prefix>/feed.xml: one Atom 1.0 feed per language with the
// 20 newest articles of the blog and the changelog in that language
// (content-contract.md, section 6). Written by hand; a feed is a short file.
import type { APIRoute } from 'astro';
import { allArticles, feedArticles, newestUpdate } from '../../data/content';
import { SITE_URL } from '../../data/site';
import { LOCALES, absolute, contentPath, lastModified, pagePath, useTranslations } from '../../i18n';

export function getStaticPaths() {
  return LOCALES.map((locale) => ({ params: { lang: locale.prefix || undefined }, props: { locale: locale.code } }));
}

const xml = (text: string) =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
// Articles carry a day, a feed wants a moment: the start of that day, UTC.
const moment = (day: string) => `${day}T00:00:00Z`;

export const GET = (async ({ props }) => {
  const tr = useTranslations(props.locale as string, 'home');
  const { locale } = tr;
  const home = absolute(pagePath(locale, 'home'));
  const self = `${home}feed.xml`;
  const articles = feedArticles(await allArticles(), locale.code);
  const author = xml(tr.plain('content.team'));

  const entries = articles.map((article) => {
    const version = article.versions.get(locale.code)!;
    const url = xml(absolute(contentPath(locale, article.section, article.slug)));
    return [
      '  <entry>',
      `    <title>${xml(version.title)}</title>`,
      `    <id>${url}</id>`,
      `    <link rel="alternate" type="text/html" href="${url}"/>`,
      `    <published>${moment(article.published)}</published>`,
      `    <updated>${moment(article.updated)}</updated>`,
      `    <summary>${xml(version.description)}</summary>`,
      `    <author><name>${author}</name><uri>${SITE_URL}/</uri></author>`,
      `    <category term="${article.section}" label="${xml(tr.plain(`content.sections.${article.section}.name`))}"/>`,
      '  </entry>',
    ].join('\n');
  });

  const body = [
    '<?xml version="1.0" encoding="UTF-8"?>',
    `<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="${locale.hreflang}">`,
    `  <title>${xml(tr.plain('content.feed.title'))}</title>`,
    `  <subtitle>${xml(tr.plain('content.feed.subtitle'))}</subtitle>`,
    `  <id>${xml(self)}</id>`,
    // An empty feed last changed when its texts did.
    `  <updated>${moment(newestUpdate(articles) ?? lastModified(locale, 'section'))}</updated>`,
    `  <link rel="self" type="application/atom+xml" href="${xml(self)}"/>`,
    `  <link rel="alternate" type="text/html" href="${xml(absolute(contentPath(locale, 'blog')))}"/>`,
    `  <author><name>${author}</name><uri>${SITE_URL}/</uri></author>`,
    `  <icon>${SITE_URL}/favicon.svg</icon>`,
    ...entries,
    '</feed>',
    '',
  ].join('\n');

  return new Response(body, { headers: { 'Content-Type': 'application/atom+xml; charset=utf-8' } });
}) satisfies APIRoute;
