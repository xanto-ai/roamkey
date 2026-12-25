// Tests for the parts of scripts/publish.mjs that decide without publishing:
// which directory counts as the real content directory, whether an automatic
// run may go on (schedule.json), which topic it writes about (topics.json),
// what it needs before it publishes (one article, its fact check, nothing else
// unpublished), and what a "rejected" line records.
// Run with: pnpm --dir website test
//
// Everything happens in temporary directories. The command is only started
// with --auto-next, --dry-run, --record-rejected, or with a schedule that is
// off, and never with a place to publish to: nothing is built or uploaded.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { checkContent } from '../scripts/content-check.mjs';
import {
  NO_PICTURES,
  NO_TOPICS,
  NOT_READY,
  PAUSED,
  articleFindings,
  autoNext,
  automaticArticles,
  automaticGate,
  changedPaths,
  effectsOf,
  publishedCommit,
  rejectedArticle,
  sameDirectory,
  siteDiff,
  siteFindings,
  workingCopyFindings,
} from '../scripts/publish.mjs';

const website = join(dirname(fileURLToPath(import.meta.url)), '..');
const script = join(website, 'scripts', 'publish.mjs');

const made = [];
after(() => {
  for (const dir of made) rmSync(dir, { recursive: true, force: true });
});
const temp = () => {
  const dir = mkdtempSync(join(tmpdir(), 'roamkey-publish-'));
  made.push(dir);
  return dir;
};

// ------------------------------------------------------------------ samples

const ON = { enabled: true, perWeek: 2, days: ['tue', 'fri'], failures: 0, pausedReason: null };
const OFF = { ...ON, enabled: false, pausedReason: 'paused by the maintainer' };
const topic = (id, status) => ({ id, question: `Question ${id}?`, section: 'guides', evidence: 'a sample', status, article: status === 'published' ? 'blog/hello' : null });
const TOPICS = [topic('t1', 'published'), topic('t2', 'dropped'), topic('t3', 'pending'), topic('t4', 'pending')];

const article = (title, sentence) => `---
title: ${title}
description: A sample article that exists only for the tests of the publishing script.
author: team
published: 2026-12-22
updated: 2026-12-22
coverAlt: The logo of RoamKey
languages: [en]
---

![Three computers side by side](/media/hero.en.webp)

${sentence}
`;

/** The registry of the pictures, with the one the sample articles show. */
const MEDIA = {
  pictures: [
    {
      name: 'hero', address: '/media/hero.en.webp', kind: 'drawing', animated: true, languages: 'en-zh', scale: 1,
      shows: 'Three computers side by side', topics: ['a subject'], product: '0.19.0', made: '2026-12-22', source: 'docs/tour/build.mjs', license: 'own work',
    },
  ],
};

/** A content directory: the real fact and product lists, the given data files and articles (id → text of en.md). */
function content({ schedule = ON, topics = TOPICS, articles = { 'blog/hello': article('Hello', 'RoamKey 0.19.0 is the first public version.') } } = {}) {
  const dir = temp();
  for (const name of ['facts.json', 'products.json']) cpSync(join(website, 'content', name), join(dir, name));
  const data = { 'schedule.json': schedule, 'topics.json': topics, 'media.json': MEDIA };
  for (const [name, value] of Object.entries(data)) {
    if (value !== null) writeFileSync(join(dir, name), typeof value === 'string' ? value : `${JSON.stringify(value, null, 2)}\n`);
  }
  for (const [id, text] of Object.entries(articles)) {
    mkdirSync(join(dir, id), { recursive: true });
    writeFileSync(join(dir, id, 'en.md'), text);
  }
  return dir;
}

const read = (dir, name) => readFileSync(join(dir, name), 'utf8');
const json = (dir, name) => JSON.parse(read(dir, name));
const lines = (dir) => (existsSync(join(dir, 'publish-log.jsonl')) ? read(dir, 'publish-log.jsonl').trim().split('\n').map((line) => JSON.parse(line)) : []);

/** An article written by an automatic run, a complete entry of its fact check, and a file with such entries. */
const written = article('Hello', 'RoamKey 0.19.0 is the first public version.').replace('languages:', 'topic: t3\nlanguages:');
const fact = (id, more = {}) => ({ id, by: 'independent agent', date: '2026-12-24', claims: 3, result: 'confirmed', ...more });
function factFile(entries) {
  const file = join(temp(), 'fact-check.json');
  writeFileSync(file, JSON.stringify(entries));
  return file;
}

