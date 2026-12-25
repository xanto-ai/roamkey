---
title: RoamKey settings and how to change the language
description: Where each setting is in the Settings window, how to switch the interface between its 18 languages, and what the translations do not cover.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: The title of this page about settings and language, next to the RoamKey logo on a dark background
product: 0.19.2
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Open **Settings** with the Settings button in the header bar of the RoamKey window. The settings are sorted into nine groups, from status and General to About. To change the language, choose one under **Settings › General › Language**: the interface switches at once, without a restart, and the choice is remembered.

## The groups in Settings

![The General group of the Settings window: language, host name and port, certificate fingerprint and Launch at login](/media/window-general.en.webp)

The long settings page of earlier versions is now the **Settings** window. Everything is still there, in these groups:

| Group | Contents |
| --- | --- |
| Capture / Emulation Status | Whether input capture and emulation are on, with **Reenable** |
| General | **Language**, host name and port, certificate fingerprint, **Launch at login** |
| Outgoing Auto-Release | Release threshold |
| Outgoing Connections | **Add** (by IP address), and one row per connection with its own options: clipboard and file sharing, Command as Control, required crossing modifier, connection address |
| Incoming Connections | **Authorize**, the list of authorized computers, **Ask before joining a host** |
| Network Discovery | mDNS Discovery |
| Clipboard Privacy | Suppressed apps |
| Release Shortcut | The key combination that releases the mouse |
| About | Version, build, source |

Choosing **Details…** on a tile of the canvas opens **Settings** with that computer's row expanded.

These pages explain the options: [Add a computer](/docs/adding-a-computer/) for **Add** and **Authorize**, [Who may control a computer](/docs/who-may-control/) for **Ask before joining a host**, [How clipboard sync works](/docs/clipboard-sync/) for sharing and suppressed apps, and [The configuration file](/docs/configuration/) for the options of a connection.

## Change the language

![The host window switching between languages, then to dark mode](/media/languages.webp)

The interface is available in 18 languages. Each one is listed in the language picker under its own name:

English, 简体中文 (Chinese, Simplified), 繁體中文 (Chinese, Traditional), Español (Spanish), العربية (Arabic), Bahasa Indonesia (Indonesian), Português (Brasil) (Portuguese, Brazil), Français (French), 日本語 (Japanese), Русский (Russian), Deutsch (German), Italiano (Italian), Nederlands (Dutch), Polski (Polish), Türkçe (Turkish), Tiếng Việt (Vietnamese), 한국어 (Korean) and हिन्दी (Hindi).

The first entry of the picker, **Same as System**, is the default.

The choice is stored as `ui_language` in `config.toml`, and notifications sent by RoamKey use the same language. The command line output and the log stay in English.

Arabic is shown right to left. The arrangement canvas is not mirrored: a computer on the right is still drawn on the right, so the real directions stay correct.

## How Same as System chooses

RoamKey goes through the system's list of preferred languages and uses the first one it has. If it has none of them, it uses English. Regional variants map to the language they belong to, and each language has a single translation:

- Portuguese from Portugal shows Brazilian Portuguese. Spanish from any region shows the one Spanish translation.
- Chinese with a Traditional script, or from Taiwan, Hong Kong or Macao, shows Traditional Chinese. Any other Chinese shows Simplified Chinese.
- With the system languages Swedish, then German, the interface is German.

## Known limitations

- A few texts come from GTK and libadwaita and do not follow the language chosen in RoamKey: the context menu of text fields (Cut, Copy, Paste, Select All, Insert Emoji), the "Search" hint in the list of apps, the tooltip of the close button of notices, and the button names read out by screen readers.
- A language is offered only if the computer has fonts that can display it. This is checked for Chinese, Japanese, Korean, Russian, Arabic and Hindi. If the system language lacks them, RoamKey uses English.
- The text of the macOS permission prompts follows the system language, not the language chosen in RoamKey.
- The Linux desktop entry and software-centre information keep their existing languages (English, German and Simplified Chinese).
- The translations were produced by AI and have not been reviewed by native speakers. Automatic checks cover missing translations, consistent terms and text that is cut off, not whether a sentence reads naturally. Corrections are welcome.
