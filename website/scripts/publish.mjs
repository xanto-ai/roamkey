#!/usr/bin/env node
// Publishes the site with its articles (content-contract.md, sections 8 to 10):
//
//   1. the publishing check (scripts/content-check.mjs); with an error
//      nothing else happens
//   2. "updated" of an article whose text changed since it was published,
//      and whose "updated" did not, becomes today in all its language files
//   3. scripts/deploy.sh: sharing pictures, build, the check of the build,
//      upload, switch (it stops by itself when one of them fails)
//   4. the new and changed addresses go to IndexNow (scripts/notify.mjs)
//   5. published.json and one line in publish-log.jsonl are written
//
//   node website/scripts/publish.mjs                        publish
//   node website/scripts/publish.mjs --dry-run              step 1 only, and what the other steps would do
//   node website/scripts/publish.mjs --fact-check <file>    put the record of the independent fact check into the log line
//   node website/scripts/publish.mjs --record-rejected "<reason>"
//                                                           publish nothing: write a "rejected" line for an automatic
//                                                           article that did not make it, and count the failure
//
// When the check or the upload fails, the site stays as it was, nothing is
// recorded as published and the script ends with status 1. A failed
// notification does not undo a publication: the addresses wait in
// published.json and go out with the next one.
//
// Where it publishes to is said by the environment, as for deploy.sh:
// ROAMKEY_DEPLOY_HOST with ROAMKEY_DEPLOY_PATH, or ROAMKEY_DEPLOY_LOCAL for a
// rehearsal on this machine. What a rehearsal puts into a local directory is
// not online, so it must not count as published: with the real content
// directory (website/content) a rehearsal records nothing and submits
// nothing. With a content directory of its own (ROAMKEY_CONTENT_DIR) it
// records there, and submits only to an address named by
// ROAMKEY_INDEXNOW_ENDPOINT, never to the real IndexNow.
//
// No secret is read. The file given to --fact-check is a JSON list of
// { "id", "by", "date", "claims", "result" }.

import { spawn } from 'node:child_process';
import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { contentDir } from '../src/data/content-dir.mjs';
import { articleHash, checkContent, formatProblem, localDay, shown } from './content-check.mjs';
import { SITE, endpointOf, notify, readState, writeState } from './notify.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');
const repo = resolve(website, '..');

/** After this many rejected automatic articles in a row the schedule is switched off (contract, section 10). */
const MAX_FAILURES = 2;

const say = (line) => console.log(`publish: ${line}`);
const plural = (count, word, many = `${word}s`) => `${count} ${count === 1 ? word : many}`;

function usage(message) {
  console.error(`publish: ${message}`);
  console.error('usage: node website/scripts/publish.mjs [--dry-run] [--fact-check <file>] [--record-rejected "<reason>"]');
  process.exit(2);
}

function options(args) {
  const out = { dryRun: false, factCheck: [], rejected: null };
  for (let at = 0; at < args.length; at += 1) {
    const arg = args[at];
    const value = () => {
      const next = args[(at += 1)];
      if (next === undefined || next.startsWith('--')) usage(`${arg} needs a value`);
      return next;
    };
    if (arg === '--') continue; // left in by some package runners: "pnpm run content:publish -- --dry-run"
    if (arg === '--dry-run') out.dryRun = true;
    else if (arg === '--record-rejected') out.rejected = value().trim() || usage('--record-rejected needs a reason');
    else if (arg === '--fact-check') {
      const file = resolve(value());
      try {
        out.factCheck = JSON.parse(readFileSync(file, 'utf8'));
      } catch (error) {
        usage(`cannot read the fact check ${file}: ${error.message}`);
      }
      if (!Array.isArray(out.factCheck) || out.factCheck.some((entry) => !entry || typeof entry !== 'object' || typeof entry.id !== 'string' || typeof entry.result !== 'string')) {
        usage(`${file} must be a list of { "id", "by", "date", "claims", "result" }`);
      }
    } else usage(`unknown option ${arg}`);
  }
  return out;
}

/** What differs from the published state: new articles and articles whose text changed. */
export function changesOf(ctx, state) {
  const out = [];
  for (const article of ctx.articles) {
    const original = article.files.get(article.original);
    if (!original?.parsed.data) continue;
    const known = state.articles[article.id];
    const hash = articleHash(article);
    const action = !known ? 'new' : known.hash !== hash ? 'updated' : null;
    out.push({ article, id: article.id, title: String(original.parsed.data.title ?? ''), hash, known, action, data: original.parsed.data });
  }
  return out;
}

