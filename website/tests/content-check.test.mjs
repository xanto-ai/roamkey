// Tests for the publishing check (scripts/content-check.mjs): every rule of
// content-contract.md, section 7, with a sample that passes and samples that
// must fail. Run with: pnpm --dir website test
//
// The samples are written into a temporary directory by the tests themselves;
// nothing under website/content is read except the three data files that the
// rules need (facts.json, products.json: the real lists are what is tested).

import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { LANGUAGE_CODES } from '../src/data/content-dir.mjs';
import { anchorsFor } from '../src/markdown/plugins.mjs';
import { articleHash, checkContent, columns, loadContent, numbersOf, parseArticle, privateDataIn, rules } from '../scripts/content-check.mjs';

const website = join(dirname(fileURLToPath(import.meta.url)), '..');
const script = join(website, 'scripts', 'content-check.mjs');

const made = [];
after(() => {
  for (const dir of made) rmSync(dir, { recursive: true, force: true });
});

// ------------------------------------------------------------------ samples

/** A text "in" a language: the words of the English in another order, digits and names kept. */
const say = (code) => (text) => (code === 'en' ? text : `${code}. ${text.split(' ').reverse().join(' ')}`);

const front = (fields) =>
  `---\n${Object.entries(fields)
    .filter(([, value]) => value !== undefined)
    .map(([key, value]) => `${key}: ${Array.isArray(value) ? `[${value.join(', ')}]` : value}`)
    .join('\n')}\n---\n\n`;

const DESCRIPTION = 'Install RoamKey on two computers, allow what it asks for, and move the pointer across.';

const samples = {
  'docs/getting-started': {
    fields: (t) => ({
      title: t('Getting started'),
      description: t(DESCRIPTION),
      author: 'team',
      published: '2026-12-22',
      updated: '2026-12-23',
      coverAlt: t('The window of RoamKey with two computers'),
      product: '0.19.0',
      order: 1,
      guide: ['getting-started'],
    }),
    body: (t) => `${t('RoamKey shares one keyboard and one mouse between the computers on your desk.')}

## ${t('Before you start')}

${t('Both computers are on the same network. RoamKey listens on the default port')} \`4252\`.

1. ${t('Install it on both computers from')} [${t('the download page')}](/download/).
2. ${t('Open it on the computer whose keyboard you use, as described under')} [${t('arranging')}](/guides/software-kvm/#what-it-is).

![${t('The arrangement canvas')}](/media/roamkey-512.png)

## ${t('What next')}

${t('Read')} [${t('the first section again')}](#before-you-start) ${t('or the other pages of')} [${t('the documentation')}](/docs/).
`,
  },
  'guides/software-kvm': {
    fields: (t) => ({
      title: t('What is a software KVM'),
      description: t('A software KVM lets one keyboard and one mouse work on several computers over the network.'),
      author: 'team',
      published: '2026-12-21',
      updated: '2026-12-21',
      coverAlt: t('Three computers side by side'),
      product: '0.19.0',
    }),
    body: (t) => `${t('A software KVM is a program that sends your keyboard and mouse to another computer over the network.')}

## ${t('What it is')}

${t('Nothing is plugged in.')} ${t('Each computer keeps its own screen, and the pointer crosses from one to the next.')}

## ${t('What it is not')}

${t('It does not show the screen of the other computer, and it needs the two to be on one network.')}
`,
  },
  'compare/synergy': {
    fields: (t) => ({
      title: t('RoamKey and Synergy compared'),
      description: t('How RoamKey compares with Synergy, with a source for every fact about Synergy.'),
      author: 'team',
      published: '2026-12-23',
      updated: '2026-12-23',
      coverAlt: t('A table comparing two programs'),
      checked: '2026-12-23',
    }),
    body: (t) => `${t('RoamKey and Synergy both share one keyboard between computers')}[^systems]. ${t('This page lists the differences.')}

## ${t('At a glance')}

| | RoamKey | Synergy |
|---|---|---|
| ${t('Price')} | ${t('Free')} | ${t('Paid license')}[^price] |
| ${t('Account')} | ${t('None')} | Not verified |

## ${t('When the other one fits better')}

${t('Some teams need paid support, which this project does not offer.')}

[^price]: ${t('The pricing page')}, <https://symless.com/synergy/purchase>.
[^systems]: ${t('The download page')}, [symless.com](https://symless.com/synergy/download).
`,
  },
  'blog/hello': {
    languages: ['en', 'zh-hans'],
    fields: (t) => ({
      title: t('Hello'),
      description: t('The first public version of RoamKey is out, and this is what it does today.'),
      author: 'team',
      published: '2026-12-22',
      updated: '2026-12-22',
      coverAlt: t('The logo of RoamKey'),
      languages: ['en', 'zh-hans'],
    }),
    body: (t) => `${t('RoamKey 0.19.0 is the first public version.')}

${t('It is free, and it stays on your own network.')}
`,
  },
  'changelog/0-19-0': {
    fields: (t) => ({
      title: t('RoamKey 0.19.0'),
      description: t('What is new in RoamKey 0.19.0, the first public version for macOS and Windows.'),
      author: 'team',
      published: '2026-12-22',
      updated: '2026-12-22',
      coverAlt: t('The number of the version'),
      product: '0.19.0',
    }),
    body: (t) => `${t('The first public version.')}

- ${t('Installers for macOS and Windows')}
- ${t('The interface in 18 languages')}
`,
  },
};

