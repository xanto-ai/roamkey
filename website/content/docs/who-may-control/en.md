---
title: Who may control a computer, and when it asks first
description: When a computer joins a host by itself, when it asks you first, what Disconnect does, and what happens when the host goes offline or changes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about joining a host, next to the RoamKey logo on a dark background
product: 0.19.5
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

A computer joins a host by itself in one situation only: it has never joined a host, it sees exactly one, and it has seen no other host since RoamKey started. In every other situation it asks you, or does nothing. A computer that has joined a host before accepts only that host.

![The window of a controlled computer: connected to its host, with the buttons Disconnect and Make This the Host Instead](/media/window-member.en.webp)

## What happens in each situation

The table describes the computer that would be controlled. In the messages, NAME stands for the name of the host.

| Situation | What happens |
| --- | --- |
| It has never joined a host and sees exactly one, and has seen no other host since RoamKey started | It joins that host automatically, after watching for about 3 seconds in case another host appears at the same moment. |
| It has never joined a host, sees exactly one, but has seen two or more since RoamKey started | It does not join by itself. It asks, as it does for a new host when **Ask before joining a host** is on: "NAME wants to control this computer. Join it instead?" with **Join** and **Don't Join**. |
| It has never joined a host and sees several | It lists them ("There are several hosts nearby. Choose one") and waits for you to pick one with **Join**. If you decline one, the rest are still not joined automatically. |
| It has joined a host before | It accepts only that host. When the host comes back, the connection resumes by itself. |
| A different host appears | It does not join. It asks: "NAME wants to control this computer. Join it instead?" with **Join** and **Don't Join**. If you join, the previous host loses access at once. **Don't Join** is remembered until RoamKey restarts. |
| **Ask before joining a host** is on | Every new host is asked about first. Hosts it already belongs to reconnect without asking. |
| You pressed **Disconnect** | The host loses access immediately and the computer returns to the home screen. It never reconnects by itself: when that host is on the network the home screen offers "Reconnect to NAME", and only clicking it restores the connection. Clicking **Make This the Host** on this computer also ends the disconnected state. |

![The question a computer asks before it joins a host it does not belong to, with the buttons Don't Join and Join](/media/window-stranger-host.en.webp)

## Ask before joining a host

The switch **Ask before joining a host** is in **Settings**, in the Incoming Connections group. Turn it on if a computer should never join a new host without your answer. Until you have answered, the computer is not shown in the window of that host.

![The switch Ask before joining a host in the Settings window, turned on](/media/window-ask-before.en.webp)

The record of hosts a computer has seen is kept only while RoamKey runs. The reason is explained in [How RoamKey encrypts the connection](/docs/encryption/#how-a-computer-decides-to-join).

## When the host goes offline or stops being the host

If the host disappears from the network because it quit or went to sleep, the controlled computer stays on its screen and shows "The host is offline". It recovers by itself when the host returns.

If the host stops being the host, the computer returns to the home screen but still remembers it, and rejoins it when it becomes a host again.

## Two hosts at the same time

A computer that is itself a host never joins another host. If two computers are made hosts at about the same time, both stay hosts and the others ask you to choose.

![The window of a computer that sees two hosts nearby and asks which one to join](/media/window-choose-host.en.webp)

To move the host role from one computer to another on purpose, see [Make another computer the host](/docs/changing-the-host/). How the host treats a computer that announces itself is described in [Add a computer](/docs/adding-a-computer/).
