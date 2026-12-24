#!/usr/bin/env node
// Builds visit statistics offline from the website's Caddy JSON access log. Node 22, no third-party dependencies.
//
// Usage (from the repository root):
//   node website/scripts/stats.mjs [options] <log file>...
// Options:
//   --since YYYY-MM-DD   only count requests on or after this day, by UTC date
//   --until YYYY-MM-DD   only count requests on or before this day, by UTC date
//   --top N              number of rows in each ranking, default 10
//   --json               print JSON (the default is a readable text table)
//   -h, --help           show the usage
// Several log files may be given; files ending in .gz are decompressed with gzip (Caddy's rolled old logs are .gz).
//
// Log format: one JSON object per line, as written by website/deploy/roamkey.caddy. The fields used are
//   ts (Unix seconds), status, size, request.method, request.host, request.uri, request.client_ip,
//   and the top-level fields user_agent, referer, accept_language, content_type that the site configuration adds with log_append.
// Caddy's default layout is understood as well (User-Agent, Referer and Accept-Language in request.headers,
// Content-Type in resp_headers, request.remote_ip), so statistics still work if the log format is switched back to the default.
//
// Definitions:
//   All requests      every line in the log (including crawlers, static assets, 404s and download click records).
//   Page views        GET, status 200, an HTML response, and not a crawler or other automated program.
//   Visitors (estimate)  the number of page views after de-duplicating by "date + client address + user agent". The same person on
//                     another network or in another browser is counted several times, and several people with the same browser
//                     behind the same exit address are counted once, so this is only good for seeing trends.

import fs from 'node:fs';
import readline from 'node:readline';
import zlib from 'node:zlib';

// ===================== Lists that can be extended =====================
// Every entry is recognized by the user agent (User-Agent) containing the text in match, ignoring case.
// A request is counted under the first entry that matches, so more specific names must come first.

// AI crawlers. Purpose: training = fetched to train models; search = fetched to build an index for AI search;
// user-triggered = the user asked the assistant, in a conversation, to open this page.
// Note: Google-Extended and Applebot-Extended are not separate crawler identifiers. They are only control tokens written in robots.txt
// (controlling whether what Googlebot and Applebot fetched may be used for training), and they never appear in the access log,
// so they are not in the list.
const AI_CRAWLERS = [
  { name: 'GPTBot', match: 'GPTBot', operator: 'OpenAI', purpose: 'training' },
  { name: 'OAI-SearchBot', match: 'OAI-SearchBot', operator: 'OpenAI', purpose: 'search' },
  { name: 'ChatGPT-User', match: 'ChatGPT-User', operator: 'OpenAI', purpose: 'user-triggered' },
  { name: 'ClaudeBot', match: 'ClaudeBot', operator: 'Anthropic', purpose: 'training' },
  { name: 'Claude-SearchBot', match: 'Claude-SearchBot', operator: 'Anthropic', purpose: 'search' },
  { name: 'Claude-User', match: 'Claude-User', operator: 'Anthropic', purpose: 'user-triggered' },
  { name: 'PerplexityBot', match: 'PerplexityBot', operator: 'Perplexity', purpose: 'search' },
  { name: 'Perplexity-User', match: 'Perplexity-User', operator: 'Perplexity', purpose: 'user-triggered' },
  { name: 'Applebot', match: 'Applebot', operator: 'Apple', purpose: 'search' },
  { name: 'Bytespider', match: 'Bytespider', operator: 'ByteDance', purpose: 'training' },
  { name: 'Amazonbot', match: 'Amazonbot', operator: 'Amazon', purpose: 'search' },
  { name: 'Meta-ExternalAgent', match: 'meta-externalagent', operator: 'Meta', purpose: 'training' },
  { name: 'CCBot', match: 'CCBot', operator: 'Common Crawl', purpose: 'training' },
];

// Search engine crawlers.
const SEARCH_CRAWLERS = [
  { name: 'Googlebot', match: 'Googlebot', operator: 'Google' },
  { name: 'Bingbot', match: 'bingbot', operator: 'Microsoft' },
  { name: 'YandexBot', match: 'YandexBot', operator: 'Yandex' },
  { name: 'Baiduspider', match: 'Baiduspider', operator: 'Baidu' },
  { name: 'DuckDuckBot', match: 'DuckDuckBot', operator: 'DuckDuckGo' },
];