/** The text and the time of the last change of every file directly in the directory's data set. */
const snapshot = (dir) =>
  ['schedule.json', 'topics.json', 'published.json', 'publish-log.jsonl'].map((name) => {
    const file = join(dir, name);
    return existsSync(file) ? `${name} ${statSync(file).mtimeMs} ${readFileSync(file, 'utf8')}` : `${name} (none)`;
  });

/** Starts the command with a content directory and without any place to publish to. */
function command(dir, ...args) {
  const env = { ...process.env, ROAMKEY_CONTENT_DIR: dir };
  for (const name of ['ROAMKEY_DEPLOY_HOST', 'ROAMKEY_DEPLOY_PATH', 'ROAMKEY_DEPLOY_LOCAL', 'ROAMKEY_INDEXNOW_ENDPOINT']) delete env[name];
  return spawnSync(process.execPath, [script, ...args], { env, encoding: 'utf8' });
}

// --------------------------------------------- the real content directory

test('the same directory is recognised however its path is written', () => {
  const base = temp();
  const real = join(base, 'website', 'content');
  mkdirSync(real, { recursive: true });
  symlinkSync(real, join(base, 'link'));
  symlinkSync(join(base, 'website'), join(base, 'site'));

  assert.ok(sameDirectory(real, real));
  assert.ok(sameDirectory(`${real}/`, real), 'a slash at the end');
  assert.ok(sameDirectory(join(base, 'website', '.', 'content', '..', 'content'), real), 'dots on the way');
  assert.ok(sameDirectory(join(base, 'link'), real), 'a symlink to the directory');
  assert.ok(sameDirectory(join(base, 'site', 'content'), real), 'a symlink on the way');
  assert.ok(!sameDirectory(join(base, 'website'), real));
  assert.ok(!sameDirectory(temp(), real));

  // A directory that does not exist is compared by its resolved path, behind the real path of what exists.
  assert.ok(sameDirectory(join(base, 'site', 'missing/'), join(base, 'website', 'missing')));
  assert.ok(!sameDirectory(join(base, 'website', 'missing'), real));

  // On a volume that ignores letter case the other spelling is the same directory too.
  if (existsSync(join(base, 'WEBSITE', 'CONTENT'))) assert.ok(sameDirectory(join(base, 'WEBSITE', 'CONTENT'), real), 'other letter case');
});

test('a rehearsal with the real content directory records and submits nothing, however the directory is named', () => {
  const base = temp();
  const real = join(base, 'website', 'content');
  mkdirSync(real, { recursive: true });
  symlinkSync(real, join(base, 'link'));
  const rehearsal = { ROAMKEY_DEPLOY_LOCAL: join(base, 'target'), ROAMKEY_INDEXNOW_ENDPOINT: 'http://localhost:1/indexnow' };

  for (const spelled of [real, `${real}/`, join(base, 'link'), `${join(base, 'link')}/`]) {
    const effects = effectsOf(spelled, rehearsal, real);
    assert.deepEqual({ records: effects.records, submits: effects.submits }, { records: false, submits: false }, spelled);
  }
  // A content directory of its own records there, and submits only to a named endpoint.
  const own = temp();
  assert.deepEqual(effectsOf(own, rehearsal, real), { rehearsal: true, ownContent: true, records: true, submits: true });
  assert.deepEqual(effectsOf(own, { ROAMKEY_DEPLOY_LOCAL: join(base, 'target') }, real), { rehearsal: true, ownContent: true, records: true, submits: false });
  // A real publication records and submits.
  assert.deepEqual(effectsOf(real, {}, real), { rehearsal: false, ownContent: false, records: true, submits: true });
});

// ------------------------------------------------------------ the schedule

