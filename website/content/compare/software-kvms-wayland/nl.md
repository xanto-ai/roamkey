---
title: Welke software-KVMs werken op Wayland?
description: Een actuele vergelijking van RoamKey, Deskflow, Lan Mouse, Input Leap en Barrier op Wayland, met vereisten voor compositors en bekende beperkingen.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey met Linux-, macOS- en Windows-computers rond een host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland is a family of compositor sessions, so “supports Wayland” does not promise the same result on every desktop. The public RoamKey 0.19.2 guide names GNOME 45 or newer, KDE Plasma 6.1 or newer and most wlroots compositors, including Sway 1.8 or newer, Hyprland and Wayfire. It also records limits for X11, Sway and Wayfire[^rk].

![RoamKey shows Linux Desk above the Studio Mac host, with Windows computers on the left and right and a Mac mini below](/media/window-cross.en.webp)

## De huidige vergelijking

The table records what each project's official page says on 2027-01-01. “Niet geverifieerd” means that the page we checked did not make a clear claim about that column. It does not mean the feature cannot work.

| Program | Wayland input | Conditions or caveats | Clipboard on Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Yes | GNOME 45+, KDE Plasma 6.1+, and most wlroots compositors, including Sway 1.8+, Hyprland and Wayfire. X11 is receiving-only. Sway and some wlroots sessions can miss modifier events; Wayfire needs a recent version and `shortcuts-inhibit`. | Niet geverifieerd |
| Deskflow[^deskflow] | Yes | Its README says `libei` and `libportal` enable Wayland. Linux packages require `libei` 1.3+ and `libportal` 0.8+; some features may be unavailable or broken. | Niet geverifieerd |
| Lan Mouse[^lan] | Yes | Its matrix lists wlroots, KDE and GNOME backends. X11 is receiving-only. Wayfire needs a recent version and `shortcuts-inhibit`; wlroots sessions without the needed backend can miss modifier events. | Niet geverifieerd |
| Input Leap[^input] | Added in v3.0.0 | The release note says Wayland support was added and warns that XWayland will not work properly. Its repository is archived[^inputarchive]. | Niet geverifieerd |
| Barrier[^barrier] | Niet geverifieerd | Its README describes Wayland as a future interest and says that, as of late 2021, there was no expected completion date. | Niet geverifieerd |

## Wat RoamKeys Wayland-ondersteuning betekent

RoamKey can receive input on X11, but the public guide does not describe X11 as a sending session. For a Wayland desktop, the guide lists GNOME 45+, KDE Plasma 6.1+ and most wlroots compositors as supported. A Sway or other wlroots session without the required `libei` support on the receiving end can miss Control, Shift, Alt or Super events when the sending device is not using the `layer-shell` backend. Wayfire needs a recent version and the `shortcuts-inhibit` plugin in its configuration[^rk].

The same guide says that the canvas, crossing several computers and wallpaper tiles have not been tested on Linux yet. Treat those parts as a question to check on your own desktop, even when pointer and keyboard forwarding works. Clipboard behavior specifically on Wayland is also **Niet geverifieerd** in this comparison.

![A Mac laptop, a Windows display and a Linux terminal are controlled by one keyboard and mouse](/media/three-systems.webp)

## Verschillen tussen de andere opties

- **Deskflow** documents Wayland as supported through `libei` and `libportal`, and calls out those Linux library versions. Its README also warns that some Wayland features may be unavailable or broken[^deskflow].
- **Lan Mouse** publishes a backend matrix. It lists wlroots input capture, `libei` for GNOME and KDE, and a remote-desktop portal for input emulation. Its X11 backend is marked as receiving-only, and its Wayfire guidance includes `shortcuts-inhibit`[^lan].
- **Input Leap** announced Wayland support in v3.0.0, with an XWayland warning. The repository is now archived, so check the release you plan to install and do not assume that later fixes will arrive[^input][^inputarchive].
- **Barrier** still describes Wayland as future work in its README. The page does not give a current supported-compositor list, so this comparison marks its Wayland input as **Niet geverifieerd**[^barrier].

## Welke moet je eerst proberen?

- If your desktop is GNOME 45+, KDE Plasma 6.1+ or a listed wlroots compositor, compare RoamKey's caveats with Lan Mouse's backend matrix. Both projects document Wayland paths and compositor-specific conditions[^rk][^lan].
- If you want a setup built around `libei` and `libportal`, Deskflow documents those dependencies and its known Wayland issues[^deskflow].
- If you already have an Input Leap v3.0.0 build, its release notes cover Wayland, with the XWayland warning. The archived repository is a reason to check the exact build rather than assume ongoing maintenance[^input][^inputarchive].
- If Wayland is a requirement, Barrier's own README does not provide a supported path to rely on today[^barrier].

No program in this table carries the other computer's screen. They share input over a network, so the compositor and the input-capture permissions on each computer still decide what works. For RoamKey, install the same public version on every computer and start with [the Linux guide](/guides/roamkey-on-linux/). The [Mac and Windows comparison](/compare/free-software-kvm-for-mac-and-windows/) covers a different pair of systems.

[^rk]: RoamKey public guide for version 0.19.2, OS support and caveats, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README, Wayland FAQ and Linux requirements, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README, OS support and detailed backend matrix, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 release notes, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap repository archive notice, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README, Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
