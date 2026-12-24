// /llms.txt: a plain-text outline of the site in the llmstxt.org format, in
// English. A title, a one-sentence summary in a block quote, then sections of
// links, each with one line of description. Version and addresses come from
// data/release.json, like everywhere else.
import type { APIRoute } from 'astro';
import { SECTIONS, allArticles, sectionArticles } from '../data/content';
import release from '../data/release.json';
import { LICENSE_ID, LINKS, PRODUCT, REPO_URL } from '../data/site';
import { DEFAULT_LOCALE, LOCALES, absolute, contentPath, pagePath, useTranslations } from '../i18n';

// One sentence, in English like the rest of this file.
const SUMMARY =
  'RoamKey is a free, open-source software KVM that shares one keyboard and mouse, along with clipboard text and files, between the macOS, Windows and Linux computers on your desk over the local network.';

export const GET = (async () => {
  const en = DEFAULT_LOCALE;
  const tr = useTranslations(en.code, 'home');
  const page = (id: Parameters<typeof pagePath>[1]) => absolute(pagePath(en, id));

  // The articles, by section, in English: title, address, summary.
  const articles = await allArticles();
  const content: string[] = [];
  for (const section of SECTIONS) {
    const list = sectionArticles(articles, section, en.code);
    if (list.length === 0) continue;
    content.push(`## ${tr.plain(`content.sections.${section}.name`)}`, '');
    for (const article of list) {
      const version = article.versions.get(en.code)!;
      content.push(`- [${version.title}](${absolute(contentPath(en, section, article.slug))}): ${version.description}`);
    }
    content.push('');
  }

  const lines = [
    `# ${PRODUCT}`,
    '',
    `> ${SUMMARY}`,
    '',
    `${tr.plain('facts.price.text')} ${tr.plain('facts.network.text')} ${tr.plain('facts.limits.connect')}`,
    '',
    '## Pages',
    '',
    `- [Home](${page('home')}): what RoamKey does, how to start in three steps, what works on which system.`,
    `- [Download](${page('download')}): installers for macOS and Windows, build instructions for Linux, install and upgrade notes, checksums.`,
    `- [Product facts](${page('facts')}): one page of facts to quote: supported systems and limits, version, license, price, security, origin.`,
    `- [FAQ](${page('faq')}): Wi-Fi and delay, encryption, what leaves the local network, Wayland and X11, sleep and wake, modifier keys, several monitors, related projects.`,
    `- [Privacy](${page('privacy')}): what this website records and for how long.`,
    '',
    ...content,
    '## Current version',
    '',
    `- Version: ${release.version}, released ${release.date}`,
    `- [macOS installer](${release.assets.macos.url}): ${tr.plain('download.button.macosNeeds')}.`,
    `- [Windows installer](${release.assets.windows.url}): ${tr.plain('download.button.windowsNeeds')}.`,
    `- Linux: built from source, see the [download page](${page('download')}#linux).`,
    `- [All releases](${release.releasesUrl}): earlier versions and checksums.`,
    '',
    '## License and source',
    '',
    `- License: ${LICENSE_ID}. ${PRODUCT} is free; there is no paid tier and no account.`,
    `- [Source code](${REPO_URL}): the public repository.`,
    `- [Guide](${LINKS.guideUrl}): the full manual, every screen, setting and platform detail.`,
    `- ${tr.plain('facts.origin.text')}`,
    '',
    '## Languages',
    '',
    ...LOCALES.map((l) => `- [${l.name}](${absolute(pagePath(l, 'home'))}): ${l.hreflang}`),
    '',
  ];

  return new Response(lines.join('\n'), {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
}) satisfies APIRoute;
