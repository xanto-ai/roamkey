---
title: How to copy and paste between two computers with RoamKey
description: What RoamKey's clipboard sync does, where its limits are (plain text up to 100 MiB, files on macOS and Windows), and how to turn it off for one computer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this guide next to the RoamKey logo
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Copy text on one computer, move the pointer to another and paste: RoamKey sends the text along. It handles plain text up to 100 MiB per copy, and on macOS and Windows also files and folders. Sharing is on for new connections, and every direction has its own switch for every computer, so you can turn it off.

## Copy text

1. Select text on one computer and copy it as usual.
2. Move the pointer to the other computer.
3. Paste as usual.

![Text copied on a Mac is pasted into a window on a Windows computer](/media/clipboard.en.webp)

It works in both directions, and between different systems. It also works with a computer that is not next to the host. Between two controlled computers, the text passes through the host.

Sharing starts when a computer connects. You do not have to move the pointer onto it first. One detail: text you copied before you added a computer is not sent afterwards. Copy it again.

## Copy files on macOS and Windows

1. Copy files or folders in Finder or in File Explorer.
2. Move the pointer to the other computer.
3. Press Command+V on macOS or Ctrl+V on Windows.

Copying only announces the list of files. The files themselves are sent, encrypted, when you paste. This means the computer you copied from must still be connected, and must still have the files, at that moment.

![Two files copied on one Mac appear in a folder on another Mac after pasting](/media/files.en.webp)

- On a Mac, paste once in a Finder window or on the desktop and carry on with something else. The files appear in that folder when they are complete. The first time, macOS asks whether RoamKey may control Finder.
- In any other app on a Mac, RoamKey does not paste by itself if the download takes longer than 15 seconds. It tells you when the files are ready, and you press Command+V again.
- On a Mac, a small window in the top right corner shows what is arriving, with a button to cancel. On Windows, a download over 50 MB shows a notice when it starts.
- Only the plain paste shortcut is handled this way. Paste from a menu behaves as usual.

![The small window in the corner of a Mac: one transfer in progress with its progress bar, and one that is complete](/media/window-transfer.en.webp)

Copying files to and from Windows is new and needs more testing. Linux does not support copying files yet. The details are in [Copying files](/docs/copying-files/).

## The limits

- **Plain text only.** Formatting is not kept. Images are not synced, and neither is rich text.
- **Up to 100 MiB per copy.** The limit counts bytes in UTF-8, not characters: an English letter takes one byte and most Chinese characters take three. Longer text is not sent, and a notification says so. It stays on the clipboard of the computer where you copied it.
- **Long text needs a little more.** Copying text longer than a few kilobytes is new and has been tested on macOS only, not yet on Windows or Linux. Both computers need a version with long-text support, and the TCP port of RoamKey has to be open. On Linux it has some limits of its own. See [Long text](/docs/clipboard-sync/#long-text).
- **The other computer must be connected.** A copy made on a controlled computer while the host is not connected is not kept for later.
- **Very quick copies.** RoamKey looks at the clipboard at short intervals. Two copies made almost at the same moment may arrive as one.

## Turn it off for one computer

Each connection has four switches. Text and files are separate, and so are the two directions.

| Switch in Settings | What it allows |
| --- | --- |
| **Share Clipboard With This Peer** | Text you copy on this computer goes to that computer |
| **Accept Clipboard From This Peer** | Text copied on that computer is put on this computer's clipboard |
| **Send files** | Files you copy or drag on this computer can go to that computer |
| **Receive files** | Files copied or dragged on that computer can arrive on this computer |

To change them on the host:

1. In the host window, open the menu on the tile of the computer and choose **Details…**. Settings opens with the row of that computer expanded.
2. Turn off the switches you do not want.

![The four sharing switches of a connection in the Settings window: two for the clipboard and two for files, all turned on](/media/window-sharing.en.webp)

The change works at once and is kept after a restart. Both computers are checked for each direction, so a direction is closed as soon as one of the two has it turned off. On a controlled computer, the switches for the host are in **Settings**, under Incoming Connections.

Turning off the text switches leaves file copying on, and the other way round. For a computer that cannot take files, such as a Linux computer, **Send files** and **Receive files** are greyed out.

## Keep passwords out of it

Some copies should never leave the computer.

- In **Settings**, under Clipboard Privacy, choose **Manage** and pick the apps whose copies are never shared, for example a password manager. RoamKey looks at which app is in front at the moment of the copy.
- On macOS, copies that an app marks as concealed are left out automatically. Most password managers mark their copies this way.

![The Clipboard Privacy window with two suppressed apps and a picker for adding another](/media/window-clipboard-privacy.en.webp)

The list is kept for each computer, so set it on every computer where you copy passwords.

## Where to read more

- [Clipboard sync](/docs/clipboard-sync/) describes every switch and the matching keys in the configuration file.
- [Copying files](/docs/copying-files/) covers dragging files across the screen edge and the limits on Windows.
- [Encryption](/docs/encryption/) explains how the connection between the computers is protected.
