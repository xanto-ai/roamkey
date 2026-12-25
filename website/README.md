# RoamKey website

This directory holds the source of the RoamKey website (roamkey.ai). It is a static site built with [Astro](https://astro.build): every page is written to `dist/` as plain HTML at build time, and there is no server-side code. The site is available in 18 languages, each with the same six pages (home, download, facts, FAQ, privacy and a "page not found" page) and five content sections (documentation, comparisons, guides, blog, changelog) whose articles are Markdown files in `content/`; see [The content sections](#the-content-sections).

## Requirements

- **Node 22 and pnpm.** `package.json` declares `devEngines.runtime` as `node` `^22.23.4` with `onFail: "download"`, so a recent pnpm fetches a matching Node version for the project when the one on your `PATH` does not fit. If you run the scripts under `scripts/` directly with `node`, make sure the `node` on your `PATH` is version 22.
- **Nothing else is needed for a build without new articles.** `scripts/sync-media.mjs` copies files and draws the sharing picture of every new or changed article; that drawing needs Google Chrome, `magick` (ImageMagick) and fonts for the 18 languages (see [The content sections](#the-content-sections)). The tools `rsvg-convert` (librsvg) and `magick` are also needed when you redraw the site's own sharing picture `public/og.png` with `--og`.
- **For deploying:** `rsync`, plus `ssh` for a remote target. The server also needs `rsync` and a POSIX `sh`.

## Common commands

Run them from the repository root (the `--dir website` form) or from this directory.

```sh
pnpm --dir website install            # install dependencies
pnpm --dir website run sync-media     # copy the demo pictures and the icon into public/media; draw the articles' sharing pictures
pnpm --dir website run build          # build the site into website/dist
pnpm --dir website run check          # check the text files and the built site (run after a build)
pnpm --dir website test               # unit tests: the demo wall's rules and the publishing check (no build needed)
pnpm --dir website run content:check  # the publishing check of the articles (no build needed)
pnpm --dir website run content:review # comparisons due for review, topics waiting, last publications
pnpm --dir website run content:publish --dry-run   # what a publication would do; without --dry-run it publishes
pnpm --dir website run dev            # development server with live reload
pnpm --dir website run preview        # serve the built site from website/dist
```

Notes:

- `public/media/` is not kept in git. `sync-media` fills it from `docs/assets/tour`, `website/media/windows`, `assets/icons` and `docs/tour/wallpapers`, so run it before every build (the deploy script does this for you). `node website/scripts/sync-media.mjs --og` also draws `public/og.png` again; `og.png` is kept in git, so you only need `--og` after the icon or the wording changes.
- The smaller still picture of the first screen lives in `public/first/` (`hero.en.webp`, `hero.zh.webp`) and is kept in git. After the hero pictures in `docs/assets/tour` change, make them again with `node website/scripts/sync-media.mjs --first`; this needs `cwebp` (libwebp).
- `check` accepts `--locales en,zh-hans` to look at only some languages and `--dist <directory>` to check another build output. It prints every problem it finds and exits with status 1 if there is at least one.
- With the Astro version in `package.json` (7.5.3), `dev` and `preview` run in the foreground, listen on `http://localhost:4321` by default and print the address they use. Stop them with Ctrl+C. `preview` needs a finished build.

## Directory layout

| Path | Contents |
| --- | --- |
| `content/` | The articles (`<section>/<name>/<language>.md`) and their data files; `content/README.md` is the handbook for writing and publishing |
| `media/windows/` | Pictures of the RoamKey window for the articles, one file per language (made by `docs/tour/shots.mjs`) |
| `src/pages/` | Page routes: `[...slug].astro` generates every language and page combination, the list of every content section, every article and the pages at old addresses; `[...lang]/feed.xml.ts` (one Atom feed per language); `404.astro`, `llms.txt.ts`, `robots.txt.ts`, `sitemap.xml.ts` |
| `src/content.config.ts` | The five content collections and the fields of an article's front matter |
| `src/markdown/` | `plugins.mjs`: what the site adds to the Markdown rendering of the articles (language prefix of links, shared anchors, `rel` of outside links, table frames, pictures with captions) |
| `src/components/` | Astro components, including one `Page*.astro` per page and `DemoWall.astro`, the demo wall of the home page |
| `src/layouts/` | The page layout |
| `src/i18n/` | `locales.ts` (the language list and the page list), `index.ts` (text lookup, placeholders, addresses, dates), `strings/<code>.json` (the texts, one file per language) |
| `src/data/` | `release.json` (the current public version and its downloads), `site.ts` (site constants and external links), `support.ts` (the platform support table), `demo.ts` (the computers of the demo wall), `content.ts` (the articles: order, neighbours, related, feed) and `content-dir.mjs` (where the content directory is) |
| `src/demo/` | The demo wall: `model.ts` (its rules), `stage.ts` (input and drawing), `autoplay.ts` (the example it plays by itself) |
| `src/scripts/` | `enhance.ts`, the small script every page loads |
| `src/styles/` | Four stylesheets: `global.css` (every page), `motion.css` (page transitions and scroll effects, every page; text is never faded, only the pictures beside the features are), `demo.css` (the demo wall, in the `<head>` of the home page only), `article.css` (articles and their lists, in the `<head>` of the content pages only) |
| `tests/` | Unit tests, run with `node --test` |
| `public/` | Files copied as they are: `favicon.svg`, `favicon.ico`, `og.png`, `indexnow-key.txt` (the public key file of IndexNow), `first/` (first-screen stills), and `media/` and `og/` (generated, not in git) |
| `scripts/` | `sync-media.mjs`, `og.mjs`, `check.mjs`, `content-check.mjs`, `publish.mjs`, `notify.mjs`, `review.mjs`, `deploy.sh`, `rollback.sh`, `stats.mjs` |
| `deploy/` | `roamkey.caddy`, the Caddy site configuration snippet |
| `astro.config.mjs` | Astro configuration (static output, URLs always end with `/`) |

## Editing text

Every text of the site is in `src/i18n/strings/<code>.json`; `en.json` is the original. Edit the value, keep the key. Rules that `check.mjs` enforces:

- Every language file has exactly the same keys as `en.json`.
- A value must not be left identical to the English one. If a value must stay the same in a language (a product name, for example), list its key in that file's `_keep` array. The `_keep` array in `en.json` stays empty.
- Placeholders such as `{version}`, `{date}`, `{email}` or `{downloadUrl}` and the HTML tags in a value must be the same as in the English value. The full list of placeholders is in the header comment of `src/i18n/index.ts`. The only HTML allowed in a text is `<a>`, `<strong>`, `<code>` and `<kbd>`.

Run `pnpm --dir website run build` and then `pnpm --dir website run check` after changing texts.

## The demo wall on the home page

The first screen of the home page shows a wall of computers that share one pointer. A visitor moves the pointer from screen to screen, types, copies and pastes, and picks a layout of 3, 5 or 9 computers. It is an illustration that runs in the browser: it connects to nothing and never reads the visitor's clipboard.

| File | What it holds |
| --- | --- |
| `src/data/demo.ts` | The computers: where each one sits, the order in which they appear, their names and wallpapers. The only place that says so |
| `src/demo/model.ts` | The rules, as functions without side effects: which computer is next to which, where the pointer lands after a crossing, the way to a computer further off, typing, copy and paste |
| `src/demo/stage.ts` | Mouse, touch, keyboard and input methods, and what is drawn. It asks `model.ts` for every decision |
| `src/demo/autoplay.ts` | The example that plays after six seconds without input: it grows the wall from 3 to 5 to 9 computers, goes back to 3 and starts over. It stops at the first input |
| `src/components/DemoWall.astro` | The markup (the still picture, the stage, the controls) and the small script that loads `stage.ts` |
| `src/styles/demo.css` | How it looks. `src/pages/[...slug].astro` imports it as text (`?inline`) and puts it into the `<head>` of the home page only, through the `head` slot of `src/layouts/Base.astro`. Imported the usual way it would be in every page, because all pages come from one route |
| `tests/demo-model.test.mjs`, `tests/demo-autoplay.test.mjs` | Unit tests of `model.ts`, and of the steps of the example in `autoplay.ts` |

Where to change things:

- **A rule** (what a crossing does, what a layout contains, how long a note may be): `src/demo/model.ts`, and the test that describes it in `tests/demo-model.test.mjs`. `stage.ts` and `autoplay.ts` hold no rules of their own.
- **The example** (what it shows, in which order, how fast): the lists of steps and the pauses at the top of `src/demo/autoplay.ts`, and `tests/demo-autoplay.test.mjs`, which walks the steps and fails on a move that does not cross a shared edge. The example changes the number of computers by itself; when a visitor takes over, the wall keeps the number it has at that moment and the notes go back to what they were. On a window narrower than 360 px the example does not change the number. On a slow computer (see below) it plays its first part only, with three computers. On a touch screen a swipe up or down over the wall scrolls the page, except after the visitor picked 5 or 9 computers.
- **A computer** (name, position, wallpaper): `src/data/demo.ts`. `scripts/check.mjs` keeps its own copy of the positions on purpose and compares the two.
- **A word**: the keys under `home.demo` in `src/i18n/strings/<code>.json`. The scripts contain no text; `DemoWall.astro` writes every word into the page. `{name}` in `home.demo.status.on`, `.copied` and `.pasted` is filled in by the demo with the name of a computer while it runs; it is allowed in these three texts only.
- **The markup**: the attributes that start with `data-` are what `stage.ts`, `check.mjs` and the acceptance tests rely on. Class names are for `demo.css` only.

**Unit tests.** `pnpm --dir website test` runs `node --test "tests/*.test.mjs"`. The tests import `model.ts`, `autoplay.ts` and `data/demo.ts` directly, with the Node version of `package.json` and no build step. This is why these files use only TypeScript that can be erased (no enums, no namespaces) and write the `.ts` extension in their imports.

**Wallpapers.** The nine wallpapers are the project's own drawings in `docs/tour/wallpapers/` (SVG, at most 3 kB each). `sync-media` copies them to `public/media/wallpapers/`. The browser asks for them only when the stage is about to show.

**The still picture.** The page is built with the still picture of the first screen and the three steps in words; the stage is in the page as well, hidden, and takes the same room. The demo's script is loaded after the page has loaded and the still has been painted, so the still stays the largest element of the first paint and nothing moves when the stage takes over. The still picture stays, and `stage.ts` is not loaded at all, in three cases:

1. the browser runs no scripts, or the demo's script cannot be loaded or fails to start;
2. the system asks for reduced motion (`prefers-reduced-motion: reduce`);
3. the browser asks to save data (`navigator.connection.saveData`).

The same happens in a browser that lacks what the stage is built on (pointer events, `IntersectionObserver`, container query units).

**Slow computers.** A computer counts as slow when the browser reports at most two processor cores (`navigator.hardwareConcurrency`) or at most 2 GB of memory (`navigator.deviceMemory`); a browser that reports neither does not count. `<html>` then carries `data-lowpower`. Two scripts ask this question, each on its own and in any order: `src/scripts/enhance.ts` on every page and the loading script in `DemoWall.astro` on the home page. On a slow computer the example stays with three computers and never grows the wall to 5 or 9 (a visitor can still pick 5 or 9, and everything then works as elsewhere), and of the animated pictures beside the features only one plays at a time: the one that came into view last. When it leaves, the others that are still in view do not start again by themselves. To try it, override one of the two properties before the page's scripts run.

After changing any of this, run the unit tests, build, and run `check`: it verifies on the home page of every language that the still picture, the three steps, the hidden stage with its nine computers and the controls are there and the demo's styles are in the `<head>`, that no other page carries the demo or its styles, and that no page has a `<style>` in its `<body>`.

## The content sections

The five sections are `/docs/`, `/compare/`, `/guides/`, `/blog/` and `/changelog/` (with the language prefix in front for the 17 other languages). Each has a list page in every language, also while it is empty. An article is a directory `content/<section>/<name>/` with one Markdown file per language; its address is `/<section>/<name>/`. Nothing else has to be edited for a new article: the list, the "Latest articles" block of the home page, `sitemap.xml`, `llms.txt`, the feed (`/feed.xml`, one per language, the newest 20 blog posts and release notes) and the sharing picture are made from the files. How to write, translate, check and publish an article, and the fixed procedure of automatic publishing, are in [`content/README.md`](content/README.md); the rules are specified in `specs/010-content-publishing/contracts/content-contract.md`.

How it is built:

- `src/content.config.ts` declares the collections; `src/data/content.ts` is the one place that reads them. `ROAMKEY_CONTENT_DIR` points the build and every script at another content directory (used for rehearsals; a relative path is resolved against the repository root).
- Astro renders the Markdown once per file. `src/markdown/plugins.mjs` runs inside that rendering and leaves markers where the result depends on the page: the language prefix of links inside the site and the anchors of the headings, which every language takes from the English original so that one link works in all of them. `PageArticle.astro` fills the markers in. Code blocks are coloured with the variables in `article.css`.
- The interface texts of these pages are the `content.*` keys of `src/i18n/strings/<code>.json`, and follow the rules of [Editing text](#editing-text).
- An article page adds no script, and its styles (`article.css`) are in the `<head>` of content pages only.
- The pictures of the articles are listed in `content/media.json` (fields in [content/README.md](content/README.md#data-files)). An article names a picture by the same address in every language (`/media/window-allow.en.webp`). `src/markdown/plugins.mjs` turns it into a figure with a link to the file, the description as the caption and, for an animation, the still for readers who asked for less motion; the page shows the file of its own language: one of 18 (`"languages": "all"`), the Chinese set on the pages in simplified Chinese and the English one elsewhere (`en-zh`, the rule of `media` in `src/i18n/locales.ts`), or the same everywhere (`none`). All of this is filled in per page, not kept with the rendered Markdown, so a change to `media.json` or to a picture shows in the next build. Pictures carry their width and height (measured on the file in `public/media`, divided by `scale`) and are loaded lazily.

The checks:

- `scripts/content-check.mjs` reads the source files and applies the twelve rules of the contract (fields, languages, structure of translations, links, pictures, sources, duplicates, product facts, the first paragraph, wording, private data, address names). Every rule is a function of its own, tested in `tests/content-check.test.mjs`.
- `scripts/check.mjs` runs it first and fails with it, then compares the built pages with what the source files say: the marks of lists and articles, anchors, page information and structured data, the feeds, the sitemap, `llms.txt`, the pages at old addresses, and the sharing pictures. `scripts/deploy.sh` runs `check.mjs`, so nothing is published past either check.

The sharing pictures: `scripts/og.mjs` (run by `sync-media.mjs`) draws `public/og/<section>/<name>.<language>.png`, 1200 × 630 and at most 60 kB, for every article in each of its languages. It photographs a small page with the title in a headless Google Chrome and reduces the colours with `magick`, so the machine that builds for publication needs Chrome (or the Chromium-based browser named by `ROAMKEY_CHROME`), ImageMagick and fonts for all 18 languages; a Mac has the fonts. Only new or changed pictures are drawn (about 0.1 seconds each), pictures of removed articles are deleted, and with no article nothing is needed. What each picture was drawn from is remembered in `.cache/og-manifest.json`, outside `public/` so that it is never published; when that file is missing, all pictures are drawn again. Neither `public/og/` nor `.cache/` is kept in git, and `check` fails when `dist/og/` holds anything but PNG pictures. Without the browser `sync-media` ends with an error rather than publishing pages whose picture is missing.

Publishing with articles goes through `scripts/publish.mjs`, which wraps `deploy.sh`: check, set `updated` of changed articles, deploy, submit the new and changed addresses to IndexNow (`scripts/notify.mjs`, with the public key in `public/indexnow-key.txt`), and record the result in `content/published.json` and `content/publish-log.jsonl`. `scripts/review.mjs` lists the comparisons whose facts are due for another check. Automatic publishing is off until `content/schedule.json` says otherwise.

## Adding a language

1. Add a `locale(...)` entry to the `LOCALES` list in `src/i18n/locales.ts`: the code (used in the address prefix and the file name), the `hreflang` value, the name of the language in the language itself, and the `og:locale` value. Pass extra options where needed (`dir: 'rtl'`, `dateTag`, and so on). The `app` field defaults to the `hreflang` value and must match a directory under `roamkey-i18n/locales`, which holds the application's own texts.
2. Create `src/i18n/strings/<code>.json` by translating `en.json` (keep the keys and the placeholders).
3. Add the code to `LANGUAGE_CODES` in `src/data/content-dir.mjs`, and translate every article in `content/` that does not declare `languages` (the publishing check asks for the new file).
4. Update the places that keep their own copy of the language list on purpose:
   - `scripts/check.mjs`: the `LOCALES` list near the top, and the counts that mention 18 languages. The check compares the build with this list and not with itself.
   - `deploy/roamkey.caddy`: the language prefixes in the `@roamkey_lang` matcher inside `handle_errors 404`.
   - `scripts/stats.mjs`: the `LANGUAGE_PREFIXES` list.
   - `scripts/og.mjs`: `RTL` and `HREFLANG`, when the language is written right to left or its `hreflang` differs from its code.
5. Build and run `check`.

## Updating the version after a product release

The download pages, the version in the texts and the structured data come from `src/data/release.json`. After a new public version is released:

1. Edit `version`, `date`, `checksumsUrl` and, for both `macos` and `windows`, `url`, `file`, `size` (in bytes) and `sha256`.
2. Build and run `check`. The check fails if a download link on any page is not one of the addresses in `release.json`, or if the structured data and `release.json` disagree about the version.
3. Read the texts that describe what the public version can and cannot do, and bring them in line with the version just released. The site describes the released version, not the development branch. The places that depend on the version are the support table (`src/data/support.ts`), `home.support.note`, `facts.limits.*`, and the answers under `faq.items.*` (the clipboard size limit and the note about reconnecting after a change of network in `faq.items.sleep.a` were last checked for 0.19.2). Change `en.json` first, then the same keys in every other language file.

## Deploying, rolling back, and statistics

All three scripts are run from the repository root. They never contain a server address: the target comes from environment variables.

### `scripts/deploy.sh`

```sh
website/scripts/deploy.sh [--skip-build] [--dry-run]
```

It syncs the demo images, builds, runs the check, copies `dist/` into a new `releases/<UTC timestamp>/` directory on the target, writes a `RELEASE` record into it, switches the `current` symlink to it, and keeps the latest 5 releases. `current` is switched only after every earlier step has succeeded, and a failed run removes its half-finished directory.

- `--skip-build`: do not sync the demo images or build; publish the existing build output. The check still runs.
- `--dry-run`: print the steps only; nothing is built, checked or changed, and the target is not contacted.
- Exit codes: 0 success; 1 failure with `current` unchanged; 2 usage error; 3 `current` was switched but pruning old releases or releasing the lock failed (look at the target by hand).

Target (choose one; if both are set, the local one wins):

| Variable | Meaning |
| --- | --- |
| `ROAMKEY_DEPLOY_LOCAL` | A local rehearsal directory (absolute path, must already exist). |
| `ROAMKEY_DEPLOY_HOST` | `user@host` of the server, used together with `ROAMKEY_DEPLOY_PATH`. Login uses an SSH key. |
| `ROAMKEY_DEPLOY_PATH` | Absolute path of the site directory on the server (must already exist). Only letters, digits and `. _ - /` are allowed. |

Optional:

| Variable | Meaning |
| --- | --- |
| `ROAMKEY_DEPLOY_SSH_OPTS` | Extra options for `ssh`, for example `"-p 2222 -o BatchMode=yes"`. |
| `ROAMKEY_DIST_DIR` | Build output directory. Default `website/dist`; a relative path is resolved against the repository root. |
| `ROAMKEY_CHECK_CMD` | Check command. Default `node website/scripts/check.mjs` (with `--dist <output directory>` added when `ROAMKEY_DIST_DIR` is set and this variable is not). The command can read the absolute path of the output directory from `ROAMKEY_DIST_DIR`. |
| `ROAMKEY_SYNC_MEDIA_CMD` | Command that syncs the demo images. Default `node website/scripts/sync-media.mjs`. |
| `ROAMKEY_BUILD_CMD` | Build command. Default `pnpm --dir website build`. |

The commands run from the repository root. Example:

```sh
ROAMKEY_DEPLOY_HOST=user@example.com \
ROAMKEY_DEPLOY_PATH=/srv/example/roamkey-site \
website/scripts/deploy.sh
```

To try it on your own machine first, point `ROAMKEY_DEPLOY_LOCAL` at an empty directory you created.

### `scripts/rollback.sh`

```sh
website/scripts/rollback.sh                  # point current at the previous release
website/scripts/rollback.sh <release-name>   # point current at a named release, e.g. 20261224T031500Z
website/scripts/rollback.sh --list           # list the releases and mark the one current points to
website/scripts/rollback.sh --help
```

It changes only the `current` symlink and never deletes a release. It takes the same target variables as `deploy.sh` (`ROAMKEY_DEPLOY_LOCAL`, or `ROAMKEY_DEPLOY_HOST` with `ROAMKEY_DEPLOY_PATH`) and also `ROAMKEY_DEPLOY_SSH_OPTS`. Exit codes: 0 success (including "already the current release"); 1 failure with `current` unchanged (for example, there is no earlier release); 2 usage error.

### `scripts/stats.mjs`

```sh
node website/scripts/stats.mjs [--since YYYY-MM-DD] [--until YYYY-MM-DD] [--top N] [--json] <log file>...
```

It builds visit statistics offline from the JSON access log written by Caddy. `--since` and `--until` filter by UTC date and include both ends; `--top` sets the number of rows in each ranking (default 10); `--json` prints JSON instead of text tables. Several files may be given, and `.gz` files (Caddy's rolled logs) are decompressed. No environment variables are used. The header comment of the script explains what counts as a page view and how visitors are estimated.

Fetch the log from the server first, then run the script on your own machine:

```sh
rsync -av user@example.com:/srv/example/roamkey-site/logs/ ./roamkey-logs/
node website/scripts/stats.mjs --since 2026-12-01 ./roamkey-logs/access*
```

The path is the `logs/` directory next to `releases/` and `current` in the site directory. `scp -r` works as well.

## Web server configuration

`deploy/roamkey.caddy` is a Caddy site configuration snippet, not a full Caddyfile. It defines the security headers, the cache rules, the redirects from `www` and from plain `http`, the per-language "page not found" handling, the download click record endpoint, and the access log with its rolling limits. The main Caddyfile imports it with one `import` line, and the site directory (`current`, `releases/`, `logs/`) must be where the snippet expects it. The header comment of the file explains how to import it, validate it, reload Caddy and remove it again; read it before changing the server.

## Privacy

- The site sets no cookies.
- The access log keeps only the fields the statistics need (request headers are dropped except the few that are recorded explicitly), a new log file is started every day, and files are deleted 90 days after that, so an entry is kept for 91 days at most.

## License

The same as the rest of the project: GPL-3.0-or-later.
