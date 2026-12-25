---
title: How clipboard sync works between your computers
description: What RoamKey's clipboard sync sends, the switch for each direction and each computer, how to keep password managers out of it, and its limits.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about clipboard sync, next to the RoamKey logo on a dark background
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Copy text on one computer and paste it on another: RoamKey syncs the clipboard in both directions between connected computers. It covers plain text up to 100 MiB per copy, and on macOS and Windows also files and folders. New connections have it on, and each direction can be turned off for each pair of computers.

![Text copied on a Mac is pasted into a window on a Windows computer](/media/clipboard.en.webp)

## What is synced

- **Text** on macOS, Windows and Linux. It is sent as soon as you copy it.
- **Files and folders** on macOS and Windows. They are sent only when you paste; see [Copy and drag files](/docs/copying-files/).

Clipboard text also reaches computers that are not next to the host in the arrangement. A computer that is still waiting to be added gets nothing; see [Add a computer](/docs/adding-a-computer/).

## One switch for each direction

Each direction is gated on its own, and both ends must allow it for clipboard text to flow that way.

| Direction | Key in `config.toml` | Where | In the settings window |
| --- | --- | --- | --- |
| Outgoing | `clipboard_send` | each `[[clients]]` entry | **Share Clipboard With This Peer** |
| Incoming | `clipboard_receive` | each `[authorized_fingerprints]` entry | **Accept Clipboard From This Peer** |

With `clipboard_send` on, what you copy on this computer goes to that peer. With `clipboard_receive` on, clipboard text from that peer is applied to this computer's clipboard.

![Each direction of the clipboard has its own switch: with one of them off, copies stop in that direction and still arrive in the other](/media/clipboard-direction.webp)

Files have their own pair of switches, `file_send` and `file_receive`, in the same two places. Text is judged by the `clipboard_*` keys and files by the `file_*` keys, so turning files off leaves text sync running, and the other way round. Both ends are checked in each direction.

In a `config.toml` written by hand, a missing clipboard key counts as off, and a missing file key follows the clipboard key. The defaults of new connections are in [Sharing defaults](/docs/configuration/#sharing-defaults).

## Clipboard from a controlled computer

A computer that is only controlled has no `[[clients]]` entry for the computer that controls it. It can still send its clipboard: its copies travel back over the controller's existing incoming connection. One computer in the middle can therefore drive the others, and you do not have to configure every computer as a client of every other one. Both ends allow it:

- **Controlled computer**: `clipboard_send = true` on the controller's `[authorized_fingerprints]` entry (in the settings window: **Send Clipboard Back To This Peer**).
- **Controller**: `clipboard_receive = true` on that computer's `[[clients]]` entry (in the settings window: **Accept Clipboard From This Peer**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

The controller applies the text and forwards it to its other clipboard peers, so all computers end up with the same clipboard. Copies on the controlled computer are sent only while the controller is connected. A copy made while disconnected is not queued.

## Keep apps out of the clipboard

A suppression list marks applications whose clipboard contents must never be sent on, such as password managers, sensitive editors or Apple Messages. RoamKey checks the app that is in front at the moment of the copy.

In the settings window, open **Clipboard Privacy → Manage**. It has a searchable picker of the apps currently running on this computer, with name and icon, and a list of the apps suppressed now, each removable with one click.

![The Clipboard Privacy window with two suppressed apps and a picker for adding another](/media/window-clipboard-privacy.en.webp)

In `config.toml` the list is `clipboard_suppress_apps`, with one slot per system:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Each computer reads and writes only the slot of its own system and leaves the others untouched. One configuration file can therefore be used on several computers, for example through a dotfiles repository, without one computer writing its identifiers into the wrong slot.

## Automatic suppression on macOS

In addition to your list, RoamKey on macOS leaves out clipboard contents that carry the type [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). This is the community convention used by 1Password, Bitwarden, KeePassXC and most modern password managers, so their copies are suppressed without an entry in the list.

## Three or more computers

Every copy that RoamKey sends carries the certificate fingerprint of the computer it came from. RoamKey remembers the origin and content of each copy for 1 second and does not pass the same one on again. With three or more computers a copy therefore does not come back to where it started: A to B to C does not return to A.

## Long text

Copying long text is new. So far it has been tested on macOS only, not yet on Windows or Linux.

Short text travels together with the announcement of the copy. Text longer than a few kilobytes is fetched right away by the other computer, over the same encrypted TCP connection that files use. This works under these conditions:

- **Both computers need a version with long-text support.** A computer with an older version still gets short text.
- **The TCP port must be reachable.** It has the same number as the UDP port for input, `4252` by default; see [Firewall and ports](/docs/command-line/#firewall-and-ports).
- **Only the clipboard switches count.** Long text follows `clipboard_send` and `clipboard_receive`, not the switches for files.

A notification tells you when a text is over the limit, when a connected computer runs a version that is too old for long text, and when a long text did not arrive. While a slow transfer is running, one notification says that the text is being received and the next one that you can paste it now. On Windows and Linux, these notifications need the RoamKey window process to be running; with only the background service running they are not shown, and the log only says that a notice was not shown, without its text.

On Linux, long text also has some limits of its own:

- The clipboard is read in full twice a second while it holds long text, because Linux offers no cheap way to notice a change.
- Copying the same long text again does not send it again. Copy something else in between.
- The suppression list is checked after the text has been read, so do not switch away from a listed app right after copying a long text.
- Under X11, some programs may be unable to paste very long text. What counts is the maximum request size of the X server, often around 16 MiB.

## Limits

- **Text and files only**, and files on macOS and Windows only. Images and rich text (RTF, HTML) are not synced, and neither is a clipboard that holds several formats at once.
- **Text up to 100 MiB per copy.** Longer text is not sent, and a notification says so. The clipboard of the computer where you copied is not affected.
- **UTF-8 only.** Invalid byte sequences are rejected.
- **Very quick copies may count as one.** RoamKey notices a change by checking the clipboard at intervals, because macOS has no native event for it. Two copies made in very quick succession, within one check, may be merged.
- **Connections from an earlier version.** A connection that the host created automatically in a version that did not ask about new computers yet gets no clipboard text until the pointer has moved onto that computer once. See [How RoamKey encrypts the connection](/docs/encryption/#connections-from-earlier-versions).