/**
 * Writes a content directory and returns its path.
 *   change(files)  may edit the map of "relative path" → text before it is written
 *   data           data files to write besides facts.json and products.json
 */
function content({ change, data = {} } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'roamkey-content-'));
  made.push(dir);
  const files = new Map();
  for (const [id, sample] of Object.entries(samples)) {
    for (const code of sample.languages ?? LANGUAGE_CODES) {
      const t = say(code);
      files.set(`${id}/${code}.md`, front(sample.fields(t)) + sample.body(t));
    }
  }
  change?.(files);
  for (const [name, text] of files) {
    if (text === null) continue;
    mkdirSync(dirname(join(dir, name)), { recursive: true });
    writeFileSync(join(dir, name), text);
  }
  for (const name of ['facts.json', 'products.json']) {
    if (!(name in data)) cpSync(join(website, 'content', name), join(dir, name));
  }
  for (const [name, value] of Object.entries(data)) {
    if (value !== null) writeFileSync(join(dir, name), typeof value === 'string' ? value : JSON.stringify(value, null, 2));
  }
  return dir;
}

const OPTIONS = { release: { version: '0.19.0' }, today: '2026-12-24', forbidden: [], mediaExists: () => true };

/** Runs one rule (or all of them) and returns its problems as "<rule> <file in the directory>[:line] <message>". */
function run(setup = {}, { rule, ...options } = {}) {
  const dir = content(setup);
  let ctx;
  if (rule) {
    ctx = loadContent(dir, { ...OPTIONS, ...options });
    rules[rule](ctx);
  } else ctx = checkContent(dir, { ...OPTIONS, ...options });
  const plain = (list) => list.map((p) => `${p.rule} ${p.file.slice(dir.length + 1)}${p.line ? `:${p.line}` : ''} ${p.message}`);
  return { dir, errors: plain(ctx.errors), warnings: plain(ctx.warnings) };
}

/** Replaces a text in one file (it must be there). */
const edit = (name, from, to) => (files) => {
  const text = files.get(name);
  assert.ok(text !== undefined, `no sample file ${name}`);
  assert.ok(typeof from !== 'string' || text.includes(from), `${name} does not contain ${JSON.stringify(from)}`);
  files.set(name, text.replace(from, to));
};
/** The same replacement in every language of an article. */
const editAll = (id, from, to) => (files) => {
  for (const name of [...files.keys()].filter((key) => key.startsWith(`${id}/`))) edit(name, from, to)(files);
};
/** Replaces a sentence of the samples in every language of an article by another one. */
const sayAll = (id, from, to) => (files) => {
  for (const name of [...files.keys()].filter((key) => key.startsWith(`${id}/`))) {
    const t = say(name.slice(id.length + 1, -3));
    edit(name, t(from), t(to))(files);
  }
};
const both = (...changes) => (files) => changes.forEach((change) => change(files));

/** Asserts that exactly the given rule failed, with a message matching each pattern. */
function fails(result, rule, ...patterns) {
  const mine = result.errors.filter((line) => line.startsWith(`${rule} `));
  assert.ok(mine.length > 0, `${rule} did not fail; errors:\n${result.errors.join('\n') || '(none)'}`);
  for (const pattern of patterns) {
    assert.ok(mine.some((line) => pattern.test(line)), `no ${rule} error matches ${pattern}; got:\n${mine.join('\n')}`);
  }
}

const EN = 'docs/getting-started/en.md';
const DE = 'docs/getting-started/de.md';

// ----------------------------------------------------------------- the whole

test('the samples pass every rule', () => {
  const result = run();
  assert.deepEqual(result.errors, []);
  assert.deepEqual(result.warnings, []);
});

test('an empty directory, and one without topics.json, pass', () => {
  const dir = mkdtempSync(join(tmpdir(), 'roamkey-content-'));
  made.push(dir);
  for (const name of ['facts.json', 'products.json']) cpSync(join(website, 'content', name), join(dir, name));
  const ctx = checkContent(dir, OPTIONS);
  assert.deepEqual(ctx.errors, []);
  assert.equal(ctx.articles.length, 0);
});

test('the command prints one line per problem in the agreed form and ends with status 1', () => {
  const dir = content({ change: both(edit(EN, 'author: team', 'author: someone'), (files) => files.set(DE, null)) });
  const result = spawnSync(process.execPath, [script], { env: { ...process.env, ROAMKEY_CONTENT_DIR: dir }, encoding: 'utf8' });
  assert.equal(result.status, 1);
  const lines = result.stdout.trim().split('\n');
  const summary = lines.pop();
  assert.match(summary, /^content-check: FAILED, \d+ errors? \(/);
  assert.ok(lines.length >= 2);
  for (const line of lines) assert.match(line, /^content-check: [KW]\d\d-[a-z]+ \S+?(?::\d+)? \S.*$/, line);
  assert.ok(lines.some((line) => line.startsWith(`content-check: K01-fields ${join(dir, EN)}:4 author:`)), lines.join('\n'));
  assert.ok(lines.some((line) => line.startsWith(`content-check: K02-languages ${join(dir, DE)} is missing`)), lines.join('\n'));

  const json = JSON.parse(execFileSync(process.execPath, [script, '--json'], { env: { ...process.env, ROAMKEY_CONTENT_DIR: content() }, encoding: 'utf8' }));
  assert.equal(json.errors.length, 0);
  assert.equal(json.articles, Object.keys(samples).length);
});

test('the command ends with status 0 when nothing is wrong', () => {
  const result = spawnSync(process.execPath, [script], { env: { ...process.env, ROAMKEY_CONTENT_DIR: content() }, encoding: 'utf8' });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout.trim(), /^content-check: OK\. 5 articles, 74 files, 0 hints$/);
});

