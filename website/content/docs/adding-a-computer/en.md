---
title: Add a computer with Allow, Discover or its IP address
description: How a new computer gets onto the host. What Allow and Ignore do, when to press Discover, and how to add a computer by IP address when it is not found.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about adding a computer, next to the RoamKey logo on a dark background
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

A new computer appears on the host under **New computers found**. Click **Allow** to connect it, or **Ignore** to leave it out. If a computer is missing, press **Discover** to search again. If discovery cannot find it, add it by its IP address in **Settings**.

![Clicking “Make This the Host”, then “Allow” on two computers that were found, which then appear as connected tiles](/media/setup.en.webp)

## Allow or ignore a new computer

A computer that has never been allowed on this host and announces "I belong to you" is not connected. It is listed in the **New computers found** section of the host window. The section explains: "Once allowed, it receives your keyboard and mouse input and shares the clipboard and files with this computer. Only allow computers you recognize." Each row shows the computer's name and address, and two buttons.

- **Allow** connects to the computer right away, puts it on the canvas and remembers it. The record is the connection itself in the host's configuration. When that computer restarts or changes address, or when you stop being the host and become one again, it reconnects without asking. Clipboard and files are shared according to the usual switches from the moment it connects (see [Sharing defaults](/docs/configuration/#sharing-defaults)); you do not have to move the pointer onto it first. Anything you copied before pressing **Allow** is not sent afterwards; copy it again. Where the tile lands is described in [Arrange your computers](/docs/arranging-computers/).
- **Ignore** does not connect and removes the prompt. A computer you ignored stays quiet, even if it goes offline and comes back or changes address, until you press **Discover** or make this computer the host again. The choice is saved in the configuration, so it also holds after RoamKey restarts.

Several computers can wait at the same time, and each is allowed or ignored on its own. There is no command-line equivalent of **Allow** and **Ignore**.

![The host window with one connected computer and two new ones in the list below, each with an Ignore and an Allow button](/media/window-allow.en.webp)

## Before you click Allow

Until you press **Allow**, the host does not connect to that computer and gives it no place on the canvas. It sends it no keyboard or mouse input, no clipboard text and no file notices, and it ignores any clipboard change that computer tries to make.

The prompt stays until you act; it does not time out. It goes away when the computer leaves the network (about ten seconds after its announcements stop) and returns if the computer is still waiting. A host window that is not showing does not pop up and sends no notification; the prompt is there when you open the window. Stopping being the host clears all prompts. Computers you ignored stay ignored until the next **Discover**.

On the computer being allowed, which has already joined this host, the window reads "Waiting for the host to connect". Under it is a line with the host's name between the quotation marks: "If “…” shows a prompt, click Allow there". The same text also shows when the host has not dialed yet, so it does not always mean that a prompt is waiting.

![The window of a computer that has joined a host and waits until Allow is clicked there](/media/window-member-waiting.en.webp)

## Computers that are not asked about

Computers that this host connected to in a version before **Allow** existed, and computers you added by IP address, are not asked about. See [How RoamKey encrypts the connection](/docs/encryption/#known-risks).

**Allow** protects against computers the host has never trusted. It does not take back trust that this computer gave earlier. A computer that this one once joined as its host stays in this computer's list of authorized computers (**Settings**, Incoming Connections) until you disconnect from it or join another host. Making this computer the host does not remove it, so that older host can still connect in without an **Allow**. Remove it from that list if it should no longer be able to.

## Take back an Allow

Choose **Remove** on the computer's tile, or delete the computer in **Settings** under Outgoing Connections. It asks again after the next **Discover**, or the next time this computer becomes the host.

## Search again with Discover

**Discover** searches again and shows "Looking for nearby computers…". The search ends after 15 seconds, or earlier when new computers were found and nothing new has appeared for 4 seconds. Then it reports one of these results:

- "Found N computers", or "No new computers nearby". The second one is not shown while computers are still waiting for your **Allow**, so it never sits next to their prompts.
- "Found N new computers waiting for you to allow them" when the new computers wait for your **Allow**, or "Found N new computers, M waiting for you to allow them" when only some of them wait. Once you have allowed or ignored them all, the line changes to "Found N computers".

Computers already in the window keep their position and connection. A computer you removed from the canvas or deleted in **Settings** is not created again by itself. It comes back the next time you press **Discover** or make the computer a host, and it has to be allowed again. Pressing **Discover** also brings back the prompts for computers you ignored.

If you press a button and nothing happens within five seconds, the buttons become clickable again so that you can repeat the choice.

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
