#!/usr/bin/env node
// What needs a person's attention in the content sections
// (content-contract.md, section 8):
//
//   node website/scripts/review.mjs         the whole report
//   node website/scripts/review.mjs --due   only the comparisons due for review, one per line:
//                                           <section>/<address name> <day of the last check> <days since>
//
// The report lists the comparisons whose facts were checked 90 days ago or
// longer, how many topics wait to be written, the last publications, the
// addresses still waiting for IndexNow, and whether automatic publishing is
// on. Nothing is changed and nothing is sent. The script always ends with
// status 0 unless the content directory cannot be read.
//
// ROAMKEY_CONTENT_DIR names another content directory than website/content.

import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { contentDir } from '../src/data/content-dir.mjs';
import { dueForReview, loadContent, shown } from './content-check.mjs';

const website = resolve(dirname(fileURLToPath(import.meta.url)), '..');
/** How many of the last publications the report shows. */
const RECENT = 5;

const dir = contentDir(website);
if (!existsSync(dir)) {
  console.error(`review: the content directory ${shown(dir)} does not exist`);
  process.exit(2);
}
const ctx = loadContent(dir, { forbidden: [] });
const due = dueForReview(ctx).sort((a, b) => b.days - a.days);

if (process.argv.includes('--due')) {
  for (const { article, checked, days } of due) console.log(`${article.id} ${checked} ${days}`);
  process.exit(0);
}

const say = (line) => console.log(`review: ${line}`);
const plural = (count, word, many = `${word}s`) => `${count} ${count === 1 ? word : many}`;
const readJson = (name) => {
  try {
    return JSON.parse(readFileSync(join(dir, name), 'utf8'));
  } catch {
    return null;
  }
};

say(`content directory ${shown(dir)}, ${plural(ctx.articles.length, 'article')}, today is ${ctx.today}`);

const comparisons = ctx.articles.filter((article) => article.section === 'compare');
say(`comparisons due for review (facts checked 90 days ago or longer): ${due.length} of ${comparisons.length}`);
for (const { article, checked, days } of due) console.log(`  ${article.id}  checked ${checked}, ${days} days ago`);
const marked = comparisons.filter((article) => article.files.get(article.original)?.parsed.data?.outdated === true);
if (marked.length) say(`comparisons marked "outdated: true": ${marked.map((article) => article.id).join(', ')}`);

const topics = readJson('topics.json');
if (!Array.isArray(topics)) say('topics: there is no topics.json yet');
else {
  const count = (status) => topics.filter((topic) => topic?.status === status).length;
  say(`topics waiting to be written: ${count('pending')} (of ${topics.length}; ${count('published')} published, ${count('dropped')} dropped)`);
}

const schedule = readJson('schedule.json');
if (!schedule) say('automatic publishing: there is no schedule.json');
else {
  const rhythm = `${schedule.perWeek ?? '?'} a week, on ${(schedule.days ?? []).join(', ') || 'no day'}`;
  say(
    schedule.enabled
      ? `automatic publishing is on: ${rhythm}; failures in a row: ${schedule.failures ?? 0}`
      : `automatic publishing is off${schedule.pausedReason ? ` (${schedule.pausedReason})` : ''}: ${rhythm} when on; failures in a row: ${schedule.failures ?? 0}`,
  );
}

const logFile = join(dir, 'publish-log.jsonl');
const lines = existsSync(logFile) ? readFileSync(logFile, 'utf8').split('\n').filter((line) => line.trim()) : [];
if (lines.length === 0) say('publications: none recorded yet');
else {
  say(`publications: ${lines.length} recorded, the last ${Math.min(RECENT, lines.length)}:`);
  for (const line of lines.slice(-RECENT).reverse()) {
    let entry;
    try {
      entry = JSON.parse(line);
    } catch {
      console.log('  (a line of publish-log.jsonl that is not JSON)');
      continue;
    }
    const articles = (entry.articles ?? []).map((article) => `${article.id} ${article.action}`).join(', ') || 'no article';
    const sent = entry.notify
      ? entry.notify.skipped
        ? 'IndexNow not asked'
        : `IndexNow ${entry.notify.status ?? 'no answer'}: ${entry.notify.submitted} submitted, ${entry.notify.pending} waiting`
      : '';
    console.log(`  ${entry.time}  ${entry.result}${entry.release ? `  release ${entry.release}` : ''}  ${articles}${sent ? `  ${sent}` : ''}${entry.reason ? `  reason: ${entry.reason}` : ''}`);
  }
}

const waiting = readJson('published.json')?.pendingNotify ?? [];
say(`${plural(waiting.length, 'address', 'addresses')} waiting for IndexNow${waiting.length ? ' (node website/scripts/notify.mjs submits them)' : ''}`);