// ---------------------------------------------------------------------- K01

test('K01 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K01-fields' }).errors, []));

test('K01: a missing, unknown or misplaced field', () => {
  fails(run({ change: edit(EN, /^title: .*\n/m, '') }), 'K01-fields', /required field "title" is missing/);
  fails(run({ change: edit(EN, 'author: team', 'author: team\nmood: fine') }), 'K01-fields', /en\.md:5 unknown field "mood"/);
  fails(run({ change: edit('blog/hello/en.md', 'author: team', 'author: team\norder: 3') }), 'K01-fields', /order: belongs to docs only/);
  fails(run({ change: edit(EN, /^guide: .*\n/m, '') }), 'K01-fields', /required field "guide" is missing/);
  fails(run({ change: edit('guides/software-kvm/en.md', /^product: .*\n/m, '') }), 'K01-fields', /required field "product" is missing/);
  fails(run({ change: edit(EN, /^---\n[\s\S]*?\n---\n/, '') }), 'K01-fields', /has no front matter/);
});

test('K01: the limits of title and description', () => {
  fails(run({ change: edit(EN, 'title: Getting started', `title: ${'Getting started with it '.repeat(4)}`) }), 'K01-fields', /en\.md:2 title: is 95 columns wide, at most 70/);
  fails(run({ change: edit(EN, DESCRIPTION, 'Too short to say anything.') }), 'K01-fields', /description: is 26 columns wide, it must be 50 to 160/);
  fails(run({ change: edit(EN, DESCRIPTION, DESCRIPTION.repeat(2)) }), 'K01-fields', /description: is \d+ columns wide/);
  // A translation has more room than the original, and a wide character counts twice.
  assert.equal(columns('两台电脑 ab'), 11);
  const wide = '把两台电脑摆在一起'.repeat(12);
  fails(run({ change: edit('docs/getting-started/zh-hans.md', /^description: .*$/m, `description: ${wide}`) }), 'K01-fields', /zh-hans\.md:3 description: is 216 columns wide, it must be 40 to 200 in a translation/);
  assert.deepEqual(run({ change: edit('docs/getting-started/zh-hans.md', /^description: .*$/m, `description: ${'把两台电脑摆在一起'.repeat(10)}`) }, { rule: 'K01-fields' }).errors, []);
});

test('K01: values of the wrong kind', () => {
  fails(run({ change: edit(EN, 'author: team', 'author: Jo') }), 'K01-fields', /author: must be "team"/);
  fails(run({ change: editAll('docs/getting-started', 'published: 2026-12-22', 'published: 22.12.2026') }), 'K01-fields', /published: must be a day written as YYYY-MM-DD/);
  fails(run({ change: editAll('docs/getting-started', 'updated: 2026-12-23', 'updated: 2027-01-05') }), 'K01-fields', /updated: 2027-01-05 is in the future/);
  fails(run({ change: editAll('docs/getting-started', 'updated: 2026-12-23', 'updated: 2026-12-01') }), 'K01-fields', /updated: 2026-12-01 is earlier than published/);
  fails(run({ change: edit(EN, 'product: 0.19.0', 'product: latest') }), 'K01-fields', /product: must be a version/);
  fails(run({ change: edit(EN, 'order: 1', 'order: first') }), 'K01-fields', /order: must be a whole number/);
  fails(run({ change: edit(EN, 'author: team', 'author: team\noutdated: maybe') }), 'K01-fields', /outdated: must be true or false/);
  fails(run({ change: edit('blog/hello/en.md', 'languages: [en, zh-hans]', 'languages: [en, xx]') }), 'K01-fields', /languages: "xx" is not one of the site's language codes/);
});

test('K01: related articles, the order of the documentation, the day of first publication', () => {
  fails(run({ change: edit(EN, 'author: team', 'author: team\nrelated: [guides/nothing]') }), 'K01-fields', /related: "guides\/nothing" is not an article/);
  fails(run({ change: edit(EN, 'author: team', 'author: team\nrelated: [docs/getting-started]') }), 'K01-fields', /related: names the article itself/);
  const second = (files) => {
    for (const code of LANGUAGE_CODES) files.set(`docs/second/${code}.md`, files.get(`docs/getting-started/${code}.md`).replace(/^title: (.*)$/m, 'title: $1 again'));
  };
  fails(run({ change: second }, { rule: 'K01-fields' }), 'K01-fields', /order: 1 is already used by docs\//);
  const published = { articles: { 'docs/getting-started': { published: '2026-12-01', updated: '2026-12-01', hash: 'x' } }, pendingNotify: [] };
  fails(run({ data: { 'published.json': published } }), 'K01-fields', /published: is 2026-12-22, but the article was first published on 2026-12-01/);
});

test('K01: the data files', () => {
  fails(run({ data: { 'facts.json': null } }), 'K01-fields', /facts\.json is missing/);
  fails(run({ data: { 'products.json': '[{ "id": ' } }), 'K01-fields', /products\.json is not valid JSON/);
  fails(run({ data: { 'topics.json': [{ id: 'a', status: 'published', section: 'docs', article: 'docs/nothing' }] } }), 'K01-fields', /topic "a" is marked published, but its article "docs\/nothing" does not exist/);
  assert.deepEqual(run({ data: { 'topics.json': [{ id: 'a', status: 'pending', section: 'docs' }] } }).errors, []);
});

// ---------------------------------------------------------------------- K02

test('K02 passes on the samples, with 18 languages and with a declared few', () => {
  assert.deepEqual(run({}, { rule: 'K02-languages' }).errors, []);
});

test('K02: a language is missing, or a file is too many', () => {
  fails(run({ change: (files) => files.set(DE, null) }), 'K02-languages', /docs\/getting-started\/de\.md is missing: docs\/getting-started needs all 18 languages/);
  fails(run({ change: (files) => files.set('blog/hello/zh-hans.md', null) }), 'K02-languages', /blog\/hello\/zh-hans\.md is missing: blog\/hello needs its 2 declared languages/);
  fails(run({ change: (files) => files.set('blog/hello/de.md', files.get('blog/hello/en.md')) }), 'K02-languages', /blog\/hello\/de\.md is not among the languages the article declares \(en, zh-hans\)/);
  fails(run({ change: (files) => files.set('docs/getting-started/notes.txt', 'x') }), 'K02-languages', /notes\.txt is not a language file/);
  fails(run({ change: (files) => files.set('docs/getting-started/en-gb.md', files.get(EN)) }), 'K02-languages', /en-gb\.md is not a language file/);
  fails(run({ change: (files) => files.set('docs/loose.md', 'x') }), 'K02-languages', /docs\/loose\.md does not belong here/);
});

// ---------------------------------------------------------------------- K03

test('K03 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K03-structure' }).errors, []));

