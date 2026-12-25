# Writing and publishing articles

This directory holds the articles of roamkey.ai and the data files that go with them. An article is a set of Markdown files, one per language. Adding an article means adding its own files and nothing else: the list of its section, the "Latest articles" on the home page, the sitemap, the feed, `llms.txt` and the sharing pictures follow by themselves.

The rules below are the ones `website/scripts/content-check.mjs` enforces. They are specified in `specs/010-content-publishing/contracts/content-contract.md`, those about pictures in `specs/014-article-media/contracts/media-contract.md`.

## Layout

```text
website/content/
├── docs/<name>/<language>.md        documentation, one topic per page
├── compare/<name>/<language>.md     comparisons with other products
├── guides/<name>/<language>.md      guides that answer one question
├── blog/<name>/<language>.md        blog posts
├── changelog/<name>/<language>.md   release notes; <name> is the version, as in 0-19-0
├── products.json                    how other products are named
├── facts.json                       product facts the check compares the text with
├── media.json                       the pictures an article can show
├── topics.json                      topics to write about
├── redirects.json                   old addresses and where they lead now
├── schedule.json                    switch and rhythm of automatic publishing
├── published.json                   what is online (written by the publishing script only)
└── publish-log.jsonl                one line per publication (appended by the publishing script only)
```

- `<name>` is the address name: lower-case letters, digits and single hyphens (`arranging-computers`). It is the same in all languages and becomes the address `/docs/arranging-computers/`.
- `<language>` is one of the 18 codes of the site: `en`, `zh-hans`, `zh-hant`, `ja`, `ko`, `de`, `fr`, `es`, `pt-br`, `it`, `nl`, `pl`, `ru`, `tr`, `ar`, `hi`, `id`, `vi`. `en.md` is the original; the other 17 are its translations.
- A section directory that does not exist yet is simply an empty section.

## The smallest article

`website/content/guides/what-is-a-software-kvm/en.md`:

```markdown
---
title: What is a software KVM?
description: A software KVM lets one keyboard and mouse work on several computers over the local network, without a switch box or extra cables.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Two computers side by side with one pointer crossing between them
product: 0.19.0
---

A software KVM is a program that sends your keyboard and mouse to another computer over the network. Each computer keeps its own screen.

![The pointer leaves the middle computer, a reply is typed on the one on the right, and music is started on the one on the left](/media/hero.en.webp)

## How it differs from a switch box

Nothing is plugged in and nothing is switched: the pointer crosses the edge of one screen and continues on the next. See [arranging computers](/docs/arranging-computers/#on-the-canvas) for how the edges are set.

## What it does not do

It does not show the other computer's screen. Synergy and others work the same way in this respect[^synergy].

[^synergy]: Synergy product page, <https://symless.com/synergy>.
```

## Front matter

Every file starts with these fields. An unknown field is an error.

| Field | Required | In a translation | Meaning |
| --- | --- | --- | --- |
| `title` | yes | translated | The heading of the page and the main part of its `<title>`. At most 70 columns |
| `description` | yes | translated | 50 to 160 columns. Used as the description, in lists, in the feed and when the page is shared |
| `author` | yes | same | Always `team` |
| `published` | yes | same | `YYYY-MM-DD`. Never changed once the article is online |
| `updated` | yes | same | `YYYY-MM-DD`, not before `published`. The publishing script sets it to today when the text changed and this line did not |
| `coverAlt` | yes | translated | Describes the sharing picture |
| `product` | docs, guides, changelog | same | The public version the text was checked against, such as `0.19.0` |
| `order` | docs | same | Position in the documentation (a whole number, used once) |
| `guide` | docs | same | The sections of `docs/GUIDE.md` the page corresponds to, such as `[arranging-computers]` |
| `checked` | compare | same | `YYYY-MM-DD`: the day the facts about the other product were checked |
| `outdated` | no | same | `true` shows "parts of this page may be out of date" |
| `related` | no | same | Up to 3 articles to read next, as `[docs/clipboard-sync, guides/what-is-a-software-kvm]`. Without it the neighbours in the section are shown |
| `languages` | no | same | For an article that exists in a few languages only: `[en, zh-hans, zh-hant]`. The first one is the original. Without it the article needs all 18 |
| `topic` | no | same | The id of the topic in `topics.json` |

A column is one character, or two for a character of a wide script (Chinese, Japanese, Korean). A translation may be somewhat longer than the original: its title up to 90 columns, its description 40 to 200.