// AI assistants: visitors who followed a link from an answer on these sites. They are recognized by the domain of the referring address
// (Referer), and subdomains count too. A landing address with utm_source=<one of these domains> counts as well
// (ChatGPT adds utm_source=chatgpt.com to its links).
const AI_ASSISTANTS = [
  { name: 'ChatGPT', hosts: ['chatgpt.com', 'chat.openai.com'] },
  { name: 'Perplexity', hosts: ['perplexity.ai'] },
  { name: 'Claude', hosts: ['claude.ai'] },
  { name: 'Gemini', hosts: ['gemini.google.com'] },
  { name: 'Copilot', hosts: ['copilot.microsoft.com'] },
  { name: 'DeepSeek', hosts: ['chat.deepseek.com'] },
  { name: 'Grok', hosts: ['grok.com'] },
  { name: 'Meta AI', hosts: ['meta.ai'] },
  { name: 'Le Chat', hosts: ['chat.mistral.ai'] },
  { name: 'Doubao', hosts: ['doubao.com'] },
  { name: 'Kimi', hosts: ['kimi.com', 'kimi.moonshot.cn'] },
  { name: 'Tencent Yuanbao', hosts: ['yuanbao.tencent.com'] },
];

// Other automated programs (monitors, link-preview fetchers, command-line tools, and crawlers that are not listed). This only keeps them out of "page views".
// A request with an empty user agent is treated as an automated program too.
const OTHER_BOT_PATTERN =
  /bot\b|crawl|spider|slurp|scrap|fetch|monitor|uptime|preview|headless|lighthouse|pagespeed|curl\/|wget\/|python-|go-http-client|okhttp|java\/|libwww|httpclient|axios|node-fetch|undici|facebookexternalhit|whatsapp|scan|zgrab|masscan|nmap|nuclei|feed/i;

// The language prefixes of the site; an address without a prefix is English.
const LANGUAGE_PREFIXES = [
  'zh-hans', 'zh-hant', 'ja', 'ko', 'de', 'fr', 'es', 'pt-br', 'it', 'nl', 'pl', 'ru', 'tr', 'ar', 'hi', 'id', 'vi',
];
const DEFAULT_LANGUAGE = 'en';

// The site's own domains: a referrer on one of them counts as an internal jump and does not enter the referrer ranking. The host name of the request itself is treated as an own domain as well.
const OWN_HOSTS = ['roamkey.ai', 'www.roamkey.ai'];

// Address of the download click record: /b/dl/<system>.
const DOWNLOAD_PATH = /^\/b\/dl\/([A-Za-z0-9_-]+)\/?$/;

// ===================== Command line =====================

function usage() {
  return [
    'Usage: node website/scripts/stats.mjs [--since YYYY-MM-DD] [--until YYYY-MM-DD] [--top N] [--json] <log file>...',
    '  A log file is a JSON access log as written by website/deploy/roamkey.caddy. Several may be given; .gz files are decompressed automatically.',
    '  --since / --until filter by UTC date; both ends are inclusive.',
  ].join('\n');
}

function fail(message, code = 2) {
  process.stderr.write(`error: ${message}\n\n${usage()}\n`);
  process.exit(code);
}

function parseArgs(argv) {
  const opts = { since: null, until: null, json: false, top: 10, files: [] };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '-h' || arg === '--help') {
      process.stdout.write(`${usage()}\n`);
      process.exit(0);
    } else if (arg === '--json') {
      opts.json = true;
    } else if (arg === '--since' || arg === '--until' || arg === '--top') {
      const value = argv[i + 1];
      if (value === undefined) fail(`${arg} needs a value after it`);
      i += 1;
      if (arg === '--top') {
        if (!/^[1-9]\d*$/.test(value)) fail(`--top needs a positive integer: ${value}`);
        opts.top = Number(value);
      } else {
        if (!/^\d{4}-\d{2}-\d{2}$/.test(value) || Number.isNaN(Date.parse(`${value}T00:00:00Z`))) {
          fail(`${arg} must be written as YYYY-MM-DD: ${value}`);
        }
        opts[arg.slice(2)] = value;
      }
    } else if (arg.startsWith('--')) {
      fail(`unknown option: ${arg}`);
    } else {
      opts.files.push(arg);
    }
  }
  if (opts.files.length === 0) fail('no log file given');
  if (opts.since && opts.until && opts.since > opts.until) fail('--since must not be later than --until');
  return opts;
}