test('K03: a translation with other blocks than the original', () => {
  fails(run({ change: edit(DE, /\n## de. next What\n/, '\n') }), 'K03-structure', /de\.md:\d+ de: block 6 is p, the original has h2 there \(6 blocks here, 7 in en\.md\)/);
  fails(run({ change: edit(DE, /\n2\. .*\n/, '\n') }), 'K03-structure', /de: block 4 is ol with 1 items, the original has ol with 2 items/);
  fails(run({ change: edit('compare/synergy/fr.md', /\n\| fr. Account .*\n/, '\n') }), 'K03-structure', /fr: block 3 is table of 2 rows × 3 columns, the original has table of 3 rows × 3 columns/);
  fails(run({ change: edit(DE, '## de. start you Before', '### de. start you Before') }), 'K03-structure', /de: block 2 is h3, the original has h2/);
});

test('K03: code, addresses, numbers and footnotes of the original must survive', () => {
  fails(run({ change: edit(DE, '`4252`', '`4253`') }), 'K03-structure', /de: block 3: inline code of the original missing or changed: "4252"/, /inline code not in the original: "4253"/);
  fails(run({ change: edit(DE, '(/download/)', '(/de/download/)') }), 'K03-structure', /de: block 4: link address of the original missing or changed: "\/download\/"/);
  fails(run({ change: edit(DE, '(/media/roamkey-512.png)', '(/media/roamkey-512.de.png)') }), 'K03-structure', /de: block 5: picture address of the original missing or changed/);
  fails(run({ change: edit('compare/synergy/de.md', 'Paid[^price]', 'Paid') }), 'K03-structure', /de: block 3: footnote reference of the original missing or changed: "price"/);
  fails(run({ change: edit('changelog/0-19-0/de.md', '18', '17') }), 'K03-structure', /de: block 2: number of the original missing or changed: 18/);
  // A translation may write a number the original spells out.
  assert.deepEqual(run({ change: edit('changelog/0-19-0/de.md', 'de. version. public first The', 'de: Die 1. Version.') }, { rule: 'K03-structure' }).errors, []);
  assert.deepEqual(numbersOf({ type: 'text', value: '1,000 and 1.000 and 1 000, port 4252' }), ['1000', '1000', '1000', '4252']);
});

test('K03: fields that are not translated are the same in every language', () => {
  fails(run({ change: edit(DE, 'published: 2026-12-22', 'published: 2026-12-20') }), 'K03-structure', /de\.md:5 de: field "published" is "2026-12-20", the original has "2026-12-22"/);
  fails(run({ change: edit(DE, 'order: 1', 'order: 2') }), 'K03-structure', /de: field "order" is 2, the original has 1/);
  fails(run({ change: edit('compare/synergy/ja.md', 'checked: 2026-12-23', 'checked: 2026-12-22') }), 'K03-structure', /ja: field "checked"/);
});

test('K03: what the original itself may not contain', () => {
  fails(run({ change: editAll('docs/getting-started', '\n![', '\n<div class="note">x</div>\n\n![') }), 'K03-structure', /en\.md:\d+ contains HTML/);
  fails(run({ change: editAll('docs/getting-started', /\n## (.*\n)/, '\n# $1') }), 'K03-structure', /en\.md:\d+ has a first-level heading/);
  fails(run({ change: editAll('docs/getting-started', /\n## (.*\n)/, '\n#### $1') }), 'K03-structure', /heading level jumps from the title to h4/);
  fails(run({ change: edit(EN, 'RoamKey shares', 'RoamKey shares') }), 'K03-structure', /contains a private-use character/);
});

test('K03: a translation that is the English text', () => {
  const copy = (files) => files.set('guides/software-kvm/de.md', files.get('guides/software-kvm/en.md'));
  fails(run({ change: copy }), 'K03-structure', /de\.md de: the text is the same as the original; it has not been translated/);
});

// ---------------------------------------------------------------------- K04

test('K04 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K04-links' }).errors, []));

test('K04: links inside the site that lead nowhere', () => {
  const link = (to) => ({ change: editAll('docs/getting-started', '(/download/)', `(${to})`) });
  fails(run(link('/docs/nothing/')), 'K04-links', /en\.md:\d+ link "\/docs\/nothing\/": there is no such page/);
  fails(run(link('/download')), 'K04-links', /must end with "\/"/);
  fails(run(link('/zh-hans/download/')), 'K04-links', /starts with the language prefix "\/zh-hans\/"/);
  fails(run(link('http://example.com/')), 'K04-links', /must be https/);
  fails(run(link('../other/')), 'K04-links', /is neither a page of this site/);
  fails(run(link('#nowhere')), 'K04-links', /the article has no heading with the anchor "nowhere" \(it has: before-you-start, what-next\)/);
  fails(run(link('/guides/software-kvm/#nowhere')), 'K04-links', /guides\/software-kvm has no heading with the anchor "nowhere" \(it has: what-it-is, what-it-is-not\)/);
  // An article in 18 languages cannot link to one that exists in two.
  fails(run(link('/blog/hello/')), 'K04-links', /blog\/hello does not exist in zh-hant, ja, /);
  for (const fine of ['/', '/faq/', '/download/#linux', '/compare/', '/changelog/0-19-0/', 'https://example.com/a?b=c#d', 'mailto:hello@example.com']) {
    assert.deepEqual(run(link(fine), { rule: 'K04-links' }).errors, [], fine);
  }
});

test('K04: a link to an address that has moved', () => {
  const redirects = [{ from: '/guides/kvm/', to: '/guides/software-kvm/', date: '2026-12-23' }];
  fails(run({ change: editAll('docs/getting-started', '(/download/)', '(/guides/kvm/)'), data: { 'redirects.json': redirects } }), 'K04-links', /is an old address; link to "\/guides\/software-kvm\/"/);
});

test('the anchors of a translation are those of the original', () => {
  assert.deepEqual(anchorsFor(['Before you start', 'What next', 'What next', 'Main', '日本語 の 見出し', '!!!']), ['before-you-start', 'what-next', 'what-next-2', 'main-2', '日本語-の-見出し', 'section-6']);
  const ctx = loadContent(content(), OPTIONS);
  assert.deepEqual(ctx.articles.find((a) => a.id === 'docs/getting-started').anchors, ['before-you-start', 'what-next']);
});

// ---------------------------------------------------------------------- K05

test('K05 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K05-alt' }).errors, []));

test('K05: pictures without a description, or that do not exist', () => {
  fails(run({ change: edit(DE, '![de. canvas arrangement The]', '![]') }), 'K05-alt', /de\.md:\d+ picture "\/media\/roamkey-512\.png" has no description/);
  fails(run({}, { mediaExists: () => false }), 'K05-alt', /en\.md:\d+ picture "\/media\/roamkey-512\.png" does not exist/);
  fails(run({ change: editAll('docs/getting-started', '(/media/roamkey-512.png)', '(https://example.com/a.png)') }), 'K05-alt', /is not one of the demo pictures under \/media\//);
});

test('K05: the real demo pictures are found, and a missing one is not', () => {
  assert.deepEqual(run({}, { rule: 'K05-alt', mediaExists: undefined }).errors, []);
  const missing = { change: editAll('docs/getting-started', '(/media/roamkey-512.png)', '(/media/no-such-picture.png)') };
  fails(run(missing, { mediaExists: undefined }), 'K05-alt', /no-such-picture\.png" does not exist/);
});

// ---------------------------------------------------------------------- K06

test('K06 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K06-sources' }).errors, []));

test('K06: another product is mentioned without a source', () => {
  const mention = fact('Synergy works the same way.');
  fails(run(mention), 'K06-sources', /en\.md:\d+ mentions Synergy without a source: add a footnote or a link to the outside in the same paragraph/);
  const linked = fact('[Synergy](https://symless.com/synergy) works the same way.');
  assert.deepEqual(run(linked).errors, []);
  // Names are matched as written: "barrier" the word is not Barrier the program.
  assert.deepEqual(run(fact('There is no barrier between them.')).errors, []);
  fails(run(fact('Barrier did this before.')), 'K06-sources', /mentions Barrier without a source/);
});

test('K06: a comparison needs its day of checking and a source for every row', () => {
  fails(run({ change: editAll('compare/synergy', /^checked: .*\n/m, '') }), 'K06-sources', /a comparison needs the field "checked"/);
  fails(run({ change: editAll('compare/synergy', 'Not verified', 'Required') }), 'K06-sources', /en\.md:\d+ table row "Account \| None \| Required" has no footnote; give the source, or write "Not verified"/);
});

test('K06: footnotes must name a source and be used', () => {
  fails(run({ change: editAll('compare/synergy', ', <https://symless.com/synergy/purchase>', '') }), 'K06-sources', /footnote \[\^price\] names no source: it needs an https:\/\/ link/);
  fails(run({ change: editAll('compare/synergy', '[^price] |', '[^systems] |') }), 'K06-sources', /footnote \[\^price\] is not referred to anywhere/);
  fails(run({ change: editAll('compare/synergy', /\n\[\^price\]: .*\n/, '\n') }), 'K06-sources', /en\.md:\d+ footnote \[\^price\] has no definition/);
});

// ---------------------------------------------------------------------- K07

test('K07 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K07-duplicate' }).errors, []));

test('K07: the same title twice in a language', () => {
  // Reported on the newer of the two (the guide is from the 21st, the documentation page from the 22nd).
  fails(run({ change: edit('guides/software-kvm/en.md', 'title: What is a software KVM', 'title: Getting Started!') }), 'K07-duplicate', /docs\/getting-started\/en\.md:2 has the same title as guides\/software-kvm \(en\)/);
  // An article that is online already is the older one, whatever its day.
  const published = { articles: { 'docs/getting-started': { published: '2026-12-22', updated: '2026-12-23', hash: 'x' } }, pendingNotify: [] };
  fails(
    run({ change: edit('guides/software-kvm/en.md', 'title: What is a software KVM', 'title: Getting Started!'), data: { 'published.json': published } }),
    'K07-duplicate',
    /guides\/software-kvm\/en\.md:2 has the same title as docs\/getting-started \(en\)/,
  );
});

test('K07: an article that repeats another', () => {
  const copy = (files) => {
    for (const code of LANGUAGE_CODES) {
      files.set(`guides/kvm-again/${code}.md`, files.get(`guides/software-kvm/${code}.md`).replace(/^title: (.*)$/m, 'title: $1 once more').replace(/^published: .*$/m, 'published: 2026-12-23').replace(/^updated: .*$/m, 'updated: 2026-12-23'));
    }
  };
  // The later one of the two is the copy.
  fails(run({ change: copy }), 'K07-duplicate', /guides\/kvm-again\/en\.md 100% of the text is also in guides\/software-kvm; 40% or more counts as a duplicate/);
});

// ---------------------------------------------------------------------- K08

test('K08 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K08-facts' }).errors, []));