A value that contains `: ` or starts with a quote, `[`, `{`, `#`, `*`, `&` or `!` must be put in double quotes, as YAML requires: `title: "RoamKey 0.19.0: what is new"`.

## The text

- Markdown with tables and footnotes. No HTML. No first-level heading (`title` is the one); headings start at `##` and do not skip a level.
- **Documentation and guides start with a paragraph that answers the title's question**: at most 60 words in English, at most 120 Chinese characters in `zh-hans` and `zh-hant`.
- **Links inside the site** are written from the root, without a language prefix, ending in `/`: `/download/`, `/docs/arranging-computers/`, `/docs/clipboard-sync/#per-pair-gates`. The page adds the prefix of its own language.
- **Anchors** come from the English headings: lower case, everything that is not a letter or digit becomes a hyphen (`## Per-pair gates` is `#per-pair-gates`). A translation's n-th heading gets the anchor of the n-th English heading, so the same link works in every language.
- **Links that leave the site** start with `https://`.
- **Pictures** are the ones listed in `media.json`; there are no others. `![What happens in the picture](/media/hero.en.webp)` stands in a paragraph of its own, next to the text it shows.
  - Every article has at least 1, before a third of the text has gone by; more than 1000 words need at least 2, in different sections. A comparison has at least 2 different ones, a picture of the real window (`"kind": "window"`) and an animation (`"animated": true`). An article that explains how to add or arrange computers, copy text or files, change the host, use a Mac with a Windows computer or use three or more computers shows the animation of it (the check does not know what an article is about: this one is up to you). No picture appears twice in an article.
  - Write the `address` from `media.json` in every language. The page shows the file of its own language where there is one, gives readers who asked for less motion the still, and writes the note "Illustration" under a drawing.
  - The description is also the caption under the picture. One sentence that says what happens in the picture, in the language of the article; nothing that the picture does not show, no "Illustration of …". A picture of one operating system is not described as another one.
- **Numbers** are written with Western digits (0 to 9) in every language. Use the words of the product's interface as `roamkey-i18n/locales` has them for the language **in the public version** (see "Which version the text describes").
- **Other products.** Every paragraph, list item or table row that names another product needs a footnote or a link to the outside. A footnote definition contains an `https://` link. In a comparison every data row of a table has a footnote, or says `Not verified`. The names the check recognises are in `products.json`.
- **No performance figures that were not measured** (milliseconds, frames per second, "30% faster"), no disparaging words, nothing that reads as a partnership with or endorsement by another product.
- **Nothing internal**: no addresses or host names of a private network, no internal names. In examples use `192.168.1.10`, `192.168.1.20`, `192.168.1.30`, `office-pc.local`, `studio-mac.local` (the list is `exampleAddresses` in `facts.json`) or a documentation address such as `192.0.2.10`.

## Which version the text describes

The website describes the public version, the one in `website/src/data/release.json`. The files in this working copy (`docs/GUIDE.md`, `README.md`, `roamkey-i18n/locales`, the source code) can already contain changes that nobody can download yet. Read the manual, the changelog and the interface texts at the tag of the public version instead:

```text
https://raw.githubusercontent.com/xanto-ai/roamkey/v<version>/docs/GUIDE.md
https://raw.githubusercontent.com/xanto-ai/roamkey/v<version>/roamkey/CHANGELOG.md
https://raw.githubusercontent.com/xanto-ai/roamkey/v<version>/roamkey-i18n/locales/<Locale>/<file>.ftl
```

## Translations

A translation has the same structure as `en.md`, block by block: the same headings at the same levels, paragraphs, lists with the same number of items, tables with the same rows and columns, code blocks, footnotes. Within each block the link addresses, picture addresses, inline code, footnote references and numbers of the original are all there. The fields marked "same" above are identical.

What the check cannot see is the translator's job:

- natural wording, and a description that reads well in a search result;
- the interface terms of that language, in the public version. The same label reads the same in all articles;
- names, interface labels and quoted sentences of other products stay as they are in the English text. No statement about another product becomes stronger or weaker;
- "Not verified" and other recurring phrases read as in the articles that are already there in that language.

## Checking and previewing

```sh
node website/scripts/content-check.mjs          # the publishing check; --json for a machine-readable result
node website/scripts/sync-media.mjs             # the pictures, and the sharing pictures of new or changed articles
pnpm --dir website build
node website/scripts/check.mjs                  # runs the publishing check again, then checks the built pages
pnpm --dir website preview --port 5180 --host 127.0.0.1   # then open http://127.0.0.1:5180/guides/
```

