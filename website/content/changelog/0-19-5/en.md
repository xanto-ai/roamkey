---
title: RoamKey 0.19.5
description: Recover control of a Mac after a display-service restart and keep the pointer on real displays instead of invisible virtual screens.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: The words RoamKey 0.19.5 next to the RoamKey logo
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 was released on 2026-12-30. It fixes two macOS problems that could make a controlled Mac unreachable or send the pointer to a display you could not see. The public version before it was 0.19.2.

![A controlled Mac window shows Studio Mac connected to MacBook, with Disconnect and Make This the Host Instead buttons](/media/window-member.en.webp)

## A Mac can be controlled again after its display service restarts

If a Mac screen went black and macOS asked for the password without the Mac being restarted, RoamKey could keep running without a working connection to that Mac's display. The pointer then refused to enter it, and quitting RoamKey or installing a newer version did not replace the leftover background process.

In 0.19.5, the background process ends with the app that started it, and RoamKey replaces one that was left behind when it starts. Install this version on the Mac you move the pointer to, especially when that Mac had shown this problem.

## The pointer stays on displays you can see

Some remote-control programs add a virtual display next to a monitor. Earlier RoamKey versions could send the pointer there, where clicks worked but nothing was visible. RoamKey 0.19.5 uses real displays and AirPlay displays instead. A Mac without a monitor still uses its virtual display, so it can be controlled.

## Upgrade every computer

Install 0.19.5 on all your computers so they run the same version. There is no new Windows behavior in this release, but keeping every computer on one version avoids differences between the host and the computers it controls.

The macOS installer is notarized by Apple. The Windows installer, main program and uninstaller are signed and timestamped. Download the installers from the [download page](/download/), or see the [release on GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. RoamKey keeps your settings and connections when you install over the previous version.

[^release]: RoamKey 0.19.5 release notes and assets, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
