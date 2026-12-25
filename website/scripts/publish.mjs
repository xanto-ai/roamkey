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
//   node website/scripts/publish.mjs --auto-next            the first step of an automatic run: print the next topic
//   node website/scripts/publish.mjs --auto …               publish as an automatic run: only while the schedule is on
//   node website/scripts/publish.mjs --record-rejected "<reason>" --article <section>/<address name>
//                                                           publish nothing: write a "rejected" line for an automatic
//                                                           article that did not make it, and count the failure
//
// When the check or the upload fails, the site stays as it was, nothing is
// recorded as published and the script ends with status 1. A failed
// notification does not undo a publication: the addresses wait in
// published.json and go out with the next one.
//
// Automatic publishing is governed by schedule.json of the content directory.
// Publishing by hand (without --auto) does not ask it and stays possible
// while it is off.
//
//   --auto-next  stands alone and publishes nothing. While "enabled" is not
//                true it prints why automatic publishing is paused, writes
//                nothing and ends with status 3. When topics.json has no topic
//                with status "pending" it sets "enabled" to false and
//                "pausedReason" to "no topics left", prints the line for the
//                maintainer and ends with status 3. Otherwise it prints the
//                first pending topic of topics.json as one JSON object and
//                ends with status 0; the topic is not changed. A topic with
//                "needsPicture" is passed over: the picture it needs does not
//                exist yet. When only such topics are left, that switches the
//                schedule off too ("the topics left need pictures").
//   --auto       with or without --dry-run: while "enabled" is not true the
//                script ends with status 3 before the check; nothing is built,
//                uploaded, submitted or written. It does not apply to
//                --record-rejected. After the check it goes on only when all of
//                this is so, and otherwise names everything that is not and ends
//                with status 4:
//                  - exactly one article is new, it has a "topic", and no other
//                    article is new or changed
//                  - --fact-check has a complete entry for that article
//                  - nothing else is uncommitted in website, docs/assets/tour
//                    and docs/tour/wallpapers, besides the data files that the
//                    scripts write
//                  - no site file outside website/content, and no change to the
//                    registry of the pictures (website/content/media.json), was
//                    committed since the last publication ("commit" in
//                    publish-log.jsonl)
//                The last two are about this repository: with a content directory
//                of its own (a rehearsal) they are skipped.
//   --record-rejected  must run while the files of the refused article are
//                still there: with --article the line carries its title and
//                what the check finds in its files at that moment (number of
//                errors and hints, the rules that failed). When the files are
//                gone already, the script says so and records the reason with
//                the id alone. Two rejections in a row switch the schedule off.
//
// Status: 0 done; 1 the check, the upload or a data file failed; 2 wrong
// usage; 3 automatic publishing is paused (nothing was done, nothing is wrong);
// 4 --auto only: not ready, something else has to be settled first. That is no
// rejection: nothing was built, uploaded, submitted, written or counted. Keep
// the article's files, do not run --record-rejected, and tell the maintainer.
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

import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, existsSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { SECTIONS, contentDir } from '../src/data/content-dir.mjs';
import { articleHash, checkContent, formatProblem, localDay, shown } from './content-check.mjs';
import { SITE, endpointOf, notify, readState, writeState } from './notify.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');
const repo = resolve(website, '..');

/** After this many rejected automatic articles in a row the schedule is switched off (contract, section 10). */
const MAX_FAILURES = 2;
/** The status of "automatic publishing is paused": nothing was done and nothing is wrong. */
export const PAUSED = 3;
/** The status of "not ready": the article may be fine, but something else has to be settled first. */
export const NOT_READY = 4;
/** "pausedReason" when the last pending topic is used up (contract, section 10). */
export const NO_TOPICS = 'no topics left';
/** The same when pending topics are left, but each waits for a picture that has to be made first. */
export const NO_PICTURES = 'the topics left need pictures';
/** What the site is built from. A change in there goes online with the next publication. */
const SITE_PATHS = ['website', 'docs/assets/tour', 'docs/tour/wallpapers'];
const CONTENT = 'website/content';
/** Unlike the other data files, this one decides how pages that are online look: which file, which size, which note under it. */
const MEDIA_REGISTRY = `${CONTENT}/media.json`;
/** The data files of the content directory that may differ from the last commit when an automatic run publishes. */
const DATA_FILES = ['topics.json', 'published.json', 'publish-log.jsonl', 'schedule.json'].map((name) => `${CONTENT}/${name}`);
/** At most this many paths are listed for one finding. */
const MAX_LISTED = 10;

