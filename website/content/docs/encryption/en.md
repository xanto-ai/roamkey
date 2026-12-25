---
title: How RoamKey encrypts the connection
description: What RoamKey encrypts, what the host checks before it connects, what Allow protects against, and the risks that remain on a network you do not trust.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about encryption, next to the RoamKey logo on a dark background
product: 0.19.0
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey encrypts keyboard and mouse input with DTLS and files with TLS, and every computer has its own certificate. Every connection is encrypted. A newly found computer receives nothing until you click **Allow** on the host. Announcements on the local network are not authenticated, so use RoamKey only on a network you trust.

## What is encrypted

RoamKey uses the DTLS implementation of [WebRTC.rs](https://github.com/webrtc-rs/webrtc). There are currently no mitigations in place for timing side-channel attacks.

A computer that joined a host automatically is protected exactly like one you authorized manually: the same DTLS encryption for keyboard and mouse and the same TLS for files. Joining only decides which fingerprint is written to the authorized list. The encryption settings are the same.

![Keystrokes and clipboard contents travel between the host and the other computers over encrypted connections inside the local network; no line leads to the cloud outside](/media/local-only.webp)

When the host connects to a computer that joined it, it checks that the computer's certificate fingerprint is the one that computer announced. A mismatch closes the connection, the tile shows Offline, and a warning is logged. Connections without a recorded fingerprint, which are those added by IP address, are not checked.

## What Allow protects

The host does not connect to a new computer by itself. A computer that announces "I belong to you" is only listed under **New computers found** until you press **Allow**. Before that the host does not connect to it, gives it no side, sends it no keyboard or mouse input, clipboard text or file notices, and does not let it change the host's clipboard. This is the main protection against a device that only claims to belong to the host.

**Allow** means consent to sharing. A computer you press **Allow** on is connected at once and shares clipboard text and files according to the usual switches from the first moment; the host does not wait for the pointer to enter it. This is remembered in the host's configuration (`entered = true`). Keyboard and mouse forwarding, and dragging files between Macs, are not affected.

**Ignore**, like **Remove**, is saved in the configuration, so the prompt stays away after a restart as well. **Discover** or becoming the host again brings it back. The host window gives no notification when it is not showing, so a waiting prompt can go unnoticed. The steps are in [Add a computer](/docs/adding-a-computer/).

![The host window with one connected computer and two new ones in the list below, each with an Ignore and an Allow button](/media/window-allow.en.webp)

## How a computer decides to join

- A computer that already belongs to a host never lets another host control it without your answer on that computer.
- A computer that belongs to no host joins on its own only when it has seen exactly one host since RoamKey started. It remembers every host it sees during a run (up to 32; beyond that it counts as having seen several). Once it has seen two or more, it asks instead, even if only one is left: a question with **Join** and **Don't Join** when one host is on the network, a list to choose from when there are several.
- This memory is cleared when RoamKey restarts. Pressing **Join** or **Reconnect** yourself is never blocked by it.

All situations are listed in [Who may control a computer](/docs/who-may-control/).

## Announcements are not authenticated

Announcements on the local network are not authenticated, so RoamKey does not trust them blindly. If several announcements claim the same certificate fingerprint and disagree with each other, the host treats that computer as disputed. Until they agree again, it does not create a connection for it, switch it off, change its address or take over an older connection on the strength of those announcements. A computer is shown as offline only after every announcement claiming its fingerprint is gone.

This guards against clumsy interference only. A device that copies another computer's announcement exactly, or withdraws it in that computer's name, can still make it show as offline, switched off or unreachable on the host. It cannot take control of anything that way, because the host still checks the certificate fingerprint when it connects.

## Connections from earlier versions

Connections that the host created automatically in a version before **Allow** existed are treated as already allowed and do not ask. They keep the older rule: such a computer gets no clipboard text or files until you have moved the pointer onto it once, with the connection up and its version handshake done. The first move onto it opens both directions, and the host sends it once the clipboard text it last recorded.

Computers you added by IP address, and older connections that the host took over when the computer announced itself, are not held back. The host enforces this rule; the controlled computer does not check it.

## Changing the host

Handing the host role over is announced by the old host over its encrypted connection, and only to computers that belong to it. A controlled computer follows only a new host that is in the arrangement it saved, and not after you pressed **Disconnect**. Computers that were in the arrangement being handed over count as allowed on the new host. Computers that appear later still need **Allow**, and so does every computer after a **Disconnect** followed by **Make This the Host**. See [Make another computer the host](/docs/changing-the-host/).

## Wallpaper and the authorized list

A computer's wallpaper leaves it in two forms. The 40 average colours in its network announcement can be read by any device on the local network. The sharp reduced version (longest side 640 pixels) goes only over the encrypted connection to the host this computer is connected to, and stays in memory. Details are in [Arrange your computers](/docs/arranging-computers/#wallpaper-on-the-tiles).

Removing a computer from the authorized list, in **Settings** (Incoming Connections) or by editing the configuration file, closes that computer's open connection to this one and stops its running file transfers right away.

## Known risks

Joining is automatic on the controlled side, and discovery relies on announcements that any device on the local network can send. RoamKey limits what such a device can do, but it does not remove the risk.

- **On a host.** A host still believes an announcement that says "I belong to you", so an untrusted device can appear in the **New computers found** section. Until you press **Allow** it gets nothing. The remaining risk is that you press **Allow** on an impostor. The name and address in the prompt can be forged: an impostor can use the same name as one of your computers. The certificate fingerprint cannot be forged, but the prompt does not show it. After **Allow** the device is treated like any controlled computer: it receives your keyboard and mouse input and shares clipboard and files at once, and it can leave your pointer stuck on it until you press the release key combination or push back. Only allow computers you recognize.
- **Connections that skip the prompt.** Connections added by IP address in an earlier version do not go through this prompt. Neither does an earlier manual connection that discovery takes over the first time the computer announces itself, nor a connection the host created before **Allow** existed. A computer that this one joined as its host earlier is a separate case; see [Computers that are not asked about](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **On a computer that belongs to no host.** A computer that has never joined a host joins the only host it sees after it starts. If an attacker's host appears first, or the real host is kept from appearing, that computer joins the attacker's host. Seeing two or more hosts makes it ask instead, but that protects only when you notice the question. Turn on **Ask before joining a host** (**Settings**, Incoming Connections) on that computer to close this gap.
- **On an untrusted network**, such as guest Wi-Fi or a public network. The checks above reduce the damage; they do not make these networks safe. A device can still interfere with discovery, for example by making a computer look offline or by flooding the **New computers found** section with prompts. This is denial of service, not control. Use RoamKey only on a network you trust. Where you cannot, turn on **Ask before joining a host**, press **Ignore** on computers you do not recognize, and delete a computer in **Settings** (Outgoing Connections) if it was allowed by mistake.

Deleting is not permanent, and it withdraws the **Allow**. The host forgets that you deleted a computer when you press **Discover**, when you make this computer the host again, and when RoamKey restarts. If that device is still announcing that it belongs to you, it appears again under **New computers found** and has to be allowed again.