const fact = (text) => ({ change: sayAll('guides/software-kvm', 'Nothing is plugged in.', text) });

test('K08: a version that is not public', () => {
  fails(run(fact('RoamKey 0.20.0 does this.')), 'K08-facts', /en\.md:\d+ version 0\.20\.0 is not a public version \(public: 0\.19\.0, 0\.18\.1, 0\.18\.0\)/);
  fails(run({ change: editAll('guides/software-kvm', 'product: 0.19.0', 'product: 0.17.0') }), 'K08-facts', /en\.md:8 product: 0\.17\.0 is not a public version/);
  assert.deepEqual(run(fact('RoamKey 0.18.1 did this already.')).errors, []);
});

test('K08: a number that contradicts the product', () => {
  fails(run(fact('RoamKey listens on the default port 4242.')), 'K08-facts', /"default port 4242": RoamKey's default port is 4252 .*\(default-port: found 4242, expected 4252\)/);
  fails(run(fact('The clipboard carries text up to 8 KiB.')), 'K08-facts', /clipboard-text-limit: found 8, expected 4/);
  fails(run(fact('The interface comes in 20 languages.')), 'K08-facts', /interface-languages: found 20, expected 18/);
  fails(run(fact('It needs macOS 13 or later.')), 'K08-facts', /macos-minimum: found 13, expected 15/);
  assert.deepEqual(run(fact('It needs macOS 15 or later, Windows 10 or later, and text up to 4 KiB is copied.')).errors, []);
});

test('K08: a claim the product does not support', () => {
  fails(run(fact('You can copy files to Linux as well.')), 'K08-facts', /"You can copy files to Linux as well\.": copying files is not supported on Linux yet .*\(linux-files\)/);
  fails(run(fact('The clipboard also syncs images.')), 'K08-facts', /\(images-and-rich-text\)/);
  fails(run(fact('RoamKey works over the internet too.')), 'K08-facts', /\(beyond-local-network\)/);
  fails(run(fact('RoamKey updates itself in the background.')), 'K08-facts', /\(self-update\)/);
  // The same subjects, said the way they are.
  assert.deepEqual(run(fact('Copying files is not supported on Linux yet. Images are not synced. RoamKey does not update itself.')).errors, []);
});

test('K08: an older public version named as the current one', () => {
  fails(run(fact('The current version of RoamKey is 0.18.1.')), 'K08-facts', /"current version of RoamKey is 0\.18\.1": .*\(current-version: found 0\.18\.1, expected 0\.19\.0\)/);
  fails(run(fact('RoamKey 0.18.0 is the latest release.')), 'K08-facts', /current-version: found 0\.18\.0, expected 0\.19\.0/);
  assert.deepEqual(run(fact('The current version of RoamKey is 0.19.0, and 0.18.1 is not the latest release.')).errors, []);
  // The current version is the one of release.json, not a number written into facts.json.
  fails(run(fact('The latest version is 0.19.0.'), { release: { version: '0.20.0' } }), 'K08-facts', /current-version: found 0\.19\.0, expected 0\.20\.0/);
});

test('K08: a version of Windows or macOS that is too old, named as one that works', () => {
  fails(run(fact('RoamKey runs on Windows 7.')), 'K08-facts', /"RoamKey runs on Windows 7\.": the installer needs 64-bit Windows 10 or later.*\(windows-below-10\)/);
  assert.deepEqual(run(fact('RoamKey runs on Windows 10 and Windows 11, and Windows 7 is not supported.')).errors, []);
  fails(run(fact('RoamKey runs on macOS Sonoma.')), 'K08-facts', /\(macos-below-15\)/);
  assert.deepEqual(run(fact('RoamKey runs on macOS Sequoia, and macOS Sonoma is too old for it.')).errors, []);
});

test('K08: the limit of clipboard text in another unit', () => {
  fails(run(fact('The clipboard carries up to 1 MB of text.')), 'K08-facts', /\(clipboard-text-limit-unit\)/);
  assert.deepEqual(run(fact('The clipboard does not carry 1 MB of text, and a file of 3 GB is copied as a file.')).errors, []);
  fails(run(fact('The clipboard carries text up to 8192 bytes.')), 'K08-facts', /clipboard-text-limit-bytes: found 8192, expected 4096/);
  assert.deepEqual(run(fact('The clipboard carries text up to 4096 bytes.')).errors, []);
});

// ---------------------------------------------------------------------- K09

test('K09 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K09-lead' }).errors, []));

