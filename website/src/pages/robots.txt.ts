// /robots.txt: every public page is open to every crawler; only /b/ (the
// download-click beacon, which has no content) is closed. The search and AI
// crawlers of site-contract.md, section 7, are each named with an explicit
// Allow, so that nobody has to guess whether they are welcome.
import type { APIRoute } from 'astro';
import { SITE_URL } from '../data/site';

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

export const GET = (() => {
  const group = (agent: string) => [`User-agent: ${agent}`, 'Allow: /', 'Disallow: /b/', ''];
  const lines = [
    ...group('*'),
    ...CRAWLERS.flatMap(group),
    `Sitemap: ${SITE_URL}/sitemap.xml`,
    '',
  ];
  return new Response(lines.join('\n'), {
    headers: { 'Content-Type': 'text/plain; charset=utf-8' },
  });
}) satisfies APIRoute;
