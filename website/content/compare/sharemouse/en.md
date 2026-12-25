---
title: RoamKey and ShareMouse compared
description: ShareMouse is commercial software for Windows and macOS with a free edition for personal use. How its editions compare with RoamKey, with sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse is commercial software for Windows and macOS that comes in the editions Free, Standard and Professional[^shop][^dl]. RoamKey is free, open-source software for macOS, Windows and Linux with a single edition. ShareMouse is for people on Windows and macOS who want a richer clipboard, monitor features and a setup with no host, and who accept a paid edition for them. RoamKey is for people who want one free program with encryption that is always on, also at work and on Linux.

![RoamKey: Three computers with three keyboards and three mice; two of the sets leave the desk, and one is enough for all three computers](/media/one-desk.webp)

## Side by side

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Price and license | Free. GPL-3.0-or-later. No paid tier and no limit on the number of computers. | Commercial software in three editions: Free, Standard and Professional. The paid editions are a one-time payment for a license that is valid for life and includes 12 months of maintenance; there is no refund policy[^shop]. Prices of Standard and Professional: Not verified. The Free edition is for personal use[^home]. Number of computers: Free 2, Standard 2, Professional up to 9[^shop]. The download can try all features for 30 minutes, and for another 30 after a restart[^dl]. |
| Operating systems | Installers for macOS 15 or later on Apple silicon and for 64-bit Windows 10 or later. Linux is built from source, for Wayland desktops; under X11 a Linux computer can be controlled but cannot control other computers. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Not compatible with Linux, with no plans for it at this time; no iPhone, iPad or Android[^faq]. |
| Account or special hardware | No account and no license key. The host is the computer with the keyboard and mouse attached. | Whether an account is needed: Not verified; the pages we read do not mention one. The paid editions need a short internet connection when the license is activated. ShareMouse is for the local network and cannot be used across the internet[^faq]. |
| Clipboard and files | Plain text, up to 100 MiB per copy. Files and folders on macOS and Windows (new on Windows, needs more testing; not on Linux yet). Images and rich text are not synced. | In the paid editions the clipboard carries "formatted text, bitmaps, files and folders containing multiple files"[^features]. Files and folders can be dragged and dropped[^drag], also between Mac and Windows[^shop]. The clipboard is transferred when you press a dedicated paste hotkey on the target computer, not at the moment of copying[^clip]. The Free edition has no clipboard sharing and no file drag and drop[^shop]. |
| Encryption | Always on: DTLS for keyboard and mouse input, TLS for files. | Encryption comes with the optional password protection[^features]. Setting a password turns on AES 128 (CBC mode) encryption of the network data: keyboard input, mouse coordinates, clipboard transfer and file transmission[^net]. Password protection is in Standard and Professional only[^shop]. |
| Setup | Open RoamKey on every computer and click **Make This the Host** on the one with the keyboard and mouse. The others are found by themselves; drag each one into the arrangement, to the place where it stands on your desk. | By default ShareMouse adds every other ShareMouse installation on the local network to the setup automatically[^net]. It describes itself as "Zero configuration" and works out the monitor positions by itself. There is no fixed host: any computer can control the others[^features]. Arranging the monitors by hand: Not verified. |
| Maintenance | Version 0.19.2, released on 2026-12-25. The first public release was 0.19.0, on 2026-12-22. RoamKey does not update itself. | The download page shows version 7.0.33 for Windows and for Mac, both released on 12/15/2026[^dl]. |

## When ShareMouse is the better choice

- **You want formatted text, pictures and folders in the clipboard.** The paid editions of ShareMouse carry formatted text, bitmaps, files and folders[^features]. RoamKey syncs plain text and files, not images or rich text.
- **You want to control from any keyboard.** ShareMouse has no fixed host, so any computer can control the others[^features]. In RoamKey only the keyboard and mouse of the host move to other computers; another computer takes over with **Make This the Host Instead**.
- **You want it to set itself up.** ShareMouse adds other installations on the local network by itself[^net] and works out the monitor positions[^features].
- **You need its monitor features.** The edition table lists sharing one monitor between several computers, locking the computers and starting their screen savers together, and sending CTRL-ALT-DEL to a remote Windows computer, in the Professional edition[^shop].
- **Your Mac runs macOS 14.** ShareMouse lists macOS 14-15 and 26-27[^dl]. The RoamKey installer needs macOS 15 or later on Apple silicon.
- **You want a portable edition.** The ShareMouse download page offers a Portable Edition for Windows and for Mac[^dl].

## When RoamKey is the better choice

- **You use it at work.** RoamKey has one license for everyone. The Free edition of ShareMouse is for personal users[^home]; a paid edition is needed with more than two screens in total, in a company or organization, when a paid feature is used, or when you earn income from the work[^freeware].
- **You want encryption in every case.** RoamKey always encrypts keyboard and mouse input with DTLS and files with TLS. In ShareMouse, encryption starts when a password is set[^net], and password protection belongs to the paid editions[^shop].
- **There is a Linux computer on the desk.** RoamKey is built from source on Linux and supports Wayland desktops. ShareMouse is not compatible with Linux[^faq].
- **You have many computers.** RoamKey has no limit on the number of computers. ShareMouse Professional allows up to 9, and the other two editions 2[^shop].
- **You want to read the source code.** RoamKey is free software under the GPL-3.0-or-later license, and its code is public.

RoamKey has limits of its own: pictures and formatted text are not synced, and copying files to and from Windows is new.

## How to switch

RoamKey has a host, so decide first which computer has the keyboard and mouse.

1. Install RoamKey on every computer from the [download page](/download/).
2. Click **Make This the Host** on the computer with the keyboard and mouse.
3. Drag the card of each computer you recognize into the arrangement. A new computer gets nothing before that.
4. Drag the tiles until they match your desk.

To work from another keyboard later, click **Make This the Host Instead** there; the arrangement stays the same. See [Changing the host](/docs/changing-the-host/) and [Clipboard sync](/docs/clipboard-sync/). The other programs are in the [overview](/compare/software-kvm-overview/).

![RoamKey: The window of a controlled computer: connected to its host, with the buttons Disconnect and Make This the Host Instead](/media/window-member.en.webp)

[^home]: ShareMouse website, home page, <https://www.sharemouse.com/>.
[^shop]: ShareMouse website, shop page with the edition table, <https://www.sharemouse.com/shop/>.
[^freeware]: ShareMouse website, terms of the Free edition, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: ShareMouse website, download page, <https://www.sharemouse.com/download/>.
[^faq]: ShareMouse website, frequently asked questions, <https://www.sharemouse.com/faq/>.
[^features]: ShareMouse website, features, <https://www.sharemouse.com/features/>.
[^clip]: ShareMouse website, clipboard sharing, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: ShareMouse documentation, drag and drop, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: ShareMouse documentation, network settings, <https://www.sharemouse.com/doc/settings/network/>.