test('K09: the first paragraph must be there, and short', () => {
  const lead = 'A software KVM is a program that sends your keyboard and mouse to another computer over the network.';
  const long = Array.from({ length: 7 }, () => lead).join(' ');
  fails(run({ change: edit('guides/software-kvm/en.md', lead, long) }), 'K09-lead', /en\.md:\d+ the first paragraph has 126 words; it must answer within 60/);
  const han = '这是一段用来说明问题的中文句子。'.repeat(10);
  fails(run({ change: edit('guides/software-kvm/zh-hans.md', /\n\nzh-hans. network.*\n/, `\n\n${han}\n`) }), 'K09-lead', /zh-hans\.md:\d+ the first paragraph has 150 Chinese characters; it must answer within 120/);
  fails(run({ change: editAll('guides/software-kvm', /(\n---\n\n).*\n\n/, '$1') }), 'K09-lead', /en\.md:\d+ the first block must be a paragraph/);
  // The other sections are free to start as they like.
  assert.deepEqual(run({ change: editAll('blog/hello', /(\n---\n\n)/, '$1## A heading first\n\n') }, { rule: 'K09-lead' }).errors, []);
});

// ---------------------------------------------------------------------- K10

test('K10 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K10-wording' }).errors, []));

test('K10: performance figures, disparaging words, claims of partnership', () => {
  fails(run(fact('The pointer arrives within 5 ms.')), 'K10-wording', /en\.md:\d+ "5 ms": a performance figure/);
  fails(run(fact('It is 30% faster than before.')), 'K10-wording', /"30% faster": a performance figure/);
  fails(run(fact('The pointer moves with zero latency.')), 'K10-wording', /"zero latency": a performance figure/);
  fails(run(fact('Other tools are clunky.')), 'K10-wording', /"clunky": a disparaging word/);
  fails(run(fact('RoamKey is developed in partnership with other projects.')), 'K10-wording', /"in partnership with": reads as a partnership or endorsement/);
  assert.deepEqual(run(fact('RoamKey is not affiliated with other projects. Nothing was measured, so no figure is given.')).errors, []);
  fails(run({ change: edit('guides/software-kvm/en.md', /^title: .*$/m, 'title: The laggy alternative') }), 'K10-wording', /en\.md:2 "laggy"/);
});

