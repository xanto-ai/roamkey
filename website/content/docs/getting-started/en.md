---
title: How to set up RoamKey on two or more computers
description: Open RoamKey on every computer, make one of them the host, drag in the others and cross the screen edge. With the three roles a computer can have.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about the first setup, next to the RoamKey logo on a dark background
product: 0.19.2
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Open RoamKey on every computer. On the computer that has the keyboard and mouse, click **Make This the Host**. The other computers appear by themselves, and you drag each one you recognize into the arrangement. Then push the pointer over the screen edge to control the next computer. You do not type an address.

## Before you start

Install RoamKey on every computer; see [Install RoamKey](/docs/installation/). The computers must be on the same local network. Use RoamKey only on a network you trust; the reasons are in [How RoamKey encrypts the connection](/docs/encryption/).

![The RoamKey window before anything is connected: the name and address of the computer and the button Make This the Host](/media/window-home.en.webp)

## Set up the host and connect the other computers

1. Open RoamKey on every computer. Each one shows the same small window: the computer's name, its address on the local network, a **Make This the Host** button and the hint "The host is the computer with the keyboard and mouse". The status line reads "Waiting for a host…".
2. On the computer that has the keyboard and mouse attached, click **Make This the Host**. The window grows and starts "Looking for nearby computers…".
3. The other computers show up in that window one by one, as cards in a **Computers waiting to be added** section below the canvas. The status on each card reads "Waiting to be added". A computer that has never joined a host has nothing to confirm on its own side, but the host does not connect to it yet.
4. Drag the card of each computer you recognize into the arrangement above, and let go where you want that computer to sit. The host connects to it, puts its tile there, and remembers it. From then on it connects by itself and you are not asked again. The close button on a card (**Don’t Add**) leaves the computer unconnected and removes the card.
5. Drag the tiles until they match how the computers sit on your desk.
6. Move the pointer over the screen edge where a computer's tile touches this computer's tile. The keyboard and mouse now control that computer. You can keep going: a tile beyond that one is reached by crossing that computer's edge in turn.

![Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

Steps 3 and 4 are described in detail in [Add a computer](/docs/adding-a-computer/), step 5 in [Arrange your computers](/docs/arranging-computers/). A computer that already belongs to another host, or that asks first, behaves differently; see [Who may control a computer](/docs/who-may-control/).

## After the first setup

Closing the window does not disconnect anything: RoamKey keeps running in the menu bar or tray.

A computer that opens RoamKey later, while the host window is showing, appears by itself as a card waiting to be added. Press **Discover** if one was missed.

If automatic discovery cannot find a computer, for example on a guest Wi-Fi that blocks devices from seeing each other, add it by hand. See [Add a computer by IP address](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## The three roles

Every computer is in exactly one of three states.

| Role | What you see | What it means |
| --- | --- | --- |
| Standby | The home screen with **Make This the Host** | Nothing is shared. The computer can be found by a host. |
| Host | A larger window with the arrangement canvas (one tile per computer), a **Computers waiting to be added** section below it with one card for each new computer, **Discover** and **Stop Being the Host** | The keyboard and mouse are attached here. Only the host's keyboard and mouse can move over to other computers. The host keeps a connection open to every enabled computer, so each tile shows whether it is connected. A computer that has not been added yet is not connected. |
| Controlled | "Connected to the host", the host's name, **Make This the Host Instead** and **Disconnect** | A host controls this computer; keyboard, mouse, clipboard and files are shared. This computer's own keyboard and mouse only operate this computer. |

![The window of a controlled computer: connected to its host, with the buttons Disconnect and Make This the Host Instead](/media/window-member.en.webp)

To move the host role to a controlled computer, see [Make another computer the host](/docs/changing-the-host/).

## Stop being the host

**Stop Being the Host** returns the host to the home screen, and the computers it was controlling return to standby. Connections the host created stay in its settings, switched off, and so does the arrangement. The positions are still there the next time this computer becomes the host.

Connections you configured by hand in an earlier version keep working in both directions as before; see [Upgrading](/docs/installation/#upgrade-to-a-new-version).
