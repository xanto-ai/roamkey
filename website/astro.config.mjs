// @ts-check
import { defineConfig } from 'astro/config';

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
});
