---
title: Make another computer the host without losing the layout
description: Click Make This the Host Instead on a controlled computer to move the host role there. What the other computers do, and what to do when the host is offline.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about changing the host, next to the RoamKey logo on a dark background
product: 0.19.0
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

On a controlled computer, click **Make This the Host Instead**. This computer becomes the host and the old host becomes a controlled computer. The arrangement stays the same: all computers keep their relative positions. The other computers follow the new host by themselves.

![A controlled computer becomes the host with one click and shows the same arrangement](/media/handover.en.webp)

## What the other computers do

The old host tells the other computers over its encrypted connections, and only computers that belong to it are told. They join the new host without asking, on two conditions: the new host is in the arrangement they saved, and you have not pressed **Disconnect** on them.

- A computer with **Ask before joining a host** on asks instead: "The host has handed over to “…”. Join it?", with the name of the new host between the quotation marks.
- A computer that was offline at the time follows when it returns.

![The question on a controlled computer after its host has handed over to another one, with the buttons Don't Join and Join](/media/window-handed-over.en.webp)

## Which computers count as allowed

The computers that were already in the arrangement are treated as allowed on the new host. They do not show "Waiting for you to allow it", connect at once, and take their old cells.

Computers that appear after the handover are asked about as usual and need **Allow**. See [Add a computer](/docs/adding-a-computer/).

## When the old host is offline

When the old host is offline, the button is disabled and reads "The host is offline. Disconnect first, then make this the host".

1. Press **Disconnect**.
2. Press **Make This the Host**.

![The window of a controlled computer whose host is offline](/media/window-host-offline.en.webp)

This is not a handover, so the other computers have to be allowed again on the new host.

## Other messages

- "Couldn't take over: the host didn't answer"
- "Couldn't take over: the host declined"
- "The host runs an older version of RoamKey that can't hand over"
- "The host is handing over to another computer"

## Limits

A computer running a version from before the arrangement canvas cannot take over or be taken over as host. The other limits of the arrangement are listed in [Arrange your computers](/docs/arranging-computers/#limits).

What a controlled computer does when a different host appears without a handover is described in [Who may control a computer](/docs/who-may-control/).