Each problem is one line, `content-check: <rule> <file>[:<line>] <what is wrong>`:

| Rule | It fails when | Usual fix |
| --- | --- | --- |
| `K01-fields` | a required field is missing, has the wrong form or is unknown; `published` differs from the published state | compare with the table above |
| `K02-languages` | a language file is missing, or a file is there that does not belong | add the translation, or declare `languages` |
| `K03-structure` | a translation's blocks, code, links, pictures, footnotes, numbers or untranslated fields differ from the original; the original contains HTML, a first-level heading or a skipped level | the message names the language and the block |
| `K04-links` | a link inside the site leads to no page or anchor, has a language prefix or does not end in `/` | the message lists the anchors the target has |
| `K05-alt` | a picture has no description or is not under `/media/` | |
| `K06-sources` | another product is named without a source; a comparison row has no footnote; a footnote has no link; a comparison has no `checked` | add the footnote in the same paragraph, item or row |
| `K07-duplicate` | the title exists already, or 40% of the text is in another article | the message names the other article |
| `K08-facts` | a version that is not public; a number that contradicts `facts.json`; a claim on its deny list | correct the text; if the product changed, change `facts.json` in the same commit |
| `K09-lead` | documentation or a guide does not start with a paragraph, or it is too long | |
| `K10-wording` | a performance figure, a disparaging word, a claim of partnership | say what the difference is instead |
| `K11-private` | a private address, a `.local` name, or a private-data pattern of this clone (`git config --get-all publish.forbidden`) | use an example address |
| `K12-slug` | a bad or repeated address name, a clash with `redirects.json`, a published article that is gone without a forwarding address | see "Renaming or removing" below |
| `K13-pictures` | an article has too few pictures, its first one comes too late, or one is used twice, is not in `media.json` or does not stand alone in its paragraph; a comparison lacks the real window or an animation. Or `media.json` itself: a field is missing or wrong, a file of a language or a still is missing, a still picture is over 120 KiB or an animation over 1.4 MB | choose from `media.json`; the message says what is missing |

`W01-product` (documentation or a guide checked against an older version) and `W02-review` (a comparison checked 90 days ago or longer) are hints and stop nothing.

`K06`, `K08` and `K10` read the English original. They catch slips, not everything: the independent fact check (below) is still needed.

To try something without touching this directory, point the build and every script at another one: `ROAMKEY_CONTENT_DIR=/path/to/content node website/scripts/content-check.mjs`. The publishing check works with any such directory. A build with it passes `check.mjs` only if the directory also holds the articles that the FAQ page links to: the `doc` entries of `FAQ_ITEMS` in `website/src/data/site.ts`. Without them the check of the built pages reports broken links.

## Data files

- `products.json`: `[{ "id", "names": [..] }]`. `names` are the spellings by which the text is recognised as mentioning the product; they are matched as whole words, in the written case.
- `facts.json`: `versions` (public versions besides the current one of `website/src/data/release.json`), `numbers` (`{ "id", "pattern", "value", "message" }`: when the pattern matches, the number it captured must equal `value`; the value `$release` stands for the current version), `deny` (`{ "id", "pattern", "unless", "message" }`: a sentence that matches `pattern` and not `unless` is an error), `wording` (performance figures, disparaging words, phrases of affiliation) and `exampleAddresses`. Paragraphs that name another product and the tables of a comparison are not held against `numbers` and `deny`: they describe the other product and have their sources.
- `media.json`: `{ "pictures": [..] }`, one entry per picture. `shows` says what is in the picture and `topics` which subjects it fits: choose by these two, then look at the file. `address` is what the article writes. `kind` is `window` (the real window of RoamKey) or `drawing`. `animated` pictures have a still of the same name (`.jpg`). `languages` says which files there are: `all` (one per language, in `website/media/windows`), `en-zh` (English and Chinese, in `docs/assets/tour`; only the pages in simplified Chinese show the Chinese one) or `none` (one file without words for all, in `docs/assets/tour`). `scale` is 2 for pictures of the window, which are made at twice their size on the page, and 1 for the others. `product` is the public version it was made with, `made` the day, `source` how it was made, `license` whose it is. After a change to the interface, the entries with an older `product` are the ones to look at. A content directory without this file uses the one of this directory.
- `topics.json`: `[{ "id", "question", "section", "evidence", "status", "article" }]`; `status` is `pending`, `published` or `dropped`. `evidence` says where the question comes from. A published topic names its `article` (`guides/what-is-a-software-kvm`). A topic whose picture does not exist yet has `needsPicture`, a sentence that says what the picture must show; automatic publishing passes over it. Remove the field when the picture is in `media.json`.
- `redirects.json`: `[{ "from", "to", "date" }]`, addresses without language prefix.
- `schedule.json`: `{ "enabled", "perWeek", "days", "failures", "pausedReason" }`.
- `published.json` and `publish-log.jsonl` are written by `website/scripts/publish.mjs`. Do not edit them by hand.