// ---------------------------------------------------------------------- K11

test('K11 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K11-private' }).errors, []));

// Invented addresses and an invented host name. They are put together from
// parts, so that this file itself holds nothing a scan for private addresses
// would stop at.
const dots = (...parts) => parts.join('.');
const HOME = dots(192, 168, 7, 42);
const OFFICE = dots(10, 0, 0, 5);
const LAB = dots(172, 16, 3, 4);
const NEIGHBOUR = dots(192, 168, 1, 11);
const HOST = dots('backroom-imac', 'local');
const quoted = (text) => text.replace(/[.]/g, '\\.');

test('K11: addresses and names of a private network', () => {
  fails(run(fact(`Type ${HOME} into the field.`)), 'K11-private', new RegExp(`en\\.md:\\d+ "${quoted(HOME)}" looks like an address inside a private network`));
  fails(run(fact(`Type ${OFFICE} into the field.`)), 'K11-private', new RegExp(`"${quoted(OFFICE)}" looks like an address`));
  fails(run({ change: edit('guides/software-kvm/de.md', 'in. plugged is Nothing', HOST) }), 'K11-private', new RegExp(`de\\.md:\\d+ "${quoted(HOST)}" looks like a host name`));
  fails(run({ data: { 'redirects.json': '[]\n', 'notes.txt': `see ${LAB}\n` } }), 'K11-private', new RegExp(`notes\\.txt:1 "${quoted(LAB)}"`));
  // Documentation addresses and the listed examples are fine.
  assert.deepEqual(run(fact('Type 192.168.1.10 or office-pc.local into the field, or 192.0.2.7. Version 10.0.0 of something else, 172.32.0.1 and 8.8.8.8 are not private.'), { rule: 'K11-private' }).errors, []);
  assert.deepEqual(privateDataIn(`192.168.1.10 ${NEIGHBOUR} Studio-Mac.local my.localhost`, ['192.168.1.10', 'studio-mac.local']), [NEIGHBOUR]);
});