test('the schedule decides whether an automatic run goes on', () => {
  assert.deepEqual(automaticGate(content()), { on: true, schedule: ON });

  const off = automaticGate(content({ schedule: OFF }));
  assert.equal(off.on, false);
  assert.equal(off.status, PAUSED);
  assert.match(off.line, /^automatic publishing is paused: paused by the maintainer \(/);

  // Only "enabled": true switches it on.
  assert.equal(automaticGate(content({ schedule: { ...ON, enabled: 'yes' } })).status, PAUSED);
  assert.match(automaticGate(content({ schedule: { ...OFF, pausedReason: null } })).line, /paused: no reason given/);
  const none = automaticGate(content({ schedule: null }));
  assert.equal(none.status, PAUSED);
  assert.match(none.line, /^automatic publishing is paused: there is no .*schedule\.json$/);

  // A schedule that cannot be read is an error, not a pause.
  assert.equal(automaticGate(content({ schedule: '{ "enabled": tr' })).status, 1);
  assert.equal(automaticGate(content({ schedule: '[]' })).status, 1);
  assert.equal(PAUSED, 3);
});

test('--auto-next: paused means status 3 and nothing written', () => {
  const dir = content({ schedule: OFF });
  const before = snapshot(dir);
  const result = autoNext(dir);
  assert.equal(result.status, PAUSED);
  assert.equal(result.topic, undefined);
  assert.match(result.line, /^automatic publishing is paused: paused by the maintainer/);
  assert.deepEqual(snapshot(dir), before);

  // Paused comes first: an empty list of topics does not touch a schedule that is off.
  const empty = content({ schedule: OFF, topics: [] });
  const emptyBefore = snapshot(empty);
  assert.equal(autoNext(empty).status, PAUSED);
  assert.deepEqual(snapshot(empty), emptyBefore);
});

test('--auto-next: no pending topic switches the schedule off with the reason', () => {
  const topics = [topic('t1', 'published'), topic('t2', 'dropped')];
  const dir = content({ schedule: { ...ON, failures: 1 }, topics });
  const result = autoNext(dir);
  assert.equal(result.status, PAUSED);
  assert.equal(result.line, 'automatic publishing is switched off, no topics left: tell the maintainer (schedule.json, "pausedReason")');
  assert.deepEqual(json(dir, 'schedule.json'), { ...ON, failures: 1, enabled: false, pausedReason: 'no topics left' });
  assert.equal(NO_TOPICS, 'no topics left');
  assert.deepEqual(json(dir, 'topics.json'), topics);

  // The next call finds it paused, for that reason, and writes nothing.
  const before = snapshot(dir);
  const again = autoNext(dir);
  assert.equal(again.status, PAUSED);
  assert.match(again.line, /^automatic publishing is paused: no topics left/);
  assert.deepEqual(snapshot(dir), before);
});

test('--auto-next: the first pending topic in the order of the file, unchanged', () => {
  const dir = content();
  const before = snapshot(dir);
  assert.deepEqual(autoNext(dir), { status: 0, topic: TOPICS[2] });
  assert.deepEqual(snapshot(dir), before);
});

test('--auto-next: a topic that needs a picture is passed over', () => {
  const waiting = { ...topic('t3', 'pending'), needsPicture: 'the settings window with the shortcut' };
  const dir = content({ topics: [TOPICS[0], waiting, TOPICS[3]] });
  const before = snapshot(dir);
  assert.deepEqual(autoNext(dir), { status: 0, topic: TOPICS[3] });
  assert.deepEqual(snapshot(dir), before);

  // Only such topics are left: the schedule is switched off and says why.
  const last = content({ topics: [TOPICS[0], waiting] });
  const result = autoNext(last);
  assert.equal(result.status, PAUSED);
  assert.equal(result.line, 'automatic publishing is switched off, the topics left need pictures: tell the maintainer (schedule.json, "pausedReason")');
  assert.deepEqual(json(last, 'schedule.json'), { ...ON, enabled: false, pausedReason: NO_PICTURES });
  assert.deepEqual(json(last, 'topics.json'), [TOPICS[0], waiting]);
});

test('--auto-next: topics that cannot be read are an error and switch nothing off', () => {
  for (const topics of [null, '[ { "id": ', { id: 't1' }]) {
    const dir = content({ topics });
    const before = snapshot(dir);
    const result = autoNext(dir);
    assert.equal(result.status, 1);
    assert.match(result.line, /topics\.json (?:cannot be read|must be a list).*nothing was changed$/);
    assert.deepEqual(snapshot(dir), before);
  }
});

test('the command: --auto-next prints the topic as one JSON object, or the pause', () => {
  const next = command(content(), '--auto-next');
  assert.equal(next.status, 0, next.stderr);
  assert.deepEqual(JSON.parse(next.stdout), TOPICS[2]);
  assert.equal(next.stdout.trim().split('\n').length, 1);

  const paused = command(content({ schedule: OFF }), '--auto-next');
  assert.equal(paused.status, 3);
  assert.match(paused.stdout, /^publish: automatic publishing is paused: paused by the maintainer .*\n$/);

  const used = content({ topics: [topic('t1', 'published')] });
  const none = command(used, '--auto-next');
  assert.equal(none.status, 3);
  assert.equal(none.stdout, 'publish: automatic publishing is switched off, no topics left: tell the maintainer (schedule.json, "pausedReason")\n');
  assert.equal(json(used, 'schedule.json').enabled, false);

  const mixed = command(content(), '--auto-next', '--dry-run');
  assert.equal(mixed.status, 2);
  assert.match(mixed.stderr, /--auto-next stands alone/);
});

test('the command: --auto refuses to publish while the schedule is off', () => {
  for (const args of [['--auto'], ['--auto', '--dry-run']]) {
    const dir = content({ schedule: OFF, articles: { 'blog/hello': article('Hello', 'RoamKey 0.19.0 is here.'), 'blog/new': article('New', 'A new article waits here.') } });
    const before = snapshot(dir);
    const result = command(dir, ...args);
    assert.equal(result.status, 3, result.stdout + result.stderr);
    assert.equal(result.stdout, 'publish: automatic publishing is paused: paused by the maintainer (schedule.json, "enabled" is not true). Nothing was checked, built, uploaded, submitted or written\n');
    assert.deepEqual(snapshot(dir), before);
  }
});

test('the command: --auto goes on while the schedule is on, and without it the schedule is not asked', () => {
  const dir = content({ articles: { 'blog/hello': written } });
  const on = command(dir, '--auto', '--dry-run', '--fact-check', factFile([fact('blog/hello')]));
  assert.equal(on.status, 0, on.stdout + on.stderr);
  assert.match(on.stdout, /publish: the working copy and the site files since the last publication are not looked at: the content directory is not the one of this repository/);
  assert.match(on.stdout, /publish: dry run: the check passed/);

  // By hand: a schedule that is off stops nothing.
  const byHand = command(content({ schedule: OFF }), '--dry-run');
  assert.equal(byHand.status, 0, byHand.stdout + byHand.stderr);
  assert.match(byHand.stdout, /publish: dry run: the check passed/);
});

// ------------------------------------------- what an automatic run needs

const change = (id, action, topicId) => ({ id, action, data: topicId ? { topic: topicId } : {} });

test('an automatic run publishes exactly one new article with a topic', () => {
  const one = change('guides/one', 'new', 't3');
  assert.deepEqual(articleFindings([one], [fact('guides/one')]), []);
  assert.deepEqual(articleFindings([], []), ['there is no new article']);

  // Whatever else is new or changed is named; the article with the topic is the one that is meant.
  const others = articleFindings([change('docs/by-hand', 'new'), one, change('compare/old', 'updated', 't1')], [fact('guides/one')]);
  assert.deepEqual(others, ['an automatic run publishes exactly one new article, here guides/one; the others have to be published by hand first:', '  new     docs/by-hand', '  changed compare/old']);

  const two = [one, change('guides/two', 'new', 't4')];
  assert.deepEqual(automaticArticles(two).map(({ id }) => id), ['guides/one', 'guides/two']);
  assert.deepEqual(articleFindings(two, two.map(({ id }) => fact(id))), ['an automatic run publishes exactly one new article; the others have to be published by hand first:', '  new     guides/one', '  new     guides/two']);

  assert.deepEqual(articleFindings([change('guides/one', 'new')], [fact('guides/one')]), ['guides/one has no "topic": it is not an article of an automatic run']);
  assert.deepEqual(articleFindings([change('guides/one', 'updated', 't3')], [fact('guides/one')]), ['there is no new article', 'an automatic run publishes exactly one new article; the others have to be published by hand first:', '  changed guides/one']);
});

test('an automatic run needs a complete fact check of its article', () => {
  const touched = [change('guides/one', 'new', 't3')];
  const incomplete = [
    [],
    [fact('guides/one-more')],
    ...[{ by: ' ' }, { by: undefined }, { result: '' }, { date: undefined }, { date: '24.12.2026' }, { claims: 0 }, { claims: 1.5 }, { claims: '3' }, { claims: undefined }].map((more) => [fact('guides/one', more)]),
  ];
  for (const factCheck of incomplete) {
    const findings = articleFindings(touched, factCheck);
    assert.equal(findings.length, 1, JSON.stringify(factCheck));
    assert.match(findings[0], /^guides\/one has no complete fact check: --fact-check needs an entry/);
  }
  assert.deepEqual(articleFindings(touched, [fact('guides/other', { claims: 0 }), fact('guides/one')]), []);
});

/** The output of "git status --porcelain -z". */
const status = (...fields) => fields.map((field) => `${field}\0`).join('');

test('the paths of git status: non-ASCII names, spaces, and both names of a renamed file', () => {
  assert.deepEqual(changedPaths(''), []);
  assert.deepEqual(changedPaths(status(' M website/src/a.astro', '?? website/content/guides/你好 世界.md', 'D  website/b')), ['website/src/a.astro', 'website/content/guides/你好 世界.md', 'website/b']);
  assert.deepEqual(changedPaths(status('R  website/new é.md', 'website/old "é".md', ' M website/c')), ['website/new é.md', 'website/old "é".md', 'website/c']);
  // The origin of a copy did not change.
  assert.deepEqual(changedPaths(status('C  website/copy.md', 'website/origin.md', ' M website/c')), ['website/copy.md', 'website/c']);
});

test('the working copy may differ by the files of the article and the data files, and by nothing else', () => {
  const ids = ['guides/one'];
  const own = ['?? website/content/guides/one/en.md', '?? website/content/guides/one/zh-hans.md'];
  const data = ['topics.json', 'published.json', 'publish-log.jsonl', 'schedule.json'].map((name) => ` M website/content/${name}`);
  assert.deepEqual(workingCopyFindings('', ids), []);
  assert.deepEqual(workingCopyFindings(status(...own, ...data), ids), []);

  const others = [
    'website/content/guides/one-more/en.md', // begins like the article
    'website/content/guides/one.md',
    'website/content/facts.json',
    'website/content/media.json',
    'website/media/windows/window-allow.en.webp',
    'website/content/guides/topics.json',
    'website/src/pages/index.astro',
    'docs/tour/wallpapers/壁纸.svg',
  ];
  for (const path of others) {
    assert.deepEqual(workingCopyFindings(status(...own, ` M ${path}`), ids), ['the working copy has other uncommitted changes, which would go online with the article:', `  ${path}`]);
  }
  // A file moved into the article is missing where it was.
  assert.deepEqual(workingCopyFindings(status('R  website/content/guides/one/en.md', 'website/content/blog/old/en.md'), ids).slice(1), ['  website/content/blog/old/en.md']);

  // Ten paths are listed, and git that fails is a finding too.
  const many = workingCopyFindings(status(...Array.from({ length: 12 }, (_, at) => `?? website/src/${at}`)), ids);
  assert.equal(many.length, 12);
  assert.equal(many.at(-1), '  and 2 more');
  assert.equal(workingCopyFindings(null, ids).length, 1);
});

test('the site files since the last publication: its commit, and what changed', () => {
  const [a, b] = ['a'.repeat(40), 'b'.repeat(40)];
  const logged = (...entries) => entries.map((entry) => `${JSON.stringify(entry)}\n`).join('');
  assert.equal(publishedCommit(logged({ result: 'published', commit: a }, { result: 'published', commit: b }, { result: 'rejected' })), b);
  // The last publication counts, also when only an earlier one has a commit.
  assert.equal(publishedCommit(logged({ result: 'published', commit: a }, { result: 'published' })), null);
  for (const commit of [null, '', 'HEAD', '--output=x', a.slice(0, 12)]) assert.equal(publishedCommit(logged({ result: 'published', commit })), null, String(commit));
  assert.equal(publishedCommit(''), null);
  assert.equal(publishedCommit(`${logged({ result: 'published', commit: a })}not JSON\n`), a);

  assert.deepEqual(siteFindings(a, ''), []);
  assert.deepEqual(siteFindings(a, 'website/src/é.astro\0docs/assets/tour/x.webp\0'), ['site files changed since the last publication (commit aaaaaaaaaaaa); they have to be published by hand first:', '  website/src/é.astro', '  docs/assets/tour/x.webp']);
  assert.match(siteFindings(null, null)[0], /has no commit.*publish by hand first$/);
  assert.match(siteFindings(a, null)[0], /^git cannot compare .*publish by hand first$/);
});

test('the site files since the last publication: pictures and their registry count, articles do not', () => {
  const dir = temp();
  const run = (...args) => {
    const { status, stdout, stderr } = spawnSync('git', ['-c', 'user.name=test', '-c', 'user.email=test@example.com', '-c', 'commit.gpgsign=false', ...args], { cwd: dir, encoding: 'utf8' });
    assert.equal(status, 0, stderr);
    return stdout.trim();
  };
  const commit = (...paths) => {
    for (const path of paths) {
      mkdirSync(dirname(join(dir, path)), { recursive: true });
      writeFileSync(join(dir, path), `${Math.random()}\n`);
    }
    run('add', '-A');
    run('commit', '-q', '-m', 'sample');
    return run('rev-parse', 'HEAD');
  };
  run('init', '-q');
  const first = commit('website/src/a.astro', 'website/content/media.json');
  const second = commit('website/content/guides/one/en.md', 'website/content/topics.json', 'docs/GUIDE.md');
  assert.equal(siteDiff(first, dir), '');
  commit('website/content/media.json', 'website/media/windows/window-allow.en.webp', 'docs/assets/tour/grid-nine.webp');
  assert.deepEqual(siteDiff(second, dir).split('\0').filter(Boolean).sort(), ['docs/assets/tour/grid-nine.webp', 'website/content/media.json', 'website/media/windows/window-allow.en.webp']);
  assert.equal(siteDiff('0'.repeat(40), dir), null);
});

test('the command: --auto that is not ready names everything, ends with status 4 and writes and counts nothing', () => {
  for (const args of [['--auto'], ['--auto', '--dry-run']]) {
    const dir = content({ articles: { 'blog/hello': written, 'blog/by-hand': article('By hand', 'Somebody else is writing this one.') } });
    const before = snapshot(dir);
    const result = command(dir, ...args);
    assert.equal(result.status, NOT_READY, result.stdout + result.stderr);
    assert.match(result.stdout, /not ready, something else has to be settled first:\n.*here blog\/hello; the others.*\n.*new {5}blog\/by-hand\n.*blog\/hello has no complete fact check/);
    assert.match(result.stdout, /nothing was built, uploaded, submitted, written or counted\. This is not a rejection: keep the article's files and tell the maintainer\n$/);
    assert.deepEqual(snapshot(dir), before);
  }
  assert.equal(NOT_READY, 4);

  // The schedule and the check come first.
  assert.equal(command(content({ schedule: OFF, articles: REFUSED }), '--auto', '--dry-run').status, PAUSED);
  assert.equal(command(content({ articles: REFUSED }), '--auto', '--dry-run').status, 1);
});

// ------------------------------------------------------ a rejected article

const REFUSED = { 'blog/hello': article('Hello', 'RoamKey 0.19.0 is the first public version.'), 'guides/three-screens': article('Does it work with three screens?', 'RoamKey 0.20.0 works with three screens.') };

test('what a rejected line says about an article: its title and what the check finds in its files', () => {
  const dir = content({ articles: REFUSED });
  const ctx = checkContent(dir, { release: { version: '0.19.0' }, today: '2026-12-24', forbidden: [], mediaExists: () => true });
  const record = rejectedArticle(ctx, { articles: {} }, 'guides/three-screens');
  assert.equal(record.found, true);
  assert.deepEqual(record.articles, [{ id: 'guides/three-screens', title: 'Does it work with three screens?', action: 'new' }]);
  assert.equal(record.check.errors > 0, true);
  assert.equal(record.check.rules.includes('K08-facts'), true);

  // Another article's problems are not counted, and a published article is "updated".
  const other = rejectedArticle(ctx, { articles: { 'blog/hello': { published: '2026-12-22', updated: '2026-12-22', hash: 'x' } } }, 'blog/hello');
  assert.deepEqual(other, { found: true, articles: [{ id: 'blog/hello', title: 'Hello', action: 'updated' }], check: { errors: 0, warnings: 0, rules: [] } });

  assert.deepEqual(rejectedArticle(ctx, { articles: {} }, 'guides/gone'), { found: false, articles: [{ id: 'guides/gone', title: null, action: null }], check: null });
});

test('the command: --record-rejected --article records title and check result while the files are there', () => {
  const dir = content({ articles: REFUSED });
  const result = command(dir, '--record-rejected', 'the version is not public', '--article', 'guides/three-screens');
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /publish: {3}rejected guides\/three-screens {2}"Does it work with three screens\?": the check finds \d+ errors? \(.*K08-facts.*\) and \d+ hints? in its files/);

  const [line] = lines(dir);
  assert.equal(line.result, 'rejected');
  assert.equal(line.reason, 'the version is not public');
  assert.deepEqual(line.articles, [{ id: 'guides/three-screens', title: 'Does it work with three screens?', action: 'new' }]);
  assert.equal(line.check.errors > 0, true);
  assert.equal(line.check.rules.includes('K08-facts'), true);
  assert.equal(json(dir, 'schedule.json').failures, 1);
  assert.equal(json(dir, 'schedule.json').enabled, true);
});

test('the command: --record-rejected after the files were removed says so and still records the reason and the id', () => {
  const dir = content();
  const result = command(dir, '--record-rejected', 'the fact check found a claim without a source', '--article', 'guides/three-screens');
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /publish: guides\/three-screens has no files in .* \(removed already\?\): its title and check result cannot be recorded, only the id and the reason/);

  const [line] = lines(dir);
  assert.deepEqual(line.articles, [{ id: 'guides/three-screens', title: null, action: null }]);
  assert.equal(line.check, null);
  assert.equal(line.reason, 'the fact check found a claim without a source');
  assert.equal(json(dir, 'schedule.json').failures, 1);
});

