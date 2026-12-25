---
title: "Encryption by default: what RoamKey protects and what it does not"
description: RoamKey encrypts every connection between your computers. What that covers, what automatic joining allows and does not allow, and which risks remain.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this post next to the RoamKey logo
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

A program that shares a keyboard carries everything you type from one computer to another, including passwords. RoamKey encrypts all of this traffic. Encryption is part of the one free edition; it is not an extra and it costs nothing. This post describes what is protected, how computers join each other, and which risks remain.

## What is encrypted

- **Keyboard and mouse input** travels over DTLS. RoamKey uses the DTLS implementation of [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Files** travel over TLS. Clipboard text uses the same connection as the keyboard and mouse, or, when it is long, the same as files.
- **The wallpaper on a tile.** The host fetches a reduced copy of each computer's wallpaper over the encrypted connection, and only from a computer it is connected to.

Every computer has its own certificate, and the fingerprint of the certificate is how computers recognize each other.

A computer that joined a host automatically is protected exactly like one you set up by hand. Joining only decides which fingerprint is written to the list of authorized computers. The encryption is the same.

![Keystrokes and clipboard contents travel between the host and the other computers over encrypted connections inside the local network; no line leads to the cloud outside](/media/local-only.webp)

## What is public on your network

Before two computers connect, they have to find each other. Each computer announces itself on the local network, and these announcements are public and not authenticated. Any device on the same network can see them, and any device can send one.

An announcement contains the computer's name and addresses, its system and role, the fingerprint of its certificate and 40 average colours of its wallpaper, which the host uses for a blurred tile. Nothing in 40 colour blocks can be read as text or a face, but other devices on the network can see them.

## What automatic joining allows

RoamKey sets itself up without typed addresses. Two rules limit what this allows.

**The host does not connect to a new computer by itself.** A computer that announces that it belongs to your host is only shown as a card under **Computers waiting to be added**. Until you drag it into the arrangement, the host does not connect to it, sends it no keyboard or mouse input, no clipboard text and no file notices, and does not let it change the host's clipboard.

![The host window with one connected computer on the canvas and the cards of two new ones below it, waiting to be added](/media/window-allow.en.webp)

**A controlled computer joins by itself in one case only.** It has never joined a host, and it has seen exactly one host since RoamKey started. In every other case it asks you, or does nothing. A computer that already belongs to a host never lets another host control it without your answer on that computer. A change of host is handled separately: the old host announces it over its encrypted connection, only to computers that belong to it, and a controlled computer follows only a new host that is in the arrangement it saved.

When the host connects to a computer that joined it, it checks that the certificate fingerprint is the one that computer announced. If it is not, the host closes the connection, the tile shows Offline, and a warning is written to the log.

## What it does not protect against

- **Adding the wrong computer.** The name and the address on the card can be forged. The fingerprint cannot be forged, but the card does not show it. Once you have added it, that computer receives your keyboard and mouse input and shares the clipboard and files at once, and it can leave your pointer stuck on it until you press the release shortcut or push back.
- **A false host that appears first.** A computer that has never joined a host joins the only host it sees. If an attacker's host appears before yours, or yours is kept from appearing, the computer joins the attacker's host. Seeing two or more hosts makes it ask instead, but that protects only when you notice the question.
- **Interference on an untrusted network.** A device can make a computer look offline, or fill the **Computers waiting to be added** section with cards. This is denial of service, not control. The checks in RoamKey reduce the damage; they do not make such a network safe.
- **Computers added by IP address.** Such a connection has no recorded fingerprint, so the host does not check which computer answers, and it connects without waiting for you to add it.
- **Timing attacks.** There are currently no mitigations against timing side-channel attacks.

## What you can do

- Use RoamKey only on a network you trust.
- Only add computers you recognize. If you are not sure, close the card (**Don’t Add**).
- On a computer that should never join a host by itself, turn on **Ask before joining a host** in Settings, under Incoming Connections. Every new host is then asked about first.
- If you added a computer by mistake, delete it in Settings, under Outgoing Connections. Deleting is not permanent: if that device still announces that it belongs to you, it appears again under **Computers waiting to be added** when you press **Discover** or make this computer the host again, and has to be added again. A restart does not bring it back. On a controlled computer, removing a host from the list of authorized computers closes its connection at once.

The full rules are in the documentation: [Encryption](/docs/encryption/) and [Who may control a computer](/docs/who-may-control/). Short answers to the common questions are in the [FAQ](/faq/).
