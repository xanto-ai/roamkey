// @ts-check
import { rmSync } from 'node:fs';
import { defineConfig } from 'astro/config';
import { MARKDOWN_FEATURES, hastPlugins } from './src/markdown/plugins.mjs';

// The articles in content/ are Markdown, rendered by Astro's own processor.
// Its options are reached through this hook: the processor is created by
// Astro, and its package is not a dependency of the site.
const articleMarkdown = {
  name: 'roamkey-article-markdown',
  hooks: {
    /** @param {{ config: import('astro').AstroConfig }} setup */
    'astro:config:setup': ({ config }) => {
      /** @type {any} */
      const options = config.markdown.processor.options;
      if (!Array.isArray(options.hastPlugins) || typeof options.features !== 'object') {
        throw new Error('The Markdown processor of this Astro version does not take hast plugins; see src/markdown/plugins.mjs');
      }
      options.hastPlugins.push(...hastPlugins());
      Object.assign(options.features, MARKDOWN_FEATURES);

      // Astro keeps the HTML of a Markdown file until that file changes. What
      // the plugins write also depends on their own code. So every run starts
      // without the kept HTML; rendering all articles again takes seconds.
      // (Pictures and their registry are not in it: see localizeHtml().)
      for (const dir of [config.cacheDir, new URL('./.astro/', config.root)]) {
        rmSync(new URL('data-store.json', dir), { force: true });
      }
    },
  },
};

// Static output only: every page is written to dist/ as HTML at build time.
// Languages are routed by hand in src/pages/[...slug].astro (one file makes
// all "language × page" combinations), so Astro's i18n option is not used.
export default defineConfig({
  site: 'https://roamkey.ai',
  output: 'static',
  // Every page address ends with "/"; dist/ has one index.html per directory.
  trailingSlash: 'always',
  build: {
    format: 'directory',
    // One small stylesheet, inlined: no extra request before first paint.
    inlineStylesheets: 'always',
  },
  // Keep the whitespace between inline elements exactly as written. The
  // default ('jsx') may drop it, which glues translated words together.
  compressHTML: true,
  devToolbar: { enabled: false },
  integrations: [articleMarkdown],
  markdown: {
    // Code colours come from custom properties (src/styles/article.css), so
    // they are the site's own and readable in the light and dark appearance.
    shikiConfig: { theme: 'css-variables' },
  },
});
