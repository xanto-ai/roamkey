---
title: What is a software KVM, and how is it different from a KVM switch?
description: A software KVM shares one keyboard and mouse between computers over the local network. How it differs from a hardware KVM switch, and what it cannot do.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this guide next to the RoamKey logo
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

A software KVM is a program that lets one keyboard and mouse work on several computers over the local network. Each computer keeps its own screen, and the pointer moves from one to the next at the screen edge. A hardware KVM switch is a box with cables that switches the keyboard, the mouse and the monitor together.

## What the letters mean

KVM stands for keyboard, video and mouse. A hardware KVM switch is usually a box on the desk. One keyboard, one mouse and one monitor are plugged into it, and cables lead from the box to every computer. A button on the box, or a key combination, chooses the computer that all three are connected to at that moment. The computers do not know about each other, and usually no program has to be installed on them.

![With a KVM switch, the press of a button brings the other computer to the shared screen; with a software KVM both computers keep their own screens and the pointer crosses the edge between them](/media/switch-box.webp)

A software KVM borrows the name but handles only two of the three letters. It shares the keyboard and the mouse. It does not carry the video signal.

## How a software KVM works

RoamKey is a software KVM, so it serves as the example here.

1. RoamKey is installed and open on every computer.
2. One computer is the host: the one the keyboard and mouse are attached to.
3. The host reads what you type and how you move the mouse. While the pointer is on another computer, the host sends this input to that computer over the local network, and RoamKey there replays it.
4. You tell the host where the computers stand on your desk by arranging tiles in its window. Where two tiles share an edge, the pointer crosses from one screen to the other.

![A pointer leaves the middle Mac, enters the Windows computer on the right where text is typed, then goes all the way over to the MacBook on the left, all with one keyboard and mouse](/media/hero.en.webp)

Nothing is switched. All screens stay on, and the keyboard follows the pointer. The steps are in [Getting started](/docs/getting-started/).

## The differences side by side

| | Hardware KVM switch | Software KVM such as RoamKey |
| --- | --- | --- |
| What you need | A box, and a set of cables for every computer | The program on every computer, and one local network |
| Screens | Usually one monitor shows one computer at a time | Every computer has its own screen, and all are visible together |
| Changing computers | Press a button or a key combination | Move the pointer over the edge of the screen |
| Text and files | Usually not passed between the computers | Clipboard text is shared; files can be copied between macOS and Windows |
| Before the system has started | Usually works, because the computer sees an ordinary keyboard | Does not work, because the program is not running yet |
| Network | Usually not needed | All computers must be on the same local network |

## What a software KVM cannot do

- **It does not switch video.** Every computer needs its own screen. If you want one monitor for two computers, a hardware switch, or the input button of the monitor, has to do that part.
- **Every computer must be running.** RoamKey starts when you sign in to the computer. While a computer is starting, in its firmware setup, or before anyone has signed in after a restart, RoamKey is not running there. For these moments you need a keyboard that is attached to that computer.
- **It needs the network.** The computers must be on the same local network. RoamKey does not work across the internet, and there is no server in between. How quick the pointer feels depends on your network.
- **It depends on the host.** If the host quits or goes to sleep, the other computers show **The host is offline** and recover by themselves when it returns. Each computer's own keyboard and mouse keep working on that computer.
- **It supports some systems, not all.** RoamKey runs on macOS, Windows and Linux, with limits on Linux. The table is in [OS support](/docs/os-support/). A hardware switch usually does not depend on which system a computer runs.

## What a software KVM adds

Because the computers talk to each other, a software KVM can do things a box with cables usually cannot.

- Text you copy on one computer can be pasted on another. In RoamKey this is plain text, up to 100 MiB per copy. See [Clipboard sync](/docs/clipboard-sync/).
- Files and folders can be copied on one computer and pasted on another. In RoamKey this works on macOS and Windows; Linux does not support it yet. See [Copying files](/docs/copying-files/).
- The layout follows your desk: any number of computers, on any side. See [Arranging computers](/docs/arranging-computers/).
- RoamKey is free and open source, and the connection between the computers is encrypted.

## Which one fits

Choose a hardware KVM switch when the computers share one monitor, when you need the keyboard before the system has started, or when the computers may not be on the same network or may not have extra programs installed.

Choose a software KVM when every computer has its own screen, for example a desktop computer next to a laptop, and you want one keyboard and mouse, a shared clipboard and no extra cables.

## Next steps

- [Download RoamKey](/download/) and follow [Getting started](/docs/getting-started/).
- For a Mac and a Windows computer, see [the step-by-step guide](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- There are several software KVMs. [The overview](/compare/software-kvm-overview/) sets them next to each other, with a source for every fact.