/** The addresses that are new or show something new after these changes. */
export function addressesOf(changes) {
  const out = [];
  const prefix = (code) => (code === 'en' ? '' : `/${code}`);
  for (const { article, action } of changes) {
    if (!action) continue;
    for (const code of article.declared.filter((language) => article.files.has(language))) {
      out.push(`${SITE}${prefix(code)}/${article.section}/${article.slug}/`);
      // A new article also appears in the list of its section and, outside
      // the documentation, among the latest on the home page.
      if (action === 'new') {
        out.push(`${SITE}${prefix(code)}/${article.section}/`);
        if (article.section !== 'docs') out.push(`${SITE}${prefix(code)}/`);
      }
    }
  }
  return [...new Set(out)];
}

/** The day "updated" must become, or null when it can stay. */
function newUpdated(change, today) {
  if (change.action !== 'updated') return null;
  const written = change.data.updated;
  // The author already wrote a later day than the published one: keep it.
  if (typeof written === 'string' && written > change.known.updated) return null;
  return written === today ? null : today;
}

function setUpdated(article, day) {
  for (const file of article.files.values()) {
    // The first "updated:" line is the one of the front matter.
    const text = file.text.replace(/^updated:.*$/m, `updated: ${day}`);
    if (text !== file.text) writeFileSync(file.path, text);
  }
}

function readJson(file, fallback) {
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch {
    return fallback;
  }
}
const writeJson = (file, value) => writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);

/** Runs deploy.sh, showing what it prints, and returns its status and the name of the release. */
function deploy() {
  return new Promise((done) => {
    const child = spawn('bash', [join(here, 'deploy.sh')], { cwd: repo, stdio: ['inherit', 'pipe', 'inherit'] });
    let seen = '';
    child.stdout.on('data', (chunk) => {
      process.stdout.write(chunk);
      seen = (seen + chunk.toString('utf8')).slice(-4000);
    });
    child.on('error', (error) => done({ status: 1, release: null, error: error.message }));
    child.on('close', (status) => done({ status, release: seen.match(/current -> releases\/(\S+)/)?.[1] ?? null }));
  });
}

