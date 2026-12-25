---
title: "Introducing RoamKey: one keyboard and mouse for all your computers"
description: What RoamKey does, where it comes from, what it contains today and what is not there yet. The first public release, 0.19.0, came out in December 2026.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this post next to the RoamKey logo
topic: t007
related: [changelog/0-19-2, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 was released on 2026-12-22. It is the first public release. This post says what RoamKey is, where it comes from, what it contains and what is still missing. The lists are kept up to date: they describe RoamKey as it is today, not only the first release.

## What RoamKey is

RoamKey is a software KVM. It shares one keyboard and mouse between the computers on your desk over the local network. You push the pointer past the edge of one screen, and it continues on the next computer. The keyboard follows, and so do clipboard text and files.

It is for people who work at one desk with two or more computers, for example a Mac and a Windows PC. If the term is new to you, read [What is a software KVM?](/guides/what-is-a-software-kvm/).

![A pointer leaves the middle Mac, enters the Windows computer on the right where text is typed, then goes all the way over to the MacBook on the left, all with one keyboard and mouse](/media/hero.en.webp)

## Free, and all of it

RoamKey is free software under the GNU General Public License, version 3 or later (GPL-3.0-or-later). There is one edition. It has no paid tier, no limit on the number of computers, no account and no license key. Encryption, clipboard sync and file copying are part of it.

## Where it comes from

RoamKey is a modified version of [Mousehop](https://github.com/jondkinney/mousehop) by Jon Kinney and contributors, which is a fork of [lan-mouse](https://github.com/feschber/lan-mouse) by Ferdinand Schober and contributors. RoamKey exists because of their work. It has been modified since December 2026, and the commit history keeps every original commit and author. RoamKey is not affiliated with or endorsed by either project, and it cannot connect to them.

If you used Mousehop before, RoamKey copies its settings and its certificate the first time it starts, so your connections keep working.

## What RoamKey contains

- **A setup without addresses.** Click **Make This the Host** on the computer with the keyboard and mouse. It finds the others on the local network, and you drag each one you recognize into the arrangement. See [Getting started](/docs/getting-started/).
- **An arrangement like your desk.** Every computer is a tile on a canvas. Drag the tiles to any side or in between two others; the pointer can cross several computers in a row. Each tile shows the real wallpaper of its computer.
- **A host you can change.** Click **Make This the Host Instead** on another computer, and it takes over with the same arrangement.
- **Clipboard text.** Copy on one computer and paste on another, as plain text up to 100 MiB per copy. Copying long text is new and has been tested on macOS only so far.
- **Files on macOS and Windows.** Copy files or folders, move over and paste. They are sent when you paste. A Mac receives them in the background, and a small window shows how far they are.
- **Encryption.** Keyboard and mouse input travels over DTLS and files over TLS. See [Encryption by default](/blog/encryption-by-default/).
- **18 languages.** The whole interface. See [RoamKey in 18 languages](/blog/eighteen-languages/).
- **Signed installers.** For macOS on Apple silicon, macOS 15 or later, and for 64-bit Windows 10 or later. The macOS app is notarized by Apple. On Linux, RoamKey is built from source.

![Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

What changed since the first release is on the [changelog pages](/changelog/).

## What is not there yet

- **Linux packages.** There is no Linux package and no installer for Intel Macs. Both build from source.
- **Files on Linux.** Copying and dragging files is not supported on Linux yet, and copying files to and from Windows is new and needs more testing.
- **A Linux host under X11.** Under X11, a Linux computer can be controlled but cannot control other computers. Arranging several computers has not been tested on Linux.
- **More than plain text in the clipboard.** Images and rich text are not synced.
- **Automatic updates.** RoamKey does not update itself. New versions are installed by hand.
- **Phones and tablets.** There is no version for phones or tablets.
- **Use outside the local network.** RoamKey works on the local network only.

One known problem: on Windows, a command sent with `roamkey cli` can get lost.

## Try it

[Download RoamKey](/download/), install it on two computers and push the pointer across. Use it only on a network you trust, and only add computers you recognize. If something does not work, [open an issue on GitHub](https://github.com/xanto-ai/roamkey/issues). Reports from Windows and Linux desktops help the most right now.
