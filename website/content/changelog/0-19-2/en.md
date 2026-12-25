---
title: RoamKey 0.19.2
description: Drag a new computer into place, copy text of up to 100 MiB, receive files on a Mac in the background, and type over a poor connection without losing keys.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: The words RoamKey 0.19.2 next to the RoamKey logo
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 was released on 2026-12-25. It improves four things: adding a computer, copying long text, receiving files on a Mac, and typing over a poor connection. The public version before it was 0.19.0.

The [changelog in the source code](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) also lists a version between the two, with two fixes for computers that change to another network. It was never published on its own. Its fixes arrive with this release, and everything below is new since 0.19.0.

## Drag a new computer into place

Drag the card of a new computer from **Computers waiting to be added** into the arrangement and let go. The computer connects and lands where you let go, also between two others. This replaces the **Allow** and **Ignore** buttons.

![A card is dragged to a free place on the canvas; a dashed outline shows where the computer will land](/media/window-drag-card.en.webp)

To leave a computer out, close its card (**Don’t Add**). To add it without dragging, choose **Add** in the menu of the card. More is in [Add a computer](/docs/adding-a-computer/).

## Copy text of up to 100 MiB

Text of up to 100 MiB can now be copied to another computer. In 0.19.0, text of more than about 4 KB was lost without a word. Long text travels over the same encrypted connection as files.

- A notification tells you when a text is too long, when the other computer runs a version that is too old, and when a text did not arrive. During a slow transfer, one notification says that the text is being received and the next one that you can paste it now.
- Both computers need 0.19.2. A computer with an older version still gets short text.
- Copying long text has been tested on macOS only so far, not yet on Windows or Linux.

The conditions and limits are in [How clipboard sync works](/docs/clipboard-sync/#long-text).

## Files arrive on a Mac in the background

Drop files into a Finder window or on the desktop of a Mac, or press ⌘V there once, and carry on with something else. The files appear in that folder once they are complete. The first time you paste this way, macOS asks whether RoamKey may control Finder.

![Files are dropped into a folder, the work goes on somewhere else, and the files appear in the folder once they are complete](/media/files-background.webp)

A small window in the corner of the screen shows what is arriving, from which computer and how much has arrived, with a button to cancel. Afterwards it says where the files went, or why they did not arrive. It belongs to RoamKey itself, so it does not depend on the notification settings of the Mac. More is in [Copy and drag files](/docs/copying-files/#the-transfer-window-on-a-mac).

![The small window in the corner of a Mac: one transfer in progress with its progress bar, and one that is complete](/media/window-transfer.en.webp)

## Typing over a poor connection

While you control another computer, every key press and click is repeated until that computer confirms it. A short drop-out on the network therefore no longer loses or doubles a key: what you typed is carried out in order.

- If the connection stays down for more than 5 seconds, the mouse and keyboard come back to the host. A notification says how many key presses did not arrive and for which computer. They are not typed later by themselves.
- The shortcut that takes the mouse back always works, also while the connection is down.
- Both computers need 0.19.2. With an older version on either side, keys behave as before.
- This has been tested between Macs, not yet on a real Windows or Linux computer.

The details are in [Typing over a poor connection](/docs/arranging-computers/#typing-over-a-poor-connection).

## Other changes and fixes

- **Changing networks.** Computers connect again by themselves after they changed to another network or back. In 0.19.0, RoamKey sometimes had to be restarted for this.
- **Connections from before automatic discovery.** They find their computer again when its host name changes with the network, and no longer mix it up with another computer of the same name.
- **Putting a computer between two others.** A tile that you drop between two others now goes in between them in one drag. When you drop it on the middle of a tile, the two still swap places.
- **The pointer on a controlled Mac.** It no longer gets stuck there when the release of a right, middle or side mouse button was lost on the way.
- **Files dropped into a Finder window.** On recent versions of macOS, they were lost when you touched the mouse or keyboard during the transfer. This no longer happens.
- **Files dropped into another app on a Mac.** If a click, a key press or a scroll cancels the hand-over, the files are now kept for a day instead of being deleted.
- **exFAT disks.** On a Mac, files can now be put into a folder on an exFAT disk.
- **Computers that have not accepted joining yet.** They are no longer shown in the host window. Their card appears once they accept.

## Known limits

- Copying files to and from Windows is still new. It has not yet been run from start to finish on a real Windows desktop.
- On Windows, a command sent with `roamkey cli` can get lost.

## Upgrading

Upgrade all your computers together. Copying long text and repeating lost key presses work only when both computers have 0.19.2.

RoamKey does not check for new versions and does not update itself. Get the installer from the [download page](/download/), quit RoamKey, install this version over the old one, and do the same on your other computers. Settings and connections are kept. On Linux and Intel Macs, build it from source; see [Building from source](/docs/building-from-source/).