## Renaming or removing

An address that was published keeps working. To rename an article, move its directory and add a line to `redirects.json`:

```json
[{ "from": "/guides/software-kvm-explained/", "to": "/guides/what-is-a-software-kvm/", "date": "2026-12-24" }]
```

Every language then gets a small page at the old address that forwards to the new one. It is an ordinary page that sends the browser on and names the new address as the canonical one, not an HTTP 301 redirect. Publishing submits the new address to IndexNow, not the old one. To remove an article, point its old address at the list of its section (`"to": "/guides/"`). Keep `published` as it was when renaming.

## Publishing

```sh
node website/scripts/publish.mjs --dry-run    # the check only, and what would be published
node website/scripts/publish.mjs              # publish
```

`publish.mjs` needs the same environment variables as `website/scripts/deploy.sh` (`ROAMKEY_DEPLOY_HOST` and `ROAMKEY_DEPLOY_PATH`; see `website/README.md`). It:

1. runs the publishing check. If it finds errors it lists all of them and stops there;
2. sets `updated` to today in all language files of an article whose text changed since it was published, unless the line was changed already;
3. runs `deploy.sh` (sharing pictures, build, check of the build, upload, switch), which stops by itself when a step fails;
4. submits the new and changed addresses to IndexNow (`website/scripts/notify.mjs`). A failure does not undo the publication: the addresses wait in `published.json` and go out with the next one, or with `node website/scripts/notify.mjs`;
5. writes `published.json` and appends a line to `publish-log.jsonl`, which also names the commit that was checked out (commit changes to the site before publishing by hand: what is committed afterwards counts as not yet published, and automatic publishing refuses until the next publication by hand); marks the topic of a new article as published and sets `failures` in `schedule.json` back to 0.

When the check or the upload fails, the site is unchanged and nothing is recorded as published. Afterwards commit the changed files of this directory locally.

For a rehearsal set `ROAMKEY_DEPLOY_LOCAL` to an existing empty directory instead of the host. A rehearsal with this directory records nothing and submits nothing, also when `ROAMKEY_CONTENT_DIR` names this directory in another way (a slash at the end, a symlink); with a content directory of its own (`ROAMKEY_CONTENT_DIR`) it records there and submits only to the address in `ROAMKEY_INDEXNOW_ENDPOINT`.

The sharing pictures need Google Chrome (or the Chromium-based browser named by `ROAMKEY_CHROME`), ImageMagick (`magick`) and fonts for all 18 languages on the machine that publishes.

## Reviewing comparisons

```sh
node website/scripts/review.mjs          # comparisons due, topics waiting, last publications, automatic publishing
node website/scripts/review.mjs --due    # only the comparisons due, one per line
```

A comparison is due 90 days after `checked`. The 90 days count from that day, not from `published` or `updated`. Check every footnote again, correct the text, set `checked` to the day of the check and publish. If the other product was renamed, discontinued or changed what it costs, say so in the text with the date of the change and its source, in all languages; `updated` is set by the publishing script. If that cannot be done now, set `outdated: true`: the page then says that parts of it may be out of date.

## Automatic publishing

A scheduled task starts an agent that follows these steps in this order and changes nothing else in the repository. Before the first step, `git status --short website docs/assets/tour docs/tour/wallpapers` must print nothing: publishing builds the site from this working copy, so unfinished work there would go online with the article. If it prints something, stop and tell the maintainer. Work on the branch that is checked out; do not switch it. Where to publish to (`ROAMKEY_DEPLOY_HOST`, `ROAMKEY_DEPLOY_PATH`, `ROAMKEY_DEPLOY_SSH_OPTS`) is not in this repository: the task that starts the run says where the maintainer keeps these values. Look them up before writing; without them, stop and tell the maintainer. `schedule.json` governs automatic publishing only: publishing by hand, without `--auto`, stays possible while it is off.