// ===================== Parsing one log line =====================

function firstValue(value) {
  const v = Array.isArray(value) ? value[0] : value;
  return typeof v === 'string' ? v : '';
}

// Header names do not have a fixed case (they may be lower case under HTTP/2), so they are looked up ignoring case.
function headerValue(headers, name) {
  if (!headers || typeof headers !== 'object') return '';
  const wanted = name.toLowerCase();
  for (const key of Object.keys(headers)) {
    if (key.toLowerCase() === wanted) return firstValue(headers[key]);
  }
  return '';
}

function toDate(ts) {
  if (typeof ts === 'number' && Number.isFinite(ts)) {
    // Caddy writes Unix seconds (with a fraction) by default; a very large number is treated as milliseconds.
    return new Date(ts > 1e11 ? ts : ts * 1000);
  }
  if (typeof ts === 'string') {
    const parsed = Date.parse(ts);
    if (!Number.isNaN(parsed)) return new Date(parsed);
  }
  return null;
}

function splitUri(uri) {
  const text = typeof uri === 'string' ? uri : '';
  const mark = text.indexOf('?');
  const path = mark === -1 ? text : text.slice(0, mark);
  const query = mark === -1 ? '' : text.slice(mark + 1);
  return { path: path || '/', query };
}

function hostOf(url) {
  if (!url) return '';
  try {
    return new URL(url).hostname.toLowerCase();
  } catch {
    return '';
  }
}

function stripPort(host) {
  const text = (host || '').toLowerCase();
  if (text.startsWith('[')) return text.slice(1, text.indexOf(']'));
  const colon = text.lastIndexOf(':');
  return colon === -1 ? text : text.slice(0, colon);
}

// Turn one log line into the fields the statistics need; return null for a line that is not an access log entry.
function parseEntry(line) {
  let raw;
  try {
    raw = JSON.parse(line);
  } catch {
    return null;
  }
  if (!raw || typeof raw !== 'object' || !raw.request || typeof raw.status !== 'number') return null;
  const date = toDate(raw.ts);
  if (!date) return null;
  const request = raw.request;
  const { path, query } = splitUri(request.uri);
  return {
    date,
    day: date.toISOString().slice(0, 10),
    method: String(request.method || '').toUpperCase(),
    host: stripPort(request.host),
    path,
    query,
    status: raw.status,
    size: typeof raw.size === 'number' ? raw.size : 0,
    ip: request.client_ip || request.remote_ip || '',
    userAgent: firstValue(raw.user_agent) || headerValue(request.headers, 'User-Agent'),
    referer: firstValue(raw.referer) || headerValue(request.headers, 'Referer'),
    acceptLanguage: firstValue(raw.accept_language) || headerValue(request.headers, 'Accept-Language'),
    contentType: firstValue(raw.content_type) || headerValue(raw.resp_headers, 'Content-Type'),
  };
}

// ===================== Classification =====================

function matchByUserAgent(list, userAgent) {
  const lower = userAgent.toLowerCase();
  return list.find((item) => lower.includes(item.match.toLowerCase())) || null;
}

// Returns { kind: 'ai' | 'search' | 'bot' | 'human', name }.
function classifyAgent(userAgent) {
  const ai = matchByUserAgent(AI_CRAWLERS, userAgent);
  if (ai) return { kind: 'ai', name: ai.name };
  const search = matchByUserAgent(SEARCH_CRAWLERS, userAgent);
  if (search) return { kind: 'search', name: search.name };
  if (userAgent.trim() === '' || OTHER_BOT_PATTERN.test(userAgent)) return { kind: 'bot', name: '' };
  return { kind: 'human', name: '' };
}

function hostMatches(host, domain) {
  return host === domain || host.endsWith(`.${domain}`);
}

