---
title: Free software KVMs that work between a Mac and a Windows PC
description: Which free programs share one keyboard and mouse between a Mac and a Windows PC, what each copies and encrypts, and which names drop out, with sources.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this comparison next to the RoamKey logo
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] and Lan Mouse[^lmreadme] are free, open source and run on both macOS and Windows. ShareMouse also has a free edition for this pair, for personal use, without a shared clipboard[^smshop]. RoamKey copies plain text and files between the two computers; its Mac installer needs Apple silicon and macOS 15 or later. Deskflow shares the clipboard too and also supports Intel Macs[^dreadme]. Lan Mouse does not share the clipboard yet[^lmreadme].

![RoamKey: The pointer moves from a Mac to a Windows computer, text is typed there on the same keyboard, and the pointer goes back](/media/mac-windows.webp)

## The free programs for this pair

The table looks only at what matters with one Mac and one Windows PC on the same desk. "Not verified" means that the pages we read on 2026-12-24 did not answer the question.

| Program | What free means | On the Mac | On the PC | Copy and paste | Encryption |
| --- | --- | --- | --- | --- | --- |
| RoamKey | All of it, under GPL-3.0-or-later, at home and at work | macOS 15 or later on Apple silicon; signed and notarized installer | 64-bit Windows 10 or later; signed installer | Plain text up to 100 MiB per copy, and files; no images | Always on[^rk] |
| [Deskflow](/compare/deskflow/) | All of it, under GPL-2.0 with an OpenSSL exception[^dreadme] | macOS 13 or higher on Apple silicon, macOS 12 or higher on Intel; the app is not notarized[^dreadme] | Windows 10 v1809 or higher, plus the Visual C++ Redistributable[^dreadme] | Clipboard sharing[^dreadme]; files: Not verified | TLS, on by default[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | All of it, under GNU GPL version 3[^lmlicense] | Packages for Intel and ARM; the app is not notarized[^lmreadme]; lowest macOS version: Not verified | Installer, or `winget install lan-mouse`[^lmreadme]; lowest Windows version: Not verified | Not yet[^lmreadme] | All traffic, with DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), Free edition | Personal use, 2 computers with one screen each[^smshop] | macOS 14-15 and 26-27[^smdl] | Windows 10 and 11[^smdl] | Not in the Free edition[^smshop] | Not in the Free edition: setting a password turns encryption on[^smnet], and only the paid editions have password protection[^smshop] |

Input Leap and Barrier are free[^illicense][^blicense] and name both systems too[^ilreadme][^breadme], but neither is developed any further: the Input Leap repository was archived on Jul 26, 2026[^ilreadme], and the last release notes of Barrier call it no longer maintained[^b240]. We would not start a new setup with them. [Their page](/compare/input-leap-and-barrier/) covers what to do if you already use one.

## Names that come up, but do not fit

You may meet these four names in the same search. Each does its own job, but none is a free program that links a Mac and a Windows PC with whatever mouse you have.

- **Mouse Without Borders** is free[^ptlicense], but its system requirements list Windows only[^ptinstall]. For two Windows PCs it is [a good candidate](/compare/mouse-without-borders/).
- **Universal Control** connects Macs and iPads[^uc]. A Windows PC cannot take part.
- **Synergy** runs on both systems and can be tried free for 30 days; after that it is a paid product. Synergy 3 Lite, for example, costs $49, paid once[^spurchase].
- **Logitech Flow** works between Windows and macOS, but it needs a mouse that supports Flow[^flow]. If you own one already, look at it first.

## Which one for your two computers

- **An Apple silicon Mac, and you copy files between the two:** RoamKey. It copies files and folders in both directions with the usual copy and paste. This is new on Windows and needs more testing.
- **An Intel Mac, or macOS older than 15:** Deskflow, from macOS 12 on Intel and macOS 13 on Apple silicon[^dreadme]. RoamKey has no installer for these Macs. Lan Mouse also has a package for Intel Macs[^lmreadme].
- **You often copy long passages of text:** Deskflow. Its clipboard limit is a setting counted in megabytes[^dconfig]. RoamKey takes plain text up to 100 MiB per copy, but copying long text is new there and has not been tested on Windows yet.
- **Only the pointer and the keys matter:** Lan Mouse does that without a clipboard[^lmreadme], and so does the Free edition of ShareMouse, for personal use[^smshop].
- **A work computer:** RoamKey, Deskflow or Lan Mouse. The free ShareMouse is not meant for use in a company or for work that earns you money[^smfreeware].

## What to expect from RoamKey here

RoamKey is our own program. It is a modified version of Mousehop, which is itself a fork of lan-mouse[^rk]. These are its limits for this pair. Images and rich text are not synced. It does not update itself: you download each new version. Version 0.19.0 from 2026-12-22 is its first public release, so it has a much shorter history than Deskflow, which goes back to 2001[^dreadme].

In return there is little to set up. You open it on both computers, choose the one with the keyboard and mouse as the host, and drag the other one into the arrangement. Normally there are no addresses to type, and there is no account and no paid tier.

![RoamKey: Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

[Share a keyboard and mouse between a Mac and a Windows PC](/guides/share-keyboard-and-mouse-between-mac-and-windows/) goes through the steps, including the permissions macOS asks for. The installers are on the [download page](/download/).

[^rk]: RoamKey README for version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; the encryption is described in the guide, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Lan Mouse repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse repository, license file, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: ShareMouse website, shop page with the edition table, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse website, download page, <https://www.sharemouse.com/download/>.
[^smnet]: ShareMouse documentation, network settings, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: ShareMouse website, freeware policy, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, installing PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys repository, license file, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, article 102459 about Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Synergy website, purchase page, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, Flow product page, <https://www.logitech.com/en-us/software/flow.html>.
