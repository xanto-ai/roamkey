// The articles: five collections, one per section, read from
// <content>/<section>/<address name>/<language>.md. The fields of the front
// matter are those of content-contract.md, section 2; a field nobody knows is
// an error. scripts/content-check.mjs checks the same fields (and much more)
// with messages that name the rule; this schema is what the build itself
// refuses.
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';
import { SECTIONS, contentDir } from './data/content-dir.mjs';

// The build runs with website/ as the working directory (see i18n/index.ts).
const root = contentDir(process.cwd());

// YAML reads an unquoted 2026-12-24 as a date; the site wants the text.
const day = z.preprocess(
  (value) => (value instanceof Date ? value.toISOString().slice(0, 10) : value),
  z.string().regex(/^\d{4}-\d{2}-\d{2}$/),
);
const version = z.string().regex(/^\d+\.\d+\.\d+$/);

const common = {
  title: z.string().min(1),
  description: z.string().min(1),
  author: z.literal('team'),
  published: day,
  updated: day,
  coverAlt: z.string().min(1),
  outdated: z.boolean().optional(),
  related: z.array(z.string().regex(/^[a-z]+\/[a-z0-9]+(-[a-z0-9]+)*$/)).max(3).optional(),
  languages: z.array(z.string()).min(1).optional(),
  topic: z.string().optional(),
};

const schemas = {
  docs: z.strictObject({
    ...common,
    product: version,
    order: z.number().int(),
    guide: z.array(z.string()).min(1),
  }),
  compare: z.strictObject({ ...common, checked: day, product: version.optional() }),
  guides: z.strictObject({ ...common, product: version }),
  blog: z.strictObject({ ...common, product: version.optional() }),
  changelog: z.strictObject({ ...common, product: version }),
} as const;

function section(name: keyof typeof schemas) {
  const base = join(root, name);
  return defineCollection({
    // A section without articles has no directory yet: nothing to load, and
    // nothing for the file loader to warn about.
    loader: existsSync(base)
      ? glob({ pattern: '*/*.md', base: pathToFileURL(`${base}/`) })
      : { name: 'roamkey-empty-section', load: async () => {} },
    schema: schemas[name],
  });
}

export const collections = Object.fromEntries(SECTIONS.map((name) => [name, section(name as keyof typeof schemas)]));