function assistantForHost(host) {
  if (!host) return null;
  return AI_ASSISTANTS.find((item) => item.hosts.some((domain) => hostMatches(host, domain))) || null;
}

function utmSource(query) {
  if (!query) return '';
  try {
    return (new URLSearchParams(query).get('utm_source') || '').trim().toLowerCase();
  } catch {
    return '';
  }
}

function isHtmlResponse(entry) {
  if (entry.contentType) return entry.contentType.toLowerCase().startsWith('text/html');
  // When the log has no response type, fall back to the address: a directory address or an .html file.
  return entry.path.endsWith('/') || entry.path.endsWith('.html');
}

function languageOf(path) {
  const first = path.split('/')[1] || '';
  return LANGUAGE_PREFIXES.includes(first.toLowerCase()) ? first.toLowerCase() : DEFAULT_LANGUAGE;
}

function operatingSystemOf(userAgent) {
  if (/iPhone|iPad|iPod/i.test(userAgent)) return 'iOS / iPadOS';
  if (/Android/i.test(userAgent)) return 'Android';
  if (/CrOS/i.test(userAgent)) return 'ChromeOS';
  if (/Windows/i.test(userAgent)) return 'Windows';
  if (/Macintosh|Mac OS X/i.test(userAgent)) return 'macOS';
  if (/Linux|X11|FreeBSD|OpenBSD/i.test(userAgent)) return 'Linux etc.';
  return 'Other';
}

// The browser's preferred language: the first item of Accept-Language, written with the usual case such as zh-CN.
function preferredLanguageOf(acceptLanguage) {
  const first = (acceptLanguage || '').split(',')[0].split(';')[0].trim();
  if (!first || first === '*') return '(not provided)';
  const parts = first.split('-');
  return parts
    .map((part, index) => {
      if (index === 0) return part.toLowerCase();
      if (part.length === 2) return part.toUpperCase();
      if (part.length === 4) return part[0].toUpperCase() + part.slice(1).toLowerCase();
      return part;
    })
    .join('-');
}

// ===================== Aggregation =====================

function bump(map, key, amount = 1) {
  map.set(key, (map.get(key) || 0) + amount);
}

// Sort by count, highest first, and by name when counts are equal; pass Infinity as limit for all rows.
function ranked(map, limit) {
  const rows = [...map.entries()].sort((a, b) => b[1] - a[1] || String(a[0]).localeCompare(String(b[0])));
  return rows.slice(0, limit);
}

function createStats() {
  return {
    linesTotal: 0,
    linesSkipped: 0,
    linesOutOfRange: 0,
    requests: 0,
    pageViews: 0,
    firstDate: null,
    lastDate: null,
    byKind: { human: 0, ai: 0, search: 0, bot: 0 },
    days: new Map(), // date -> { requests, pageViews, visitors: Set }
    referrers: new Map(),
    referrersDirect: 0,
    referrersInternal: 0,
    pages: new Map(),
    languages: new Map(),
    systems: new Map(),
    browserLanguages: new Map(),
    downloads: new Map(),
    downloadsByBots: 0,
    aiCrawlers: new Map(AI_CRAWLERS.map((item) => [item.name, { requests: 0, pages: new Map() }])),
    searchCrawlers: new Map(SEARCH_CRAWLERS.map((item) => [item.name, 0])),
    aiReferrals: new Map(),
    aiReferralPages: new Map(),
    aiReferralsTotal: 0,
    notFound: new Map(),
    notFoundTotal: 0,
  };
}

