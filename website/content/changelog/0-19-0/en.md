---
title: RoamKey 0.19.0
description: The first public release of RoamKey. Tiles show each computer's real wallpaper, there is a new icon, and the installers contain the licenses. With known limits.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The words RoamKey 0.19.0 next to the RoamKey logo
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 was released on 2026-12-22. It is the first public release of RoamKey: one keyboard and mouse for every computer on your desk. The list below says what changed since 0.18.1.

![The host window with a Mac in the middle and four connected computers around it: two with Windows, one with Linux and one more Mac](/media/window-cross.en.webp)

## New

- **Real wallpapers on the tiles.** A tile now shows the real wallpaper of its computer, sharp by default. While the pointer is on a tile, the wallpaper turns into frosted glass. The first screen and the window of a controlled computer do the same. Until the wallpaper has arrived, or when it cannot be had, the tile keeps the colour blocks or the gradient.
- **How the wallpaper travels.** The host fetches a reduced copy of the wallpaper, at most 640 pixels on the longest side, from each connected computer over the encrypted connection. The copy stays in memory and is not part of the announcement on the local network. Both computers need this version.
- **Light and dark.** A wallpaper that has a light and a dark version is shown in the one the desktop uses, and it follows a switch between light and dark mode.
- **A new icon** for the app, the tray and the menu bar: a keycap split between two computers, with the pointer crossing the seam.
- **Licenses in the installers.** The installers contain the license of RoamKey and those of the libraries they include.

## Fixed

- An event sent to the window that is larger than the socket buffer is no longer cut short.
- A window that stops reading is disconnected instead of holding up the others.

## Known limits

- Text of more than about 4 KB is not copied to the other computer.
- Copying files to and from Windows is new and needs more testing.
- On Windows, a command sent with `roamkey cli` can get lost.

## Upgrading

RoamKey does not update itself yet. Quit RoamKey, install this version over the old one, and do the same on your other computers. Settings and connections are kept.

## Download

The installers are on the [download page](/download/).

| System | Needs |
| --- | --- |
| macOS | Apple silicon, macOS 15 or later |
| Windows | 64-bit Windows 10 or later, no administrator rights |
| Linux and Intel Macs | Build from source; see [Building from source](/docs/building-from-source/) |

Both installers are signed, and the macOS one is notarized by Apple. Their SHA-256 checksums are in the file `SHA256SUMS.txt` of the release. They are built from the source of this version, which is under GPL-3.0-or-later. RoamKey is a modified version of [Mousehop](https://github.com/jondkinney/mousehop).