1. `node website/scripts/publish.mjs --auto-next`. The script reads `schedule.json` and `topics.json` and ends with one of these:
   - status 0 and one JSON object: the topic to write about. It is the first one in `topics.json` whose `status` is `pending` and that has no `needsPicture`; the script does not change it.
   - status 3: automatic publishing is paused, and the line it prints says why. Stop. This is not a failure. The script itself pauses it when no pending topic is left: it sets `enabled` to `false` and `pausedReason` to `no topics left`, or to `the topics left need pictures` when every pending topic has `needsPicture`; tell the maintainer.
   - any other status: something is wrong with the data files. Stop and tell the maintainer.
2. If today is not one of `days` in `schedule.json`, stop. This is not a failure.
3. Choose the pictures, then write the English original.

   Pictures first: read `media.json` and choose by `shows` and `topics` what the article will show, and look at each file before describing it. "Pictures" under "The text" says how many are needed and where; for a comparison, a picture of the window and an animation. Do not fill the number with a picture that has nothing to do with the text. If nothing fits, do not write about this topic: add `"needsPicture": "<what the picture must show>"` to it in `topics.json`, after `evidence`, leave its `status` as it is, and start again at step 1, which gives the next topic. This is not a rejection.

   Then write `en.md` with `topic: <id>`. The only sources are the product documentation of the public version (`docs/GUIDE.md` and `roamkey/CHANGELOG.md` at its tag, see "Which version the text describes"; `website/src/data`), what the website already says, and facts from outside that carry their source. Run `node website/scripts/content-check.mjs` with `languages: [en]` set for the moment and correct what it reports.
4. Hand the text to an agent that took no part in writing it, to check every factual claim against its source, and every description of a picture against the picture. A claim that cannot be confirmed is corrected or removed. If a fact is added or changed afterwards, that agent checks it again. Save the result as a JSON list of `{ "id", "by", "date", "claims", "result" }`.
5. Translate into the other 17 languages, remove the temporary `languages` line, and run the check again.
6. `node website/scripts/publish.mjs --auto --fact-check <the file of step 4>`. After the check the script goes on only if exactly one article is new, it has a `topic`, and no other article is new or changed; the fact check has a complete entry for it (`by`, `date`, `claims` above 0, `result`); nothing else is uncommitted in `website`, `docs/assets/tour` and `docs/tour/wallpapers` except the data files the scripts write; and no site file outside `website/content`, nor `media.json`, was committed since the last publication. If it ends with status 0 the article is online; the script marks the topic as published and sets `failures` back to 0. Any other status means that nothing went online:
   - status 1 with `content-check` errors in the files of this article: correct it, or go on with step 7;
   - status 1 with errors in other files, or after the check had passed (build, upload), or status 2 (the values of the deployment are missing): this is not the article's fault. Do not record a rejection. Stop, leave the files, and tell the maintainer what the last lines say;
   - status 3: the schedule was switched off in the meantime. Stop and leave the files;
   - status 4: something else has to be settled first (other changed articles, a missing fact check, unfinished or unpublished changes to the site). It does not count as a rejection. Supply the fact check if that is what is missing; otherwise stop, leave the files, and tell the maintainer.
7. If the article cannot be brought through the check or the fact check, record that first and remove its files afterwards:
   1. `node website/scripts/publish.mjs --record-rejected "<why>" --article <section>/<name>`, while the files are still there. This writes a `rejected` line to `publish-log.jsonl` with the title of the article and what the check finds in its files (the number of errors and hints, the rules that failed), and adds 1 to `failures`. At 2 failures in a row the script sets `enabled` to `false`; tell the maintainer.
   2. Remove the files of the article. If they were removed before the record, the script says so and records only the reason and the name.
8. Commit to the local repository only.

What the scripts enforce: the switch and the supply of topics (step 1), the switch again before anything is published, the publishing check, one article only, a complete record of the fact check, a clean working copy and no unpublished site files (step 6), the count of failures and the switching off after 2 (step 7). What is an instruction to the agent, and checked by no script: a clean working copy already at the start, the days of the week (step 2), the sources, and whether a picture fits the text and its description is true (step 3), whether the fact check was independent and what it found (step 4), the order of recording and removing (step 7), and committing locally only (step 8).

To pause, set `"enabled": false` in `schedule.json` and say why in `pausedReason`; what is online stays as it is. To resume, set it to `true` and `failures` to `0`. To change the rhythm, change `days` (`mon` to `sun`) and `perWeek`, and the times of the scheduled task to match.