function addEntry(stats, entry) {
  stats.requests += 1;
  if (!stats.firstDate || entry.date < stats.firstDate) stats.firstDate = entry.date;
  if (!stats.lastDate || entry.date > stats.lastDate) stats.lastDate = entry.date;

  let day = stats.days.get(entry.day);
  if (!day) {
    day = { requests: 0, pageViews: 0, visitors: new Set() };
    stats.days.set(entry.day, day);
  }
  day.requests += 1;

  const agent = classifyAgent(entry.userAgent);
  stats.byKind[agent.kind] += 1;

  if (entry.status === 404) {
    stats.notFoundTotal += 1;
    bump(stats.notFound, entry.path);
  }

  if (agent.kind === 'ai') {
    const crawler = stats.aiCrawlers.get(agent.name);
    crawler.requests += 1;
    bump(crawler.pages, entry.path);
  } else if (agent.kind === 'search') {
    bump(stats.searchCrawlers, agent.name);
  }

  const download = DOWNLOAD_PATH.exec(entry.path);
  if (download) {
    if (agent.kind === 'human') bump(stats.downloads, download[1].toLowerCase());
    else stats.downloadsByBots += 1;
    return;
  }

  const isPageView =
    agent.kind === 'human' && entry.method === 'GET' && entry.status === 200 && isHtmlResponse(entry);
  if (!isPageView) return;

  stats.pageViews += 1;
  day.pageViews += 1;
  day.visitors.add(`${entry.ip}\u0000${entry.userAgent}`);
  bump(stats.pages, entry.path);
  bump(stats.languages, languageOf(entry.path));
  bump(stats.systems, operatingSystemOf(entry.userAgent));
  bump(stats.browserLanguages, preferredLanguageOf(entry.acceptLanguage));

  const refererHost = hostOf(entry.referer);
  if (!refererHost) stats.referrersDirect += 1;
  else if (OWN_HOSTS.includes(refererHost) || refererHost === entry.host) stats.referrersInternal += 1;
  else bump(stats.referrers, refererHost);

  const utm = utmSource(entry.query);
  const assistant = assistantForHost(refererHost) || assistantForHost(utm);
  if (assistant) {
    stats.aiReferralsTotal += 1;
    bump(stats.aiReferrals, assistant.name);
    bump(stats.aiReferralPages, entry.path);
  }
}

async function readFile(file, opts, stats) {
  let input = fs.createReadStream(file);
  if (file.endsWith('.gz')) input = input.pipe(zlib.createGunzip());
  const lines = readline.createInterface({ input, crlfDelay: Infinity });
  for await (const line of lines) {
    if (line.trim() === '') continue;
    stats.linesTotal += 1;
    const entry = parseEntry(line);
    if (!entry) {
      stats.linesSkipped += 1;
      continue;
    }
    if ((opts.since && entry.day < opts.since) || (opts.until && entry.day > opts.until)) {
      stats.linesOutOfRange += 1;
      continue;
    }
    addEntry(stats, entry);
  }
}

function buildReport(stats, opts) {
  const top = opts.top;
  const rows = (map, keyName, valueName, limit = top) =>
    ranked(map, limit).map(([key, value]) => ({ [keyName]: key, [valueName]: value }));
  const daily = [...stats.days.entries()]
    .sort((a, b) => a[0].localeCompare(b[0]))
    .map(([date, day]) => ({
      date,
      requests: day.requests,
      pageViews: day.pageViews,
      visitorsEstimate: day.visitors.size,
    }));
  return {
    generatedAt: new Date().toISOString(),
    files: opts.files,
    filter: { since: opts.since, until: opts.until },
    range: {
      first: stats.firstDate ? stats.firstDate.toISOString() : null,
      last: stats.lastDate ? stats.lastDate.toISOString() : null,
    },
    lines: { total: stats.linesTotal, skipped: stats.linesSkipped, outOfRange: stats.linesOutOfRange },
    totals: {
      requests: stats.requests,
      pageViews: stats.pageViews,
      visitorsEstimate: daily.reduce((sum, day) => sum + day.visitorsEstimate, 0),
      requestsByKind: {
        browsers: stats.byKind.human,
        aiCrawlers: stats.byKind.ai,
        searchCrawlers: stats.byKind.search,
        otherBots: stats.byKind.bot,
      },
    },
    daily,
    referrers: {
      direct: stats.referrersDirect,
      internal: stats.referrersInternal,
      external: rows(stats.referrers, 'source', 'pageViews'),
    },
    topPages: rows(stats.pages, 'path', 'pageViews'),
    languages: rows(stats.languages, 'language', 'pageViews', Infinity),
    operatingSystems: rows(stats.systems, 'system', 'pageViews', Infinity),
    browserLanguages: rows(stats.browserLanguages, 'language', 'pageViews'),
    downloads: {
      total: [...stats.downloads.values()].reduce((sum, count) => sum + count, 0),
      bySystem: rows(stats.downloads, 'system', 'clicks', Infinity),
      ignoredFromBots: stats.downloadsByBots,
    },
    aiCrawlers: AI_CRAWLERS.map((item) => {
      const data = stats.aiCrawlers.get(item.name);
      return {
        name: item.name,
        operator: item.operator,
        purpose: item.purpose,
        requests: data.requests,
        topPages: rows(data.pages, 'path', 'requests', Math.min(top, 5)),
      };
    }),
    aiReferrals: {
      total: stats.aiReferralsTotal,
      byAssistant: rows(stats.aiReferrals, 'assistant', 'pageViews', Infinity),
      landingPages: rows(stats.aiReferralPages, 'path', 'pageViews'),
    },
    searchCrawlers: SEARCH_CRAWLERS.map((item) => ({
      name: item.name,
      operator: item.operator,
      requests: stats.searchCrawlers.get(item.name),
    })),
    notFound: { total: stats.notFoundTotal, top: rows(stats.notFound, 'path', 'requests') },
    notes: [
      'Page views: GET, status 200, an HTML response, and not a crawler or other automated program.',
      'The visitor count is an estimate: page views are de-duplicated by "date + client address + user agent", and the total is the sum over the days.',
      'Visits from AI assistants: among the page views, those whose referring domain belongs to an AI assistant in the list, or whose landing address carries the matching utm_source.',
      'Google-Extended and Applebot-Extended are only control tokens in robots.txt and never appear in the log.',
    ],
  };
}

