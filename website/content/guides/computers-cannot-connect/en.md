---
title: "Computers do not find each other or do not connect: what to check"
description: "What to check, in order, when RoamKey does not find a computer or does not connect to it: the card on the host, the network, the firewall, the IP address."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this guide next to the RoamKey logo
topic: t002
product: 0.19.2
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Check these things in order: RoamKey is open on every computer and exactly one of them is the host; you dragged the new computer into the arrangement; all computers are on the same local network; the firewall lets RoamKey through on port 4252. If the network keeps devices from seeing each other, add the computer by its IP address.

![Four things to check in turn: RoamKey is open, the computer has been added, both are on the same network, and the firewall lets RoamKey through](/media/check-connection.webp)

## Read what the window says

The text in the RoamKey window usually tells you which step is missing.

| What you see | What it means |
| --- | --- |
| "Waiting for a host…" | No host has connected to this computer yet. Often no computer is the host, or this computer cannot see it. Steps 1 and 3. |
| "No other computers found", on the host | Discovery found nothing. Steps 1 and 3. |
| "Waiting to be added", on the host | The computer was found. Step 2. |
| "Waiting for the host to connect" | Often a card is waiting on the host. Step 2. |
| A grey tile that says "Offline" | The computer is known but cannot be reached now. Steps 3 and 4. |
| "The host is offline" | The host quit, went to sleep or left the network. See the last section. |

## Step 1: RoamKey is open, and one computer is the host

1. Open RoamKey on every computer. Closing its window does not quit it: on macOS it stays in the menu bar, and on Windows in the notification area.
2. On the computer that has the keyboard and mouse attached, click **Make This the Host**.
3. Make sure no other computer is a host, because a host never joins another host. On a computer that became a host by mistake, click **Stop Being the Host**.
4. On the host, click **Discover**. The search ends after 15 seconds at the latest and then says what it found.
5. Use the same version of RoamKey on all computers.

![The RoamKey window before anything is connected: the name and address of the computer and the button Make This the Host](/media/window-home.en.webp)

## Step 2: Add the computer on the host

The host does not connect to a new computer by itself. The computer waits as a card under **Computers waiting to be added**. Drag the card into the arrangement above it. Until you do, the computer is not connected.

![The host window with one connected computer on the canvas and the cards of two new ones below it, waiting to be added](/media/window-allow.en.webp)

- The card gives no notification. If the host window is closed, open it and look.
- If you closed the card (**Don’t Add**), or chose **Remove** on a tile, the computer does not come back by itself. Click **Discover**; the card returns, and you can drag it in.

The other side can ask too. A computer that already belongs to another host, or that has **Ask before joining a host** turned on, shows a question with **Join** and **Don't Join**. Answer it on that computer; until then it has no card on the host. A computer on which you pressed **Disconnect** waits until you click "Reconnect to" and the host name on its home screen. The rules are in [Who may control a computer](/docs/who-may-control/).

## Step 3: All computers are on the same network

Automatic discovery works inside one local network.

- Make sure all computers are on the same network.
- Some networks keep devices from seeing each other, for example some guest Wi-Fi. Discovery cannot work there. Go to step 5.
- Discovery uses mDNS, which is a form of multicast. In **Settings**, under Network Discovery, **mDNS Discovery** must be on, on every computer. If something on the network blocks multicast, go to step 5.

![The host window when the search found no other computer, with things to check and a link for adding one by IP address](/media/window-not-found.en.webp)

## Step 4: The firewall lets RoamKey through

RoamKey uses UDP port 4252 for keyboard and mouse, unless you chose another port in Settings. Copying files and long text uses the same port number over TCP.

- **Windows.** When RoamKey starts and Windows Firewall has no rule for it yet, RoamKey asks once for administrator confirmation and adds the rule. If you declined, it does not ask again. Open a command prompt as administrator and run `roamkey firewall`.
- **Linux.** Run `sudo roamkey firewall`. With ufw or firewalld it adds the rule itself; with nftables or iptables it only prints the command, and you run it yourself. It opens UDP only. For long text, also allow the same port number over TCP yourself.
- **Any other firewall.** Make sure UDP port 4252, or the port you chose, is open in it, and the same port number over TCP for copying files and long text.

## Step 5: Add the computer by IP address

When discovery cannot find a computer, you can name it yourself. Every computer shows its name and its address on the local network in the first RoamKey window.

1. On the host, open **Settings**. Under Outgoing Connections, click **Add**. Enter the host name or IP address of the other computer, for example `192.168.1.20` or `office-pc.local`, and the port and side where asked.
2. On the other computer, open **Settings**. Under Incoming Connections, click **Authorize**. Enter the certificate fingerprint of the host, which the host shows in Settings under General.

A computer added this way appears in the host window like the others. Two things differ: it connects without waiting as a card, and the host does not check which computer answers at that address. Use this only on a network you trust. More detail is in [Adding a computer](/docs/adding-a-computer/).

## After sleep, a restart or a change of network

- A computer you added reconnects by itself after it restarts or wakes up. RoamKey starts in the background when you sign in, unless you turned **Launch at login** off.
- When the host sleeps or quits, the other computers show "The host is offline" and recover by themselves when it returns.
- A computer that changed to another network connects again by itself once it is back on the same local network as the host. In version 0.19.0, RoamKey sometimes had to be restarted for this; that has been fixed since. If it still happens, quit RoamKey on that computer and open it again.

## When the connection drops while you type

A short drop-out does not lose or double a key: RoamKey repeats every key press and click until the other computer confirms it. If the connection stays down for more than 5 seconds, the keyboard and mouse come back to the host, and a notification says how many key presses did not arrive. Look at what is on the other computer and type again what is missing. Both computers need a version with this feature; see [Typing over a poor connection](/docs/arranging-computers/#typing-over-a-poor-connection).

## If it still does not work

RoamKey writes a log on every computer; [Command line](/docs/command-line/) says where. [Open an issue on GitHub](https://github.com/xanto-ai/roamkey/issues) and say which systems you use and what each window shows.
