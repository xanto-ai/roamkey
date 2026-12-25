---
title: "RoamKey in 18 languages: the interface and the website"
description: Which 18 languages RoamKey and its website speak, how the language is chosen, how the translations were made, and how to report a mistake in one of them.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this post next to the RoamKey logo
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

The RoamKey interface comes in 18 languages, and so does this website. This post lists them, explains how the language is chosen in the app and on the site, and says plainly how the translations were made: by AI, without a review by native speakers. If you find a mistake, tell us; the last section says how.

## The languages

English, 简体中文 (Simplified Chinese), 繁體中文 (Traditional Chinese), Español (Spanish), العربية (Arabic), Bahasa Indonesia (Indonesian), Português (Brasil) (Brazilian Portuguese), Français (French), 日本語 (Japanese), Русский (Russian), Deutsch (German), Italiano (Italian), Nederlands (Dutch), Polski (Polish), Türkçe (Turkish), Tiếng Việt (Vietnamese), 한국어 (Korean) and हिन्दी (Hindi).

![The host window switching between languages, then to dark mode](/media/languages.webp)

## How the app chooses

By default the app follows the system. The setting is called **Same as System**. RoamKey goes through the system's list of preferred languages and uses the first one it supports. If it supports none of them, it uses English.

Each language has one translation, so regional variants share it:

- Portuguese from Portugal shows Brazilian Portuguese. Spanish from any region shows the one Spanish translation.
- Chinese in a Traditional script, or from Taiwan, Hong Kong or Macao, shows Traditional Chinese. Any other Chinese shows Simplified Chinese.
- If the system lists Swedish first and German second, the interface is German.

To choose yourself, open **Settings**, go to General and change **Language**. The interface switches at once, without a restart, and the choice is remembered. Notifications from RoamKey use the same language. The output of the command line and the log stay in English.

![The General group of the Settings window: language, host name and port, certificate fingerprint and Launch at login](/media/window-general.en.webp)

Arabic is shown from right to left. The arrangement canvas is not mirrored: a computer on the right of your desk is still drawn on the right.

## How the website chooses

The pages of this site exist in all 18 languages, each at its own address. The site does not send you to another language by itself. If you open an English page and your browser prefers one of the other languages, a small notice says that the page is available in your language and links to it. You can close the notice, and your browser remembers that. The language menu at the top of every page switches at any time.

The translated articles are meant to use the same words as the interface. A button that is called **Discover** in the English app should have, in a German article, the name it has in the German app.

## How the translations were made

The translations of the interface and of the website were produced by AI. They have not been reviewed by native speakers. For the app, automatic checks make sure that no text is missing, that the terms are used consistently and that no text is cut off. They cannot tell whether a sentence reads naturally.

So a sentence may sound stiff, or use a word that a native speaker would not choose. Where a translated page of this site differs from the English page, the English page applies.

## What stays untranslated

- A few texts in the app come from the interface toolkit, not from RoamKey, and do not follow the language chosen in RoamKey: the menu of text fields with Cut, Copy and Paste, for example, and the names of buttons that screen readers read out.
- The permission prompts of macOS follow the language of the system.
- A language is offered only if the computer has fonts that can display it. This is checked for Chinese, Japanese, Korean, Russian, Arabic and Hindi.
- On Linux, the desktop entry exists in English, German and Simplified Chinese only.

## Report a mistake

Corrections are welcome.

- On this website, every translated page has a link at the bottom: "Found a mistake in the translation? Tell us". Articles have a similar link under the text.
- For the app, [open an issue on GitHub](https://github.com/xanto-ai/roamkey/issues).

Both lead to the issue tracker on GitHub. Please say which language you mean, where the text appears, and what it should say instead.

The language setting and the rest of the Settings window are described in [Settings and language](/docs/settings-and-language/).
