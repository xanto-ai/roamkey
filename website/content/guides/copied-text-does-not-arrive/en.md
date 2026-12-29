---
title: Why did the text I copied not arrive on the other computer?
description: "When copied text does not reach the other computer: a short test, then the causes one by one, from the switches and excluded apps to long text and the TCP port."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: The title of this guide next to the RoamKey logo
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Usually for one of these reasons: the computers were not connected when you copied, a clipboard switch is off on one of them, the app is on the list of suppressed apps, or the text is long and needs something more. Copy one short line again first. Whether it arrives tells you where to look.

## Start with one short line

Open a plain text editor, copy a few words, move the pointer to the other computer and paste there.

![A line of text copied on a Mac is pasted into a message on a Windows computer](/media/clipboard.en.webp)

| What happens | Where to look |
| --- | --- |
| The short line arrives, and so does your text when you copy it again | The first copy was made too early. See "The copy was made too early" |
| The short line arrives, a long text does not | See "The text is long" |
| The short line arrives, a copy from one particular app does not | See "The app is excluded" and "It was not plain text" |
| It arrives in one direction only | See "A switch is off" |
| Nothing arrives in either direction | See "The computers are not connected", then "A switch is off" |

## The computers are not connected

Text travels only between connected computers. Look at the host window: the tile of the other computer has to say "Connected". If it says "Connecting…", "Disconnected" or "Offline", solve that first; [Computers do not find each other or do not connect](/guides/computers-cannot-connect/) goes through the steps.

![The host window with four computers around the host: one is connected, one is connecting, one is disconnected and one is offline](/media/window-offline.en.webp)

A computer that still waits as a card under **Computers waiting to be added** gets no text either, and the host ignores what is copied there. Drag the card into the arrangement.

When you copy between two controlled computers, the text goes through the host. Both of them have to be connected to it.

## The copy was made too early

RoamKey does not send afterwards what it missed. The text has to be copied again in these cases:

- You copied it before you added the other computer.
- You copied it while the other computer was asleep, offline or disconnected. Such a copy is not kept for later, in either direction.
- You copied two things almost at the same moment. RoamKey looks at the clipboard at intervals, and two very quick copies can count as one.

**Copy something else in between.** RoamKey does not send the same short text twice in a row, even if the first copy never arrived. Copy any other word first, wait a second, then copy your text again. This applies to every "copy again" on this page.

There is one special case. If the host connected to a computer by itself in an old version, one that did not ask about new computers yet, that computer gets no text until you have moved the pointer onto it once.

## A switch is off

Each direction has its own switch, and both computers have to allow it. One switch that is off, on either side, stops that direction and leaves the other one working.

![Two computers with a switch for each direction of the clipboard: when one is turned off, the copy stops at a barrier, and the other direction stays open](/media/clipboard-direction.webp)

These are the switches when one computer is the host and controls the other:

| Direction | On the host | On the controlled computer |
| --- | --- | --- |
| From the host to the controlled computer | **Share Clipboard With This Peer** | **Accept Clipboard From This Peer** |
| From the controlled computer to the host | **Accept Clipboard From This Peer** | **Send Clipboard Back To This Peer** |

1. On the host, open the menu on the tile of the computer and choose **Details…**. Settings opens with its row expanded.
2. On the controlled computer, open **Settings** and expand the row of the host under Incoming Connections.
3. Turn on what is missing. It takes effect at once. Then copy another word, and after that your text again.

New connections start with all of these on. Three things can still leave them off: somebody turned them off, the connection comes from a version before 0.18.0, or the entry in `config.toml` was written by hand. In such an entry, a missing clipboard key counts as off. The keys are listed in [Sharing defaults](/docs/configuration/#sharing-defaults).

The switches **Send files** and **Receive files** have no influence on text.

## The app is excluded

RoamKey can keep the copies of chosen apps on the computer where they are made. It checks which app is in front at the moment you copy.

1. On the computer where you copied, open **Settings**.
2. Under Clipboard Privacy, choose **Manage**.
3. If the app is in the list and should not be, remove it. Then copy another word, and after that your text again. The list belongs to this computer only; the other one has its own.

On a Mac there is a second reason. Many password managers mark their copies as concealed, and RoamKey never sends those, even when the app is not in the list. This is intended, and there is nothing to repair. The mark is a [convention among Mac apps](https://nspasteboard.org/).

## The text is long

Text longer than a few kilobytes takes a different path: the other computer fetches it over the encrypted TCP connection that files use as well. Short text needs none of that, which is why a short line can arrive while a long document does not. Check three things.

- **The version.** Both computers need RoamKey 0.19.2 or later. Before that, long text was lost without a message.
- **The TCP port.** TCP uses the same number as the UDP port for the keyboard and mouse, 4252 unless you changed it. If only UDP is open in a firewall, the pointer and short text work and long text does not. The port has to be open on the controlled computer, for both directions. On Windows, the rule that RoamKey adds covers TCP as well. On Linux, `sudo roamkey firewall` opens UDP only, so allow the TCP port yourself. See [Firewall and ports](/docs/command-line/#firewall-and-ports).
- **The size.** One copy can hold up to 100 MiB of text. Anything longer is not sent. Save it as a file; between Macs and Windows computers you can [copy the file](/docs/copying-files/) instead.

Notifications help to tell these apart. None of them names the TCP port, and if the computer you copied on has the old version, nothing appears.

| Notification | Where it appears | What to do |
| --- | --- | --- |
| "This text is too long to copy to your other computers" | Where you copied | Save the text as a file |
| "needs a newer version of RoamKey to receive long text" | Where you copied | Update RoamKey on the computer it names |
| "didn't arrive. Copy it again." | Where you want to paste | Copy again; if it comes back, check the TCP port |
| "Receiving long text from" | Where you want to paste | Wait. Either "The long text has arrived. You can paste it now." follows, or the message that it didn't arrive |

Between two controlled computers, all but the first message can appear on the host instead. On Windows and Linux, these notifications appear only while the RoamKey window process is running, not when only the background service is.

Long text is new and has so far been tested on macOS only, not yet on a real Windows or Linux computer. Linux has some limits of its own: there, the same long text is not sent twice in a row either, and under X11 some programs may be unable to paste a very long text. See [Long text](/docs/clipboard-sync/#long-text).

## It was not plain text

RoamKey syncs plain text, and files between Macs and Windows computers. Pictures, screenshots and formatting are not synced. To send a picture between Macs and Windows computers, save it first, then copy the saved file in Finder or File Explorer.

## If it still does not arrive

Write down which systems you use, the version on each, the direction that fails, and whether a short line gets through. RoamKey keeps a log on every computer; [Command line](/docs/command-line/) says where. With these details, [open an issue on GitHub](https://github.com/xanto-ai/roamkey/issues). Do not include the text you copied if it is private.
