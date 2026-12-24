# RoamKey website

This directory holds the source of the RoamKey website (roamkey.ai). It is a static site built with [Astro](https://astro.build): every page is written to `dist/` as plain HTML at build time, and there is no server-side code. The site is available in 18 languages, each with the same six pages (home, download, facts, FAQ, privacy and a "page not found" page).

## Requirements

- **Node 22 and pnpm.** `package.json` declares `devEngines.runtime` as `node` `^22.23.4` with `onFail: "download"`, so a recent pnpm fetches a matching Node version for the project when the one on your `PATH` does not fit. If you run the scripts under `scripts/` directly with `node`, make sure the `node` on your `PATH` is version 22.
- **Nothing else is needed for a normal build.** `scripts/sync-media.mjs` only copies files. The tools `rsvg-convert` (librsvg) and `magick` (ImageMagick) are needed only when you redraw the sharing picture `public/og.png` with `--og`.
- **For deploying:** `rsync`, plus `ssh` for a remote target. The server also needs `rsync` and a POSIX `sh`.

## Common commands

Run them from the repository root (the `--dir website` form) or from this directory.

```sh
pnpm --dir website install            # install dependencies
pnpm --dir website run sync-media     # copy the demo pictures and the icon into public/media
pnpm --dir website run build          # build the site into website/dist
pnpm --dir website run check          # check the text files and the built site (run after a build)
pnpm --dir website run dev            # development server with live reload
pnpm --dir website run preview        # serve the built site from website/dist
```

Notes:

- `public/media/` is not kept in git. `sync-media` fills it from `docs/assets/tour` and `assets/icons`, so run it before every build (the deploy script does this for you). `node website/scripts/sync-media.mjs --og` also draws `public/og.png` again; `og.png` is kept in git, so you only need `--og` after the icon or the wording changes.
- The smaller still picture of the first screen lives in `public/first/` (`hero.en.webp`, `hero.zh.webp`) and is kept in git. After the hero pictures in `docs/assets/tour` change, make them again with `node website/scripts/sync-media.mjs --first`; this needs `cwebp` (libwebp).
- `check` accepts `--locales en,zh-hans` to look at only some languages and `--dist <directory>` to check another build output. It prints every problem it finds and exits with status 1 if there is at least one.
- With the Astro version in `package.json` (7.5.3), `dev` and `preview` run in the foreground, listen on `http://localhost:4321` by default and print the address they use. Stop them with Ctrl+C. `preview` needs a finished build.

## Directory layout

| Path | Contents |
| --- | --- |
| `src/pages/` | Page routes: `[...slug].astro` generates every language and page combination; `404.astro`, `llms.txt.ts`, `robots.txt.ts`, `sitemap.xml.ts` |
| `src/components/` | Astro components, including one `Page*.astro` per page |
| `src/layouts/` | The page layout |
| `src/i18n/` | `locales.ts` (the language list and the page list), `index.ts` (text lookup, placeholders, addresses, dates), `strings/<code>.json` (the texts, one file per language) |
| `src/data/` | `release.json` (the current public version and its downloads), `site.ts` (site constants and external links), `support.ts` (the platform support table) |
| `src/scripts/`, `src/styles/` | The small client-side script and the stylesheet |
| `public/` | Files copied as they are: `favicon.svg`, `favicon.ico`, `og.png`, `first/` (first-screen stills), and `media/` (generated, not in git) |
| `scripts/` | `sync-media.mjs`, `check.mjs`, `deploy.sh`, `rollback.sh`, `stats.mjs` |
| `deploy/` | `roamkey.caddy`, the Caddy site configuration snippet |
| `astro.config.mjs` | Astro configuration (static output, URLs always end with `/`) |

## Editing text

Every text of the site is in `src/i18n/strings/<code>.json`; `en.json` is the original. Edit the value, keep the key. Rules that `check.mjs` enforces:

- Every language file has exactly the same keys as `en.json`.
- A value must not be left identical to the English one. If a value must stay the same in a language (a product name, for example), list its key in that file's `_keep` array. The `_keep` array in `en.json` stays empty.
- Placeholders such as `{version}`, `{date}`, `{email}` or `{downloadUrl}` and the HTML tags in a value must be the same as in the English value. The full list of placeholders is in the header comment of `src/i18n/index.ts`. The only HTML allowed in a text is `<a>`, `<strong>`, `<code>` and `<kbd>`.

Run `pnpm --dir website run build` and then `pnpm --dir website run check` after changing texts.

## Adding a language

1. Add a `locale(...)` entry to the `LOCALES` list in `src/i18n/locales.ts`: the code (used in the address prefix and the file name), the `hreflang` value, the name of the language in the language itself, and the `og:locale` value. Pass extra options where needed (`dir: 'rtl'`, `dateTag`, and so on). The `app` field defaults to the `hreflang` value and must match a directory under `roamkey-i18n/locales`, which holds the application's own texts.
2. Create `src/i18n/strings/<code>.json` by translating `en.json` (keep the keys and the placeholders).
3. Update the places that keep their own copy of the language list on purpose:
   - `scripts/check.mjs`: the `LOCALES` list near the top, and the counts that mention 18 languages. The check compares the build with this list and not with itself.
   - `deploy/roamkey.caddy`: the language prefixes in the `@roamkey_lang` matcher inside `handle_errors 404`.
   - `scripts/stats.mjs`: the `LANGUAGE_PREFIXES` list.
4. Build and run `check`.

## Updating the version after a product release

The download pages, the version in the texts and the structured data come from `src/data/release.json`. After a new public version is released:

1. Edit `version`, `date`, `checksumsUrl` and, for both `macos` and `windows`, `url`, `file`, `size` (in bytes) and `sha256`.
2. Build and run `check`. The check fails if a download link on any page is not one of the addresses in `release.json`, or if the structured data and `release.json` disagree about the version.
3. Read the texts that describe what the public version can and cannot do, and bring them in line with the version just released. The site describes the released version, not the development branch. The places that depend on the version are the support table (`src/data/support.ts`), `home.support.note`, `facts.limits.*`, and the answers under `faq.items.*` (the clipboard size limit and the note about reconnecting after a change of network in `faq.items.sleep.a` were written for 0.19.0). Change `en.json` first, then the same keys in every other language file.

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