test('K11: the private-data patterns of the clone', () => {
  const result = run(fact('Ask on the kestrel-build machine.'), { forbidden: ['kestrel-[a-z]+', '(broken'] });
  fails(result, 'K11-private', /en\.md:\d+ matches one of the private-data patterns of this clone/);
  // The pattern and what it matched stay out of the message.
  assert.ok(!result.errors.some((line) => line.startsWith('K11') && /kestrel-\[/.test(line)));
});

// ---------------------------------------------------------------------- K12

test('K12 passes on the samples', () => assert.deepEqual(run({}, { rule: 'K12-slug' }).errors, []));

const moved = (from, to) => (files) => {
  for (const name of [...files.keys()].filter((key) => key.startsWith(`${from}/`))) {
    files.set(name.replace(from, to), files.get(name));
    files.set(name, null);
  }
};

test('K12: address names', () => {
  fails(run({ change: moved('guides/software-kvm', 'guides/Software_KVM') }), 'K12-slug', /guides\/Software_KVM "Software_KVM" is not an address name/);
  fails(run({ change: moved('changelog/0-19-0', 'changelog/first-release') }), 'K12-slug', /a changelog page is named after its version/);
  fails(run({ change: moved('changelog/0-19-0', 'changelog/0-18-1') }), 'K12-slug', /is named 0-18-1, but its product field says 0\.19\.0/);
});

test('K12: old addresses', () => {
  const redirects = (list) => ({ data: { 'redirects.json': list } });
  assert.deepEqual(run(redirects([{ from: '/guides/kvm/', to: '/guides/software-kvm/', date: '2026-12-23' }])).errors, []);
  fails(run(redirects([{ from: '/guides/software-kvm/', to: '/docs/getting-started/', date: '2026-12-23' }])), 'K12-slug', /guides\/software-kvm has the address \/guides\/software-kvm\/, which redirects\.json sends on/);
  fails(run(redirects([{ from: '/guides/kvm/', to: '/guides/nothing/', date: '2026-12-23' }])), 'K12-slug', /"to" \("\/guides\/nothing\/"\) is not a page of the site/);
  fails(run(redirects([{ from: 'guides/kvm', to: '/guides/software-kvm/', date: '2026-12-23' }])), 'K12-slug', /"from" must be the old address of an article/);
  fails(run(redirects([{ from: '/guides/kvm/', to: '/guides/software-kvm/' }])), 'K12-slug', /"date" must be a day/);
  fails(
    run(redirects([
      { from: '/guides/a/', to: '/guides/b/', date: '2026-12-23' },
      { from: '/guides/b/', to: '/guides/software-kvm/', date: '2026-12-23' },
    ])),
    'K12-slug',
    /redirect "\/guides\/a\/" leads to \/guides\/b\/, which is itself an old address/,
  );
});

test('K12: a published article may not vanish without a forwarding address', () => {
  const published = { articles: { 'guides/kvm': { published: '2026-12-01', updated: '2026-12-01', hash: 'x' } }, pendingNotify: [] };
  fails(run({ data: { 'published.json': published } }), 'K12-slug', /guides\/kvm was published and is gone: if it was renamed, add \{ "from": "\/guides\/kvm\/"/);
  assert.deepEqual(run({ data: { 'published.json': published, 'redirects.json': [{ from: '/guides/kvm/', to: '/guides/software-kvm/', date: '2026-12-23' }] } }).errors, []);
});

// -------------------------------------------------------------------- hints

test('W01: documentation checked against an older version is a hint, not an error', () => {
  const result = run({}, { release: { version: '0.20.0' } });
  assert.deepEqual(result.errors, []);
  assert.equal(result.warnings.length, 2);
  assert.match(result.warnings[0], /^W01-product docs\/getting-started\/en\.md:8 was checked against 0\.19\.0; the current version is 0\.20\.0/);
});

test('W02: a comparison checked 90 days ago is due', () => {
  assert.deepEqual(run({}, { today: '2027-03-22' }).warnings, []); // 89 days
  const result = run({}, { today: '2027-03-23' });
  assert.deepEqual(result.errors, []);
  assert.match(result.warnings.join('\n'), /^W02-review compare\/synergy\/en\.md:8 the facts were checked on 2026-12-23, 90 days ago; check them again and update "checked", or set "outdated: true"$/);
});

test('W02: a comparison already marked as outdated is not told to mark itself', () => {
  const result = run({ change: editAll('compare/synergy', 'checked: 2026-12-23', 'checked: 2026-12-23\noutdated: true') }, { today: '2027-03-23' });
  assert.deepEqual(result.errors, []);
  assert.deepEqual(result.warnings, ['W02-review compare/synergy/en.md:8 the facts were checked on 2026-12-23, 90 days ago; check them again and update "checked"']);
});

// ------------------------------------------------------------------ helpers

test('the hash of an article changes with its text and not with its "updated" line', () => {
  const article = (change) => loadContent(content({ change }), OPTIONS).articles.find((a) => a.id === 'blog/hello');
  const before = articleHash(article());
  assert.equal(articleHash(article(editAll('blog/hello', 'updated: 2026-12-22', 'updated: 2026-12-24'))), before);
  assert.notEqual(articleHash(article(edit('blog/hello/zh-hans.md', 'free', 'gratis'))), before);
});

test('the front matter is read with its line numbers', () => {
  const parsed = parseArticle('---\ntitle: A\nauthor: team\n---\n\nText.\n\n## Heading\n');
  assert.equal(parsed.data.title, 'A');
  assert.equal(parsed.fieldLine('author'), 3);
  assert.equal(parsed.blocks.length, 2);
  assert.equal(parsed.blocks[1].position.start.line, 8);
  assert.equal(parseArticle('Text only.\n').data, null);
});