const say = (line) => console.log(`publish: ${line}`);
const plural = (count, word, many = `${word}s`) => `${count} ${count === 1 ? word : many}`;

function usage(message) {
  console.error(`publish: ${message}`);
  console.error('usage: node website/scripts/publish.mjs [--auto] [--dry-run] [--fact-check <file>]');
  console.error('       node website/scripts/publish.mjs --auto-next');
  console.error('       node website/scripts/publish.mjs --record-rejected "<reason>" [--article <section>/<address name>] [--fact-check <file>]');
  process.exit(2);
}

function options(args) {
  const out = { dryRun: false, factCheck: [], rejected: null, article: null, auto: false, autoNext: false };
  for (let at = 0; at < args.length; at += 1) {
    const arg = args[at];
    const value = () => {
      const next = args[(at += 1)];
      if (next === undefined || next.startsWith('--')) usage(`${arg} needs a value`);
      return next;
    };
    if (arg === '--') continue; // left in by some package runners: "pnpm run content:publish -- --dry-run"
    if (arg === '--dry-run') out.dryRun = true;
    else if (arg === '--auto') out.auto = true;
    else if (arg === '--auto-next') out.autoNext = true;
    else if (arg === '--article') {
      out.article = value();
      const [section, slug, ...rest] = out.article.split('/');
      if (rest.length || !SECTIONS.includes(section) || !/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug ?? '')) {
        usage(`--article needs <section>/<address name>, as in guides/what-is-a-software-kvm; got "${out.article}"`);
      }
    } else if (arg === '--record-rejected') out.rejected = value().trim() || usage('--record-rejected needs a reason');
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
  if (out.autoNext && args.some((arg) => arg !== '--auto-next' && arg !== '--')) usage('--auto-next stands alone');
  if (out.article !== null && out.rejected === null) usage('--article belongs to --record-rejected');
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

/** The real path of a directory; of one that does not exist, the real path of the part that does, with the rest. */
function realPath(path) {
  const full = resolve(path);
  try {
    // The native call also gives the letter case of the volume back.
    return realpathSync.native(full);
  } catch {
    const parent = dirname(full);
    return parent === full ? full : join(realPath(parent), basename(full));
  }
}

/** Whether two paths are the same directory, however they are written: a slash at the end, a symlink on the way, other letter case. */
export const sameDirectory = (a, b) => realPath(a) === realPath(b);

/**
 * What a publication does besides the upload. A rehearsal with the real
 * content directory records nothing and submits nothing; with a content
 * directory of its own it records there and submits only to a named endpoint.
 */
export function effectsOf(dir, env = process.env, real = join(website, 'content')) {
  const rehearsal = Boolean(env.ROAMKEY_DEPLOY_LOCAL);
  const ownContent = !sameDirectory(dir, real);
  return {
    rehearsal,
    ownContent,
    records: !rehearsal || ownContent,
    submits: !rehearsal || (ownContent && Boolean(env.ROAMKEY_INDEXNOW_ENDPOINT)),
  };
}

/**
 * Whether an automatic run may go on, as schedule.json of the content
 * directory says. Nothing is written.
 * Returns { on: true, schedule }, or { on: false, status, line } with status
 * PAUSED (switched off) or 1 (the file cannot be read).
 */
export function automaticGate(dir) {
  const file = join(dir, 'schedule.json');
  if (!existsSync(file)) return { on: false, status: PAUSED, line: `automatic publishing is paused: there is no ${shown(file)}` };
  let schedule;
  try {
    schedule = JSON.parse(readFileSync(file, 'utf8'));
  } catch (error) {
    return { on: false, status: 1, line: `${shown(file)} cannot be read (${error.message})` };
  }
  if (!schedule || typeof schedule !== 'object' || Array.isArray(schedule)) return { on: false, status: 1, line: `${shown(file)} must be an object with "enabled"` };
  if (schedule.enabled !== true) {
    const reason = typeof schedule.pausedReason === 'string' && schedule.pausedReason.trim() ? schedule.pausedReason.trim() : 'no reason given';
    return { on: false, status: PAUSED, line: `automatic publishing is paused: ${reason} (schedule.json, "enabled" is not true)` };
  }
  return { on: true, schedule };
}

/**
 * The first step of an automatic run (--auto-next): the first pending topic
 * of topics.json, in the order of the file.
 * Returns { status: 0, topic }, or { status, line } when there is nothing to
 * write about. schedule.json is written in one case only: the schedule is on
 * and no pending topic is left that has its pictures, which switches it off.
 */
export function autoNext(dir) {
  const gate = automaticGate(dir);
  if (!gate.on) return { status: gate.status, line: gate.line };
  const file = join(dir, 'topics.json');
  let topics;
  try {
    topics = JSON.parse(readFileSync(file, 'utf8'));
  } catch (error) {
    return { status: 1, line: `${shown(file)} cannot be read (${error.message}); nothing was changed` };
  }
  if (!Array.isArray(topics)) return { status: 1, line: `${shown(file)} must be a list; nothing was changed` };
  const pending = topics.filter((entry) => entry?.status === 'pending');
  const topic = pending.find((entry) => !entry.needsPicture);
  if (topic) return { status: 0, topic };
  const reason = pending.length ? NO_PICTURES : NO_TOPICS;
  writeJson(join(dir, 'schedule.json'), { ...gate.schedule, enabled: false, pausedReason: reason });
  return { status: PAUSED, line: `automatic publishing is switched off, ${reason}: tell the maintainer (schedule.json, "pausedReason")` };
}

/**
 * What a "rejected" line says about the article named by --article: its
 * title and what the check found in its files. `found` is false when the
 * article has no files (any more): then only the id is known.
 */
export function rejectedArticle(ctx, state, id) {
  const article = ctx.articles.find((entry) => entry.id === id);
  if (!article || article.files.size === 0) return { found: false, articles: [{ id, title: null, action: null }], check: null };
  const title = article.files.get(article.original)?.parsed.data?.title;
  const inside = (problem) => problem.file.startsWith(`${article.dir}${sep}`);
  const errors = ctx.errors.filter(inside);
  return {
    found: true,
    articles: [{ id, title: typeof title === 'string' ? title : null, action: state.articles[id] ? 'updated' : 'new' }],
    // The rules, not the messages: a message can quote the text that was refused.
    check: { errors: errors.length, warnings: ctx.warnings.filter(inside).length, rules: [...new Set(errors.map((problem) => problem.rule))].sort() },
  };
}

/** What git prints for these arguments in this repository, or null when it fails. It takes no lock: others may be working here. */
function git(...args) {
  return gitIn(repo, ...args);
}
function gitIn(cwd, ...args) {
  const { status, stdout } = spawnSync('git', ['--no-optional-locks', ...args], { cwd, encoding: 'utf8' });
  return status === 0 ? stdout : null;
}

/** The site files that differ between a commit and HEAD, separated by NUL; null when git fails. Articles are not among them, the registry of the pictures is. */
export function siteDiff(commit, cwd = repo) {
  // Without renames both the old and the new name are listed. An excluded
  // path cannot be included again, so the registry is asked about separately.
  const diff = (...paths) => gitIn(cwd, 'diff', '--name-only', '-z', '--no-renames', commit, 'HEAD', '--', ...paths);
  const parts = [diff(...SITE_PATHS, `:(exclude)${CONTENT}`), diff(MEDIA_REGISTRY)];
  return parts.includes(null) ? null : parts.join('');
}

/** The paths, one per line, and how many more there are. */
function listing(paths) {
  const out = paths.slice(0, MAX_LISTED).map((path) => `  ${path}`);
  if (paths.length > MAX_LISTED) out.push(`  and ${paths.length - MAX_LISTED} more`);
  return out;
}

const hasTopic = ({ data }) => typeof data.topic === 'string' && data.topic.trim() !== '';

/** The new articles an automatic run can mean: those with a topic, or without any such, all new ones. It may publish only if this is one. */
export function automaticArticles(touched) {
  const fresh = touched.filter((change) => change.action === 'new');
  const written = fresh.filter(hasTopic);
  return written.length ? written : fresh;
}

/** Whether the record of the fact check has a complete entry for this article. */
const factChecked = (factCheck, id) =>
  factCheck.some(
    (entry) =>
      entry.id === id &&
      [entry.by, entry.result].every((text) => typeof text === 'string' && text.trim() !== '') &&
      /^\d{4}-\d{2}-\d{2}$/.test(entry.date) &&
      Number.isInteger(entry.claims) &&
      entry.claims > 0,
  );

/** What keeps an automatic run from publishing these new and changed articles with this fact check, as lines to print; none when nothing does. */
export function articleFindings(touched, factCheck) {
  const candidates = automaticArticles(touched);
  const one = candidates.length === 1 ? candidates[0] : null;
  const others = touched.filter((change) => change !== one);
  const out = [];
  if (candidates.length === 0) out.push('there is no new article');
  if (others.length) {
    out.push(`an automatic run publishes exactly one new article${one ? `, here ${one.id}` : ''}; the others have to be published by hand first:`);
    out.push(...others.map((change) => `  ${change.action === 'new' ? 'new    ' : 'changed'} ${change.id}`));
  }
  if (one && !hasTopic(one)) out.push(`${one.id} has no "topic": it is not an article of an automatic run`);
  for (const { id } of candidates) {
    if (!factChecked(factCheck, id)) out.push(`${id} has no complete fact check: --fact-check needs an entry with this "id", "by", "date" (YYYY-MM-DD), "claims" (more than 0) and "result"`);
  }
  return out;
}

/** The paths in the output of "git status --porcelain -z"; of a renamed file both names. */
export function changedPaths(output) {
  const out = [];
  const fields = output.split('\0');
  for (let at = 0; at < fields.length; at += 1) {
    if (!fields[at]) continue;
    const state = fields[at].slice(0, 2);
    out.push(fields[at].slice(3));
    // The next field is the name before; after a copy that file is still as it was.
    if (/[RC]/.test(state)) {
      at += 1;
      if (state.includes('R')) out.push(fields[at]);
    }
  }
  return out;
}

/** What is uncommitted besides these articles and the data files, as lines to print. `output` is null when git failed. */
export function workingCopyFindings(output, ids) {
  if (output === null) return ['git cannot tell what is uncommitted in the working copy'];
  const others = changedPaths(output).filter((path) => !DATA_FILES.includes(path) && !ids.some((id) => path.startsWith(`${CONTENT}/${id}/`)));
  return others.length ? ['the working copy has other uncommitted changes, which would go online with the article:', ...listing(others)] : [];
}

/** The commit of the last publication in the text of publish-log.jsonl, or null when that line has none. */
export function publishedCommit(text) {
  let commit = null;
  for (const line of text.split('\n')) {
    try {
      const entry = JSON.parse(line);
      if (entry?.result === 'published') commit = entry.commit;
    } catch {
      // An empty line, or one that is not JSON: not a publication.
    }
  }
  return typeof commit === 'string' && /^([0-9a-f]{40}|[0-9a-f]{64})$/.test(commit) ? commit : null;
}

/** What was committed to the site since the last publication, as lines to print. `output` is that of siteDiff(), null when git failed. */
export function siteFindings(commit, output) {
  if (commit === null) return ['the last publication in publish-log.jsonl has no commit, so what changed in the site since then is unknown: publish by hand first'];
  if (output === null) return [`git cannot compare the last publication (commit ${commit}) with HEAD: publish by hand first`];
  const paths = output.split('\0').filter(Boolean);
  return paths.length ? [`site files changed since the last publication (commit ${commit.slice(0, 12)}); they have to be published by hand first:`, ...listing(paths)] : [];
}

/** The findings about this repository: the working copy, and the site files since the last publication. */
function repositoryFindings(logFile, ids) {
  const commit = publishedCommit(existsSync(logFile) ? readFileSync(logFile, 'utf8') : '');
  return [
    ...workingCopyFindings(git('status', '--porcelain', '-z', '--untracked-files=all', '--', ...SITE_PATHS), ids),
    ...siteFindings(commit, commit && siteDiff(commit)),
  ];
}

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
  const { dryRun, factCheck, rejected, article: rejectedId, auto, autoNext: asksNext } = options(process.argv.slice(2));
  const dir = contentDir(website);
  if (!existsSync(dir)) {
    console.error(`publish: the content directory ${shown(dir)} does not exist`);
    process.exit(2);
  }

  // An automatic run asks the schedule first: for its topic, and again before it publishes.
  if (asksNext) {
    const next = autoNext(dir);
    if (next.topic) console.log(JSON.stringify(next.topic));
    else if (next.status === PAUSED) say(next.line);
    else console.error(`publish: ${next.line}`);
    process.exit(next.status);
  }
  if (auto && rejected === null) {
    const gate = automaticGate(dir);
    if (!gate.on) {
      if (gate.status === PAUSED) say(`${gate.line}. Nothing was checked, built, uploaded, submitted or written`);
      else console.error(`publish: ${gate.line}`);
      process.exit(gate.status);
    }
  }

  const { rehearsal, ownContent, records, submits } = effectsOf(dir);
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
    // With --article the line is about that article alone, whatever else is
    // new in the directory; without it, about everything new or changed.
    const named = rejectedId === null ? null : rejectedArticle(ctx, state, rejectedId);
    if (named && !named.found) say(`${rejectedId} has no files in ${shown(dir)} (removed already?): its title and check result cannot be recorded, only the id and the reason`);
    if (!named && listed.length === 0) say('no article is named in this record: give --article <section>/<address name> while its files are still there, to put the title and the check result on record');
    log({ time: new Date().toISOString(), release: null, articles: named ? named.articles : listed, check: named ? named.check : check, factCheck, notify: null, result: 'rejected', reason: rejected });
    if (named?.found) {
      const { title } = named.articles[0];
      const failed = named.check.rules.length ? ` (${named.check.rules.join(', ')})` : '';
      say(`  rejected ${rejectedId}  "${title ?? ''}": the check finds ${plural(named.check.errors, 'error')}${failed} and ${plural(named.check.warnings, 'hint')} in its files`);
    }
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

  // An automatic run publishes its one article and nothing else.
  if (auto) {
    const findings = articleFindings(touched, factCheck);
    if (ownContent && !rehearsal && !dryRun) findings.push('the content directory is not the one of this repository: an automatic run may only rehearse with it (ROAMKEY_DEPLOY_LOCAL)');
    else if (ownContent) say('the working copy and the site files since the last publication are not looked at: the content directory is not the one of this repository');
    else findings.push(...repositoryFindings(logFile, automaticArticles(touched).map(({ id }) => id)));
    if (findings.length) {
      say('not ready, something else has to be settled first:');
      for (const line of findings) say(`  ${line}`);
      say("nothing was built, uploaded, submitted, written or counted. This is not a rejection: keep the article's files and tell the maintainer");
      process.exit(NOT_READY);
    }
  }

  const stamps = touched.map((change) => ({ change, day: newUpdated(change, today) })).filter(({ day }) => day);
  const addresses = addressesOf(changes);
  const endpoint = endpointOf();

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

  // 3. Build, check, upload. The commit is asked before: one made during the build may not be in it.
  const commit = git('rev-parse', '--verify', 'HEAD')?.trim() || null;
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
    log({ time: new Date().toISOString(), release: deployed.release, commit, articles: listed, check, factCheck, notify: notified, result: 'published', reason: null });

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