test('the command: two rejections in a row switch the schedule off, and --auto does not stand in the way of the record', () => {
  const dir = content({ articles: REFUSED });
  assert.equal(command(dir, '--record-rejected', 'first', '--article', 'guides/three-screens').status, 0);
  const second = command(dir, '--auto', '--record-rejected', 'second', '--article', 'guides/three-screens');
  assert.equal(second.status, 0, second.stdout + second.stderr);
  assert.match(second.stdout, /automatic publishing is switched off after 2 rejections in a row: tell the maintainer/);
  assert.deepEqual(json(dir, 'schedule.json'), { ...ON, enabled: false, failures: 2, pausedReason: '2 automatic articles in a row were rejected' });
  assert.equal(lines(dir).length, 2);

  // From here an automatic run stops at its first step.
  const next = command(dir, '--auto-next');
  assert.equal(next.status, 3);
  assert.match(next.stdout, /paused: 2 automatic articles in a row were rejected/);
});

test('the command: --record-rejected without --article works as before and says what is missing', () => {
  const dir = content({ articles: {} });
  const result = command(dir, '--record-rejected', 'nothing could be written');
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /no article is named in this record: give --article/);
  assert.deepEqual(lines(dir)[0].articles, []);
  assert.equal(json(dir, 'schedule.json').failures, 1);
});

test('the command: --article must name an article and belongs to --record-rejected', () => {
  for (const [args, message] of [
    [['--article', 'guides/three-screens'], /--article belongs to --record-rejected/],
    [['--record-rejected', 'why', '--article', 'three-screens'], /--article needs <section>\/<address name>/],
    [['--record-rejected', 'why', '--article', 'pages/three-screens'], /--article needs <section>\/<address name>/],
    [['--record-rejected', 'why', '--article', 'guides/Three_Screens'], /--article needs <section>\/<address name>/],
    [['--record-rejected', 'why', '--article'], /--article needs a value/],
  ]) {
    const dir = content();
    const before = snapshot(dir);
    const result = command(dir, ...args);
    assert.equal(result.status, 2, args.join(' '));
    assert.match(result.stderr, message);
    assert.deepEqual(snapshot(dir), before);
  }
});
