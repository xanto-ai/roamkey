---
title: "RoamKey on macOS, Windows and Linux: what works where"
description: Which systems and Linux desktops RoamKey supports, what each one can do, the known issues, and the backend RoamKey uses on each desktop.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about supported systems, next to the RoamKey logo on a dark background
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey runs on macOS, Windows and Linux. macOS and Windows have installers; Linux is built from source. On Linux a computer can be the host under the supported Wayland desktops, but under X11 it can only be controlled. Copying files works on macOS and Windows and is not supported on Linux yet. There is no version for phones or tablets.

## What works where

| Feature | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Control other computers | Yes | Yes | Wayland; not X11 |
| Be controlled | Yes | Yes | Wayland and X11 |
| Clipboard text | Yes | Yes | Yes |
| Copy and drag files | Yes | New, needs testing | Not yet |
| Arranging several computers | Yes | Yes | Not tested yet |

Clipboard sync covers plain text up to 100 MiB per copy, and files. Images and rich text are not synced.

![One keyboard and mouse, attached to the Windows computer in the middle, also control a Mac laptop and a Linux computer; an arrangement of several computers with Linux among them has not been tested yet](/media/three-systems.webp)

## Supported systems and desktops

- **macOS**: the installer needs Apple silicon and macOS 15 or later. On an Intel Mac, build RoamKey from source.
- **Windows**: the installer needs 64-bit Windows 10 or later.
- **Linux**: GNOME 45 or later, KDE Plasma 6.1 or later, and most wlroots-based compositors, including Sway 1.8 or later, Hyprland and Wayfire. There is no Linux package yet; see [Build RoamKey from source](/docs/building-from-source/).

Installing is described in [Install RoamKey](/docs/installation/).

## Known issues

- **X11** currently has input emulation only. A computer under X11 can only be used on the receiving end: it can be controlled, but it cannot control other computers.
- **Sway and other wlroots-based compositors.** Compositors without libei on the receiving end currently do not handle modifier events on the client side. The Ctrl, Shift, Alt and Super keys then do not work when the sending computer is not using the `layer-shell` backend.
- **Wayfire.** Use a recent version of [Wayfire](https://github.com/WayfireWM/wayfire) (it must be newer than October 23rd) and add `shortcuts-inhibit` to the list of plugins in your Wayfire configuration. Otherwise input capture does not work.
- **Windows.** The mouse cursor is invisible when sending input to a Windows system if there is no real mouse connected to that machine.
- **Arranging computers.** The canvas, crossing several computers and the wallpaper tiles have not been tested on Linux yet and may not work there as described. The other limits of the arrangement are in [Arrange your computers](/docs/arranging-computers/#limits).
- **Long text.** Copying text longer than a few kilobytes is new. So far it has been tested on macOS only, not yet on Windows or Linux, and it has some limits of its own on Linux; see [Long text](/docs/clipboard-sync/#long-text).
- **Files.** The limits of copying and dragging files are in [Copy and drag files](/docs/copying-files/).

## Phones and tablets

RoamKey is desktop software for macOS, Windows and Linux. There is no version for phones or tablets.

## Capture and emulation backends

To send events, a computer needs an input-capture backend. To receive events, it needs an input-emulation backend and an input-capture backend. RoamKey chooses a suitable backend automatically, based on the active desktop environment or compositor.

### Input emulation

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Yes | | | | | |
| Wayland (KDE) | | Yes | Yes | | | |
| Wayland (GNOME) | | Yes | Yes | | | |
| Windows | | | | Yes | | |
| macOS | | | | | Yes | |
| X11 | | | | | | Yes |

- `wlroots` uses the protocols [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) and [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). Most wlroots-based compositors have them.
- `libei` uses [libei](https://gitlab.freedesktop.org/libinput/libei). It is available on GNOME 45 or later and KDE Plasma 6.1 or later.
- `xdp` uses the [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). It is available on GNOME and Plasma.
- `x11`, `windows` and `macos` are the backends for X11 sessions, Windows and macOS.

### Input capture

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Yes | | | | |
| Wayland (KDE) | Yes | Yes | | | |
| Wayland (GNOME) | | Yes | | | |
| Windows | | | Yes | | |
| macOS | | | | Yes | |
| X11 | | | | | Not yet |

- `layer-shell` creates a window one pixel wide on the edges of the displays to capture the cursor, using the [layer-shell protocol](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` uses [libei](https://gitlab.freedesktop.org/libinput/libei). It is available on GNOME 45 or later and KDE Plasma 6.1 or later.
- `windows` and `macos` are the backends for input capture on Windows and macOS.
- `x11` capture is not available yet; it is being worked on.
- On Hyprland, RoamKey prefers `layer-shell` capture automatically, because monitor hotplug there can disturb the capture through the portal. An explicit backend selection still takes precedence.
- Computers running the current version exchange their full monitor layout. Entering a screen, returning from it and placing the cursor then follow the real outer edges, also when the monitors are stepped or lie at negative coordinates. Older peers continue to use a rectangle around all displays.
- On `layer-shell`, when RoamKey returns the pointer to this computer as a local fallback, it places the cursor at the current display edge after it releases the pointer lock, if the compositor has virtual-pointer input. Other compositors use the position hint of the pointer lock.
