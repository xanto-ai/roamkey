// Where the articles and their data files are: website/content, unless the
// environment variable ROAMKEY_CONTENT_DIR names another directory (used for
// rehearsals and for samples that must fail the checks; it is not a secret).
// A relative value is resolved against the repository root, like the other
// ROAMKEY_* paths.
//
// Plain JavaScript without dependencies besides Node, because the build
// (content.config.ts, data/content.ts) and every script under scripts/ ask
// this one function.

import { isAbsolute, join, resolve } from 'node:path';

/** The five sections, in the order menus and lists show them. */
export const SECTIONS = ['docs', 'compare', 'guides', 'blog', 'changelog'];

/** The 18 language codes, which are also the file names of an article. */
export const LANGUAGE_CODES = [
  'en', 'zh-hans', 'zh-hant', 'ja', 'ko', 'de', 'fr', 'es', 'pt-br',
  'it', 'nl', 'pl', 'ru', 'tr', 'ar', 'hi', 'id', 'vi',
];

/**
 * @param {string} website  absolute path of the website/ directory
 * @param {Record<string, string | undefined>} [env]
 */
export function contentDir(website, env = process.env) {
  const chosen = env.ROAMKEY_CONTENT_DIR;
  if (!chosen) return join(website, 'content');
  return isAbsolute(chosen) ? chosen : resolve(website, '..', chosen);
}