// ===================== Text output =====================

// Chinese, Japanese and Korean characters take two cells in a terminal, so alignment uses the display width.
function displayWidth(text) {
  let width = 0;
  for (const char of String(text)) {
    const code = char.codePointAt(0);
    const wide =
      (code >= 0x1100 && code <= 0x115f) ||
      (code >= 0x2e80 && code <= 0xa4cf) ||
      (code >= 0xac00 && code <= 0xd7a3) ||
      (code >= 0xf900 && code <= 0xfaff) ||
      (code >= 0xfe30 && code <= 0xfe4f) ||
      (code >= 0xff00 && code <= 0xff60) ||
      (code >= 0xffe0 && code <= 0xffe6);
    width += wide ? 2 : 1;
  }
  return width;
}

function pad(text, width, alignRight) {
  const gap = ' '.repeat(Math.max(0, width - displayWidth(text)));
  return alignRight ? gap + text : text + gap;
}

// Number columns are right-aligned and text columns are left-aligned.
function table(headers, rows) {
  if (rows.length === 0) return ['  (none)'];
  const cells = [headers, ...rows].map((row) => row.map((cell) => String(cell)));
  const widths = headers.map((_, column) => Math.max(...cells.map((row) => displayWidth(row[column]))));
  const numeric = headers.map((_, column) => rows.every((row) => typeof row[column] === 'number'));
  return cells.map((row, index) => {
    const line = row.map((cell, column) => pad(cell, widths[column], numeric[column])).join('  ');
    return `  ${line}${index === 0 ? `\n  ${widths.map((width) => '-'.repeat(width)).join('  ')}` : ''}`;
  });
}

