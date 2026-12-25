---
title: "Add a computer: drag it in, use Discover or enter its IP address"
description: How to drag a new computer into the arrangement on the host or leave it out, when to press Discover, and how to add a computer by IP address if it is not found.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about adding a computer, next to the RoamKey logo on a dark background
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

A new computer appears on the host as a card under **Computers waiting to be added**. Drag the card into the arrangement to connect it, or close it (**Don’t Add**) to leave it out. If a computer is missing, press **Discover** to search again. If discovery cannot find it, add it by its IP address in **Settings**.

![Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

## Drag a new computer into the arrangement

A computer that has never been added on this host and announces "I belong to you" is not connected. It is shown as a card in the **Computers waiting to be added** section of the host window, below the canvas. A card looks like a tile: it has the computer's wallpaper, blurred until the computer is added, its name, system and address, and the status "Waiting to be added". Until you have dragged in a first computer, a short animation shows how to do it.

![The host window with one connected computer on the canvas and the cards of two new ones below it, waiting to be added](/media/window-allow.en.webp)

Drag the card into the arrangement and let go. A dashed outline shows where the computer will land; this can also be between two computers. If you drop it on a computer that is already there, it goes to the nearest free place and moves nothing else. If you let go outside the arrangement or press Esc, nothing is added and the card stays.

![A card is dragged to a free place on the canvas; a dashed outline shows where the computer will land](/media/window-drag-card.en.webp)

The host connects to the computer right away, puts it where you let go and remembers it. The record is the connection itself in the host's configuration. When that computer restarts or changes address, or when you stop being the host and become one again, it reconnects without asking. Clipboard and files are shared according to the usual switches from the moment it connects (see [Sharing defaults](/docs/configuration/#sharing-defaults)); you do not have to move the pointer onto it first. Anything you copied before adding it is not sent afterwards; copy it again.

Adding a computer means that it receives your keyboard and mouse input and shares the clipboard and files with this computer. Only add computers you recognize.

## Add it from the menu, or leave it out

The menu of a card opens with a right-click, or with Enter when the card is selected with the keyboard.

- **Add** does the same without dragging. The computer goes to the automatic place described in [Arrange your computers](/docs/arranging-computers/#where-a-new-computer-lands).
- **Don’t Add** does not connect and removes the card. The close button that appears in the corner of the card while the pointer is on it does the same. A computer you dismissed stays quiet, even if it goes offline and comes back or changes address, until you press **Discover** or make this computer the host again. The choice is saved in the configuration, so it also holds after RoamKey restarts.

![The open menu of a card with the items Add and Don’t Add](/media/window-card-menu.en.webp)

Several computers can wait at the same time, and each is added or dismissed on its own. There is no command-line equivalent of adding or dismissing.

## Before you add it

Until you add it, the host does not connect to that computer and gives it no place on the canvas. It sends it no keyboard or mouse input, no clipboard text and no file notices, and it ignores any clipboard change that computer tries to make.

The card stays until you act; it does not time out. It goes away when the computer leaves the network (about ten seconds after its announcements stop) and returns if the computer is still waiting. A host window that is not showing does not pop up and sends no notification; the card is there when you open the window. Stopping being the host clears all cards. Computers you dismissed stay dismissed until the next **Discover**.

On the computer waiting to be added, which has already joined this host, the window reads "Waiting for the host to connect". Under it is a line with the host's name between the quotation marks: "On “…”, drag this computer into the arrangement". The same text also shows when the host has not dialed yet, so it does not always mean that a card is waiting.

![The window of a computer that has joined a host and waits to be dragged into the arrangement there](/media/window-member-waiting.en.webp)

A computer that has not accepted joining this host yet, because its own question about joining is still open, is not shown in the host window. Its card appears once it accepts.

## Computers that are not asked about

Computers that this host connected to in a version that did not ask about new computers yet, and computers you added by IP address, connect without such a card. See [How RoamKey encrypts the connection](/docs/encryption/#known-risks).

Having to add a computer protects against computers the host has never trusted. It does not take back trust that this computer gave earlier. A computer that this one once joined as its host stays in this computer's list of authorized computers (**Settings**, Incoming Connections) until you disconnect from it or join another host. Making this computer the host does not remove it, so that older host can still connect in without being added again. Remove it from that list if it should no longer be able to.

## Undo adding a computer

Choose **Remove** on the computer's tile, or delete the computer in **Settings** under Outgoing Connections. It asks again after the next **Discover**, or the next time this computer becomes the host.

## Search again with Discover

**Discover** searches again and shows "Looking for nearby computers…". The search ends after 15 seconds, or earlier when new computers were found and nothing new has appeared for 4 seconds. Then it reports one of these results:

- "Found N computers", or "No new computers nearby". The second one is not shown while computers are still waiting to be added, so it never sits next to their cards.
- "Found N new computers; drag them into the arrangement to add them" when all the new computers wait to be added, or "Found N new computers, M waiting to be added" when only some of them wait. Once you have added or dismissed them all, the line changes to "Found N computers".

Computers already in the window keep their position and connection. A computer you removed from the canvas or deleted in **Settings** is not created again by itself. It comes back the next time you press **Discover** or make the computer a host, and it has to be added again. Pressing **Discover** also brings back the cards of computers you dismissed.

A card is greyed right after you let go of it. If the computer was not added, the card can be used again after five seconds.

## If no computer is found

RoamKey shows "No other computers found" with three things to check:

- Make sure they are on the same network as this computer.
- Make sure RoamKey is open on them.
- You can also add one by IP address.

![The host window when the search found no other computer, with things to check and a link for adding one by IP address](/media/window-not-found.en.webp)

Also check that **mDNS Discovery** is on in **Settings** (Network Discovery) on every computer, and that nothing blocks multicast on the local network. The firewall of each computer has to let RoamKey through as well; see [Firewall and ports](/docs/command-line/#firewall-and-ports).

## Add a computer by IP address

This is the fallback when discovery cannot find a computer. It is the manual procedure of earlier versions.

1. On the host, open **Settings**, and under Outgoing Connections press **Add**. Enter the other computer's host name or IP address (and the port and side where asked).
2. On the other computer, open **Settings**, and under Incoming Connections press **Authorize**. Enter the host's certificate fingerprint, which the host shows under General.

A connection added this way has no recorded fingerprint, so the host does not check which computer answers; it behaves as it did in earlier versions. The computer appears in the host window like any other computer.
