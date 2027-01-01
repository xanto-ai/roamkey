---
title: How to share one keyboard and mouse between a Mac and a Windows PC
description: Step by step, from the download to the first crossing. Install RoamKey on the Mac and the Windows PC, choose the host, drag in the other one and cross over.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: The title of this guide next to the RoamKey logo
topic: t003
product: 0.19.5
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Install RoamKey on both computers and open it on both. On the one that has the keyboard and mouse, click **Make This the Host**. When the other computer appears, drag it into the arrangement. Then push the pointer over the edge of the screen: it continues on the other computer, and the keyboard follows. RoamKey is free.

![The pointer moves from a Mac to a Windows computer, text is typed there on the same keyboard, and the pointer goes back](/media/mac-windows.webp)

## What you need

- A Mac with Apple silicon and macOS 15 or later. On an Intel Mac, RoamKey has to be built from source; see [Building from source](/docs/building-from-source/).
- A PC with 64-bit Windows 10 or later.
- Both computers on the same local network, by cable or by Wi-Fi. Use a network you trust.
- A screen for each computer. RoamKey shares the keyboard and mouse, not the picture.
- The same version of RoamKey on both.

## Step 1: Install RoamKey on the Mac

1. Get the `.dmg` file from the [download page](/download/).
2. Open it and drag RoamKey into Applications.
3. Start RoamKey. The app is signed with a Developer ID and notarized by Apple.
4. A **Set Up RoamKey** window lists two permissions, Accessibility and Input Monitoring, each with an **Open Settings** button. Allow them in System Settings. RoamKey restarts by itself when they are allowed. Accessibility alone is enough for RoamKey to work.

![The setup window on a Mac with the two permissions RoamKey asks for, Accessibility and Input Monitoring, both not allowed yet](/media/window-permissions.en.webp)

RoamKey runs in the menu bar and has no Dock icon. Use the menu bar item to open its window.

## Step 2: Install RoamKey on the Windows PC

1. Get the `-setup.exe` file from the [download page](/download/) and run it. It installs for the current user and needs no administrator rights.
2. Start RoamKey from the last page of the installer or from the Start menu.
3. On the first start, RoamKey asks once for administrator confirmation so that it can add a rule to Windows Firewall. Confirm it. Without the rule, the two computers may not reach each other.

Closing the window does not quit RoamKey. It stays in the notification area. Windows 11 puts new icons into the overflow area behind the small arrow; you can drag the RoamKey icon onto the taskbar.

## Step 3: Choose the host

Both computers now show the same small window: the name of the computer, its address on the local network and a **Make This the Host** button.

The host is the computer with the keyboard and mouse. Either the Mac or the Windows PC can be the host. Click **Make This the Host** on that one. Its window grows and starts looking for nearby computers.

## Step 4: Drag the other computer in

The other computer appears in the host window as a card under **Computers waiting to be added**. You do not type an address. Drag the card into the arrangement above it and let go on the side of the host where that computer stands on your desk. The host connects to it and puts its tile there. From now on it connects by itself, and you are not asked again.

![Clicking “Make This the Host”, then dragging the cards of two computers into the arrangement, where they become connected tiles](/media/setup.en.webp)

Only add computers you recognize. A computer you add receives your keyboard and mouse input and shares the clipboard and files with the host.

## Step 5: Check the side

If the tile is not on the side where the other computer stands, drag it to the correct side of the host tile and let go. A dashed outline shows where it will land. The change works at once and is saved.

![Dragging a computer's tile to another side on the canvas; a dashed outline shows where it will land](/media/arrange.en.webp)

## Step 6: Cross over

Push the pointer over the screen edge where the two tiles touch. It continues on the other computer, and what you type now goes there. Push back over the same edge to return.

If the pointer ever stays on the other computer, press the release shortcut. By default it is Ctrl + Shift + Alt + Super, and it brings the keyboard and mouse back to the host.

## Mac and Windows: what to know

- **Command and Control.** If the Mac is the host, you can turn on **Use Command as Control** for the Windows PC. Command+C, V, A and Z then arrive on Windows as Ctrl+C, V, A and Z. The Control key keeps working as Control. On the tile of the Windows PC, open the menu and choose **Details…** to find the switch. It is off by default.
- **An invisible pointer on Windows.** If no real mouse is connected to the Windows PC, the pointer is invisible there while another computer controls it. This is a known issue.
- **Copy and paste.** Text you copy on one computer can be pasted on the other, up to 100 MiB per copy. Copying long text is new and has not been tested on Windows yet. See [Copy and paste between computers](/guides/copy-and-paste-between-computers/).
- **Files.** Copy files in Finder and paste them in File Explorer with Ctrl+V, or the other way round with Command+V. The Mac receives them in the background, so you can carry on with something else. Copying files to and from Windows is new and needs more testing. See [Copying files](/docs/copying-files/).

## If the other computer does not appear

Click **Discover** on the host. If nothing is found, go through [Computers do not find each other or do not connect](/guides/computers-cannot-connect/).

## More than two computers

The same steps work for a third and a fourth computer. See [Three or more computers](/guides/three-or-more-computers/).