function renderText(report) {
  const out = [];
  const section = (title) => out.push('', `== ${title} ==`);
  const t = report.totals;

  out.push('RoamKey website visit statistics');
  out.push(`Log files: ${report.files.join(', ')}`);
  if (report.range.first) {
    out.push(`Log time range: ${report.range.first} to ${report.range.last} (UTC)`);
  }
  if (report.filter.since || report.filter.until) {
    out.push(`Date filter: ${report.filter.since || 'earliest'} to ${report.filter.until || 'latest'} (UTC, both ends inclusive)`);
  }
  out.push(
    `Read ${report.lines.total} lines; skipped ${report.lines.skipped} unrecognized lines; ${report.lines.outOfRange} lines outside the date filter`,
  );

  section('Overview');
  out.push(
    ...table(
      ['Item', 'Count'],
      [
        ['All requests', t.requests],
        ['Page views', t.pageViews],
        ['Visitors (estimate)', t.visitorsEstimate],
        ['Download clicks', report.downloads.total],
        ['Visits from AI assistants', report.aiReferrals.total],
        ['Requests from browsers', t.requestsByKind.browsers],
        ['Requests from AI crawlers', t.requestsByKind.aiCrawlers],
        ['Requests from search engine crawlers', t.requestsByKind.searchCrawlers],
        ['Requests from other automated programs', t.requestsByKind.otherBots],
        ['Requests answered with 404', report.notFound.total],
      ],
    ),
  );

  section('By day (UTC)');
  out.push(
    ...table(
      ['Date', 'All requests', 'Page views', 'Visitors (estimate)'],
      report.daily.map((day) => [day.date, day.requests, day.pageViews, day.visitorsEstimate]),
    ),
  );

  section('Referring sites (by page views)');
  out.push(
    ...table(
      ['Source', 'Page views'],
      [
        ['(no referrer: typed address, bookmark, opened inside an app, etc.)', report.referrers.direct],
        ['(internal jump)', report.referrers.internal],
        ...report.referrers.external.map((row) => [row.source, row.pageViews]),
      ],
    ),
  );

  section('Top pages');
  out.push(...table(['Address', 'Page views'], report.topPages.map((row) => [row.path, row.pageViews])));

  section('Language versions (by address prefix; en is the English version without a prefix)');
  out.push(...table(['Language', 'Page views'], report.languages.map((row) => [row.language, row.pageViews])));

  section('Visitors\' operating systems');
  out.push(...table(['System', 'Page views'], report.operatingSystems.map((row) => [row.system, row.pageViews])));

  section('Browser preferred languages');
  out.push(...table(['Language', 'Page views'], report.browserLanguages.map((row) => [row.language, row.pageViews])));

  section('Download clicks (/b/dl/<system>)');
  out.push(...table(['System', 'Clicks'], report.downloads.bySystem.map((row) => [row.system, row.clicks])));
  if (report.downloads.ignoredFromBots > 0) {
    out.push(`  A further ${report.downloads.ignoredFromBots} came from crawlers or automated programs and are not counted.`);
  }

  section('AI crawlers');
  out.push(
    ...table(
      ['Crawler', 'Operator', 'Purpose', 'Fetches'],
      report.aiCrawlers.map((row) => [row.name, row.operator, row.purpose, row.requests]),
    ),
  );
  for (const crawler of report.aiCrawlers.filter((row) => row.requests > 0)) {
    out.push(`  Addresses fetched most by ${crawler.name}:`);
    for (const page of crawler.topPages) out.push(`    ${String(page.requests).padStart(6)}  ${page.path}`);
  }

  section('Visits from AI assistants (by page views)');
  out.push(
    ...table(['AI assistant', 'Page views'], report.aiReferrals.byAssistant.map((row) => [row.assistant, row.pageViews])),
  );
  if (report.aiReferrals.landingPages.length > 0) {
    out.push('  Landing pages:');
    for (const page of report.aiReferrals.landingPages) {
      out.push(`    ${String(page.pageViews).padStart(6)}  ${page.path}`);
    }
  }

  section('Search engine crawlers');
  out.push(
    ...table(['Crawler', 'Operator', 'Fetches'], report.searchCrawlers.map((row) => [row.name, row.operator, row.requests])),
  );

  section('Addresses with the most 404s (all requests)');
  out.push(...table(['Address', 'Count'], report.notFound.top.map((row) => [row.path, row.requests])));

  section('Notes');
  for (const note of report.notes) out.push(`  - ${note}`);
  return `${out.join('\n')}\n`;
}

// ===================== Entry point =====================

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  for (const file of opts.files) {
    if (!fs.existsSync(file) || !fs.statSync(file).isFile()) fail(`log file not found: ${file}`, 1);
  }
  const stats = createStats();
  for (const file of opts.files) {
    try {
      await readFile(file, opts, stats);
    } catch (error) {
      fail(`failed to read ${file}: ${error.message}`, 1);
    }
  }
  const report = buildReport(stats, opts);
  process.stdout.write(opts.json ? `${JSON.stringify(report, null, 2)}\n` : renderText(report));
}

await main();
