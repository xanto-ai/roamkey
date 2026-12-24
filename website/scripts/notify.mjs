#!/usr/bin/env node
// Tells IndexNow (the address-submission service shared by Bing, Yandex and
// others) which pages of roamkey.ai are new or have changed, so that they are
// read again soon (content-contract.md, section 8; research.md, R11).
//
//   node website/scripts/notify.mjs                submit the addresses still waiting in published.json
//   node website/scripts/notify.mjs <address> …    submit these addresses, and the waiting ones with them
//   node website/scripts/notify.mjs --dry-run …    only list what would be submitted
//
// scripts/publish.mjs calls it after a successful upload. Addresses that could
// not be submitted are kept in "pendingNotify" of published.json (in the
// content directory) and go out with the next call; a failure here never
// undoes a publication. The script ends with status 0 when everything was
// accepted or there was nothing to do, with 1 when addresses are left waiting.
//
// The key is the text of website/public/indexnow-key.txt. It is public by
// design: the service reads the same file from https://roamkey.ai/ to see
// that the sender controls the site. It is not a secret and nothing else is
// read or sent.
//
// ROAMKEY_INDEXNOW_ENDPOINT names another address to submit to (a local test
// server in rehearsals); the default is https://api.indexnow.org/indexnow.
// ROAMKEY_CONTENT_DIR names another content directory than website/content.

import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { contentDir } from '../src/data/content-dir.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const website = resolve(here, '..');

export const SITE = 'https://roamkey.ai';
export const DEFAULT_ENDPOINT = 'https://api.indexnow.org/indexnow';
const KEY_FILE = 'indexnow-key.txt';
/** The service takes this many addresses in one request. */
const BATCH = 10_000;
const TIMEOUT = 15_000;

export const endpointOf = (env = process.env) => env.ROAMKEY_INDEXNOW_ENDPOINT || DEFAULT_ENDPOINT;

export function readKey() {
  const file = join(website, 'public', KEY_FILE);
  if (!existsSync(file)) throw new Error(`${file} does not exist: without the key file nothing can be submitted`);
  const key = readFileSync(file, 'utf8').trim();
  if (!/^[A-Za-z0-9-]{8,128}$/.test(key)) throw new Error(`${file} does not hold a key (8 to 128 letters, digits or hyphens)`);
  return key;
}

const unique = (list) => [...new Set(list)];

/**
 * Submits addresses. Never throws for a failed submission: what could not be
 * sent comes back in `pending`.
 * Returns { endpoint, status, submitted, pending, error }; `status` is the
 * HTTP status of the last request, or null when no answer came.
 */
export async function submit(addresses, { endpoint = endpointOf(), key = readKey() } = {}) {
  const list = unique(addresses);
  const foreign = list.filter((address) => !address.startsWith(`${SITE}/`));
  if (foreign.length) throw new Error(`not an address of ${SITE}: ${foreign[0]}`);
  const result = { endpoint, status: null, submitted: 0, pending: [], error: null };
  for (let at = 0; at < list.length; at += BATCH) {
    const batch = list.slice(at, at + BATCH);
    try {
      const response = await fetch(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json; charset=utf-8' },
        body: JSON.stringify({ host: new URL(SITE).host, key, keyLocation: `${SITE}/${KEY_FILE}`, urlList: batch }),
        signal: AbortSignal.timeout(TIMEOUT),
      });
      result.status = response.status;
      // 200: received. 202: received, the key file is still to be read.
      if (response.status === 200 || response.status === 202) result.submitted += batch.length;
      else {
        result.pending.push(...batch);
        result.error = `the service answered ${response.status}`;
      }
    } catch (error) {
      result.status = null;
      result.pending.push(...batch);
      result.error = error.name === 'TimeoutError' ? `no answer within ${TIMEOUT / 1000} seconds` : (error.cause?.message ?? error.message);
    }
  }
  return result;
}

// ------------------------------------------------- the list of waiting addresses

const stateFile = (dir) => join(dir, 'published.json');

export function readState(dir) {
  const file = stateFile(dir);
  const state = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : {};
  return {
    articles: state.articles && typeof state.articles === 'object' ? state.articles : {},
    pendingNotify: Array.isArray(state.pendingNotify) ? state.pendingNotify : [],
  };
}

export function writeState(dir, state) {
  const articles = Object.fromEntries(Object.entries(state.articles).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
  writeFileSync(stateFile(dir), `${JSON.stringify({ articles, pendingNotify: unique(state.pendingNotify) }, null, 2)}\n`);
}

/**
 * Submits the given addresses together with the ones still waiting, and
 * writes the new waiting list. With `dryRun` nothing is sent or written.
 */
export async function notify(addresses, { dir = contentDir(website), dryRun = false, endpoint = endpointOf() } = {}) {
  const state = readState(dir);
  const list = unique([...state.pendingNotify, ...addresses]);
  if (dryRun || list.length === 0) return { endpoint, status: null, submitted: 0, pending: dryRun ? list : [], error: null, addresses: list, dryRun };
  const result = await submit(list, { endpoint });
  if (result.pending.join('\n') !== state.pendingNotify.join('\n')) writeState(dir, { ...state, pendingNotify: result.pending });
  return { ...result, addresses: list, dryRun };
}

async function main() {
  const args = process.argv.slice(2);
  const dryRun = args.includes('--dry-run');
  const unknown = args.filter((arg) => arg.startsWith('--') && arg !== '--dry-run');
  if (unknown.length) {
    console.error(`notify: unknown option ${unknown[0]}`);
    process.exit(2);
  }
  try {
    const result = await notify(args.filter((arg) => !arg.startsWith('--')), { dryRun });
    if (result.addresses.length === 0) console.log('notify: nothing to submit');
    else if (dryRun) {
      console.log(`notify: dry run; ${result.addresses.length} address${result.addresses.length === 1 ? '' : 'es'} would go to ${result.endpoint}:`);
      for (const address of result.addresses) console.log(`  ${address}`);
    } else if (result.pending.length === 0) {
      console.log(`notify: ${result.submitted} address${result.submitted === 1 ? '' : 'es'} submitted to ${result.endpoint} (status ${result.status})`);
    } else {
      console.log(
        `notify: ${result.pending.length} address${result.pending.length === 1 ? '' : 'es'} could not be submitted to ${result.endpoint} (${result.error}); ` +
          `kept in published.json for the next time${result.submitted ? `, ${result.submitted} submitted` : ''}`,
      );
      process.exit(1);
    }
  } catch (error) {
    console.error(`notify: ${error.message}`);
    process.exit(1);
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) await main();