async function main() {
  const { dryRun, factCheck, rejected } = options(process.argv.slice(2));
  const dir = contentDir(website);
  if (!existsSync(dir)) {
    console.error(`publish: the content directory ${shown(dir)} does not exist`);
    process.exit(2);
  }
  const rehearsal = Boolean(process.env.ROAMKEY_DEPLOY_LOCAL);
  const ownContent = dir !== join(website, 'content');
  const today = localDay();
  const logFile = join(dir, 'publish-log.jsonl');
  const scheduleFile = join(dir, 'schedule.json');
  const log = (entry) => appendFileSync(logFile, `${JSON.stringify(entry)}\n`);

  // 1. The check.
  const ctx = checkContent(dir);
  for (const problem of [...ctx.errors, ...ctx.warnings]) console.log(formatProblem(problem));
  const check = { errors: ctx.errors.length, warnings: ctx.warnings.length };
  const state = readState(dir);
  const changes = changesOf(ctx, state);
  const touched = changes.filter((change) => change.action);
  const listed = touched.map(({ id, title, action }) => ({ id, title, action }));
  say(`content directory ${shown(dir)}: ${plural(changes.length, 'article')}, ${touched.filter((c) => c.action === 'new').length} new, ${touched.filter((c) => c.action === 'updated').length} changed`);
  for (const change of touched) say(`  ${change.action === 'new' ? 'new    ' : 'changed'} ${change.id}  "${change.title}"`);

  if (rejected !== null) {
    // An automatic article that did not make it: one line, one failure more.
    log({ time: new Date().toISOString(), release: null, articles: listed, check, factCheck, notify: null, result: 'rejected', reason: rejected });
    say(`recorded as rejected in ${shown(logFile)}: ${rejected}`);
    if (existsSync(scheduleFile)) {
      const schedule = readJson(scheduleFile, {});
      schedule.failures = (Number.isInteger(schedule.failures) ? schedule.failures : 0) + 1;
      if (schedule.failures >= MAX_FAILURES && schedule.enabled) {
        schedule.enabled = false;
        schedule.pausedReason = `${schedule.failures} automatic articles in a row were rejected`;
        say(`automatic publishing is switched off after ${schedule.failures} rejections in a row: tell the maintainer (schedule.json, "pausedReason")`);
      } else say(`schedule.json: failures is now ${schedule.failures}`);
      writeJson(scheduleFile, schedule);
    }
    return;
  }

  if (check.errors) {
    say(`the check failed with ${plural(check.errors, 'error')}; nothing was uploaded and nothing was recorded`);
    process.exit(1);
  }

  const stamps = touched.map((change) => ({ change, day: newUpdated(change, today) })).filter(({ day }) => day);
  const addresses = addressesOf(changes);
  const endpoint = endpointOf();
  const records = !rehearsal || ownContent;
  const submits = !rehearsal || (ownContent && Boolean(process.env.ROAMKEY_INDEXNOW_ENDPOINT));

  if (dryRun) {
    for (const { change, day } of stamps) say(`  "updated" of ${change.id} would become ${day} (it is ${change.data.updated})`);
    const waiting = state.pendingNotify.length;
    say(`${plural(addresses.length, 'address', 'addresses')} would be submitted to ${endpoint}${waiting ? `, and ${waiting} still waiting from before` : ''}`);
    say(`dry run: the check passed (${plural(check.errors, 'error')}, ${plural(check.warnings, 'hint')}). Nothing was built, uploaded or written`);
    return;
  }

  if (!rehearsal && !(process.env.ROAMKEY_DEPLOY_HOST && process.env.ROAMKEY_DEPLOY_PATH)) {
    usage('nowhere to publish to: set ROAMKEY_DEPLOY_HOST and ROAMKEY_DEPLOY_PATH, or ROAMKEY_DEPLOY_LOCAL for a rehearsal');
  }
  if (rehearsal) {
    say(`rehearsal (ROAMKEY_DEPLOY_LOCAL): ${submits ? `addresses go to ${endpoint}` : 'nothing is submitted to IndexNow'}; ${records ? 'the result is recorded in the content directory named by ROAMKEY_CONTENT_DIR' : 'nothing is recorded as published'}`);
  }

  // 2. The day of the last change.
  if (records) {
    for (const { change, day } of stamps) {
      setUpdated(change.article, day);
      change.updated = day;
      say(`  "updated" of ${change.id} is now ${day}`);
    }
  }

  // 3. Build, check, upload.
  const deployed = await deploy();
  if (deployed.status !== 0 && deployed.status !== 3) {
    say(`the upload did not happen (deploy.sh ended with status ${deployed.status}${deployed.error ? `: ${deployed.error}` : ''}); the site is unchanged and nothing was recorded as published`);
    process.exit(1);
  }
  if (deployed.status === 3) say('the new release is online, but deploy.sh could not tidy up afterwards (see its warning above)');

  // 4. Tell the search engines.
  let notified = { endpoint: null, status: null, submitted: 0, pending: state.pendingNotify.length, skipped: true };
  if (submits) {
    try {
      const result = await notify(addresses, { dir, endpoint });
      notified = { endpoint: result.endpoint, status: result.status, submitted: result.submitted, pending: result.pending.length };
      if (result.addresses.length === 0) say('no address to submit');
      else if (result.pending.length === 0) say(`${plural(result.submitted, 'address', 'addresses')} submitted to ${result.endpoint} (status ${result.status})`);
      else say(`${plural(result.pending.length, 'address', 'addresses')} could not be submitted to ${result.endpoint} (${result.error}); they wait in published.json and go out with the next publication`);
    } catch (error) {
      // The publication stands; the addresses are kept for the next one.
      notified = { endpoint, status: null, submitted: 0, pending: state.pendingNotify.length + addresses.length };
      const waiting = readState(dir);
      writeState(dir, { ...waiting, pendingNotify: [...waiting.pendingNotify, ...addresses] });
      say(`the addresses could not be submitted (${error.message}); they wait in published.json`);
    }
  }

  // 5. The record.
  if (records) {
    const after = readState(dir); // notify.mjs may have changed the waiting list
    for (const change of touched) {
      after.articles[change.id] = {
        published: change.known?.published ?? change.data.published,
        updated: change.updated ?? change.data.updated,
        hash: change.hash,
      };
    }
    writeState(dir, after);
    log({ time: new Date().toISOString(), release: deployed.release, articles: listed, check, factCheck, notify: notified, result: 'published', reason: null });

    // An automatic article that made it: the count starts again, its topic is done.
    if (existsSync(scheduleFile)) {
      const schedule = readJson(scheduleFile, null);
      if (schedule && schedule.failures) writeJson(scheduleFile, { ...schedule, failures: 0 });
    }
    const topicsFile = join(dir, 'topics.json');
    const topics = existsSync(topicsFile) ? readJson(topicsFile, null) : null;
    if (Array.isArray(topics)) {
      let marked = 0;
      for (const change of touched.filter((c) => c.action === 'new' && typeof c.data.topic === 'string')) {
        const topic = topics.find((entry) => entry?.id === change.data.topic);
        if (topic && topic.status !== 'published') {
          topic.status = 'published';
          topic.article = change.id;
          marked += 1;
        }
      }
      if (marked) writeJson(topicsFile, topics);
    }
  }

  say(
    `published${deployed.release ? ` as release ${deployed.release}` : ''}: ${plural(touched.length, 'article')} new or changed` +
      `${records ? `, recorded in ${shown(logFile)}` : ', not recorded (rehearsal with the real content directory)'}`,
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();
