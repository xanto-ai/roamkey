---
title: Arrange your computers the way they sit on your desk
description: Drag the tiles on the host's canvas to set which screen edge leads to which computer. How tiles move, how the pointer crosses, and the limits.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about arranging computers, next to the RoamKey logo on a dark background
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

On the host, the main window shows a canvas with one tile per computer. Drag the tiles until they match where the computers sit on your desk. Two tiles that share an edge are neighbours: push the pointer over that edge and it moves to the other computer. The arrangement is saved automatically.

![Dragging a computer's tile to another side on the canvas; a dashed outline shows where it will land](/media/arrange.en.webp)

## The tiles

The tile of the host itself is marked **Host**. Every tile shows the computer's name over that computer's own desktop wallpaper, sharp by default. Move the pointer onto a tile and the wallpaper turns into frosted glass over about 0.2 seconds; move away and it sharpens again. The tile of this computer on the first screen and on a controlled computer's window behaves the same way. A tile that is not connected is greyed out and says "Offline".

## Where a new computer lands

The tiles sit on a grid of equal cells, one per computer. There is no limit on how many computers you can arrange.

A computer you drag in lands where you let go of its card. A computer you add with **Add** in the menu of its card takes the free cell nearest to the host that touches a computer already on the canvas, so computers added this way one after another land in the order in which you add them. The first four land on the right, then left, then below, then above the host. Later ones fill the corners and the next ring outward.

![An arrangement grows from three computers in a row to five and then to nine around the host, and the pointer visits them across the edges they share](/media/grid-nine.webp)

## Move a tile

- Drag a tile (the host's own tile included) and let go. A dashed outline shows where it will land. Drop it on the middle of another tile and the two swap places. Drop it between two tiles that are next to each other, side by side or one above the other, near the edge they share, and it goes in between them: the tiles on one side move a cell outwards, and everything keeps its order. Drop it in empty space and it lands in the nearest spot that touches another computer.
- Or select a tile and press an arrow key, or open the menu on the tile and choose **Move Left**, **Move Right**, **Move Up** or **Move Down**. The tile moves one cell, or swaps with the computer in that cell. If that cell cannot be used, the tile goes to the nearest usable place in that direction. When there is none you see "There's no room on that side".
- The computers always stay in one connected block. When a move would leave a computer on its own, it is pulled back against the others. The dashed outline shows the final spot.
- The new arrangement takes effect for the pointer at once and is saved automatically. It stays the same after a restart, and when a computer goes offline and comes back.

![A tile is dragged between two computers, and the tiles on one side make room for it](/media/window-insert.en.webp)

## Move the pointer between computers

Push the pointer over the edge that two tiles have in common and it moves to the neighbour, at the matching height or width. Corners do not connect, and an edge with no neighbour stops the pointer inside the screen.

The pointer can cross several computers in a row (host, then B, then C) and come back the same way. It always stays the host's keyboard and mouse. A computer with several monitors counts as one tile; the pointer crosses at the outer edge of its whole desktop.

Clipboard text is shared with computers that are not next to the host as well, under the usual switches. Copying and dragging files works between Macs and Windows computers; see [Copy and drag files](/docs/copying-files/).

If a computer on the way is offline, the pointer passes over it in a straight line to the next online computer. A computer that can be reached only by going around the offline one cannot be reached for the time being. Its tile says "A computer on the way is offline, so this one can't be reached right now".

![One computer is offline, and the tile behind it says that it cannot be reached right now](/media/window-unreachable.en.webp)

## The menu on a tile

- **Identify** makes that computer show its name on its own screen for a few seconds. It is offered only for computers running a version that has this function.
- **Details…** opens **Settings** with that computer's row expanded.
- **Remove** asks you to confirm and then takes the computer off the canvas; it is no longer added on this host. The computer goes back to its home screen, and the others close up the gap. It does not come back by itself: after the next **Discover** it appears again under **Computers waiting to be added**, and you have to add it again. It is then placed afresh, not in its old cell. The host cannot be removed, and neither can a computer you added by IP address (delete that one in **Settings**).

![The open menu of a tile with the four moves, Identify, Details and Remove](/media/window-menu.en.webp)

**Fit to Window**, a button on the canvas, rescales the canvas. With many tiles you can zoom in and scroll.

The **Position** option of a connection (in **Settings** and on the command line) still works. It now means "the cell right next to the host on that side". If a computer is already there, the two swap.

## Wallpaper on the tiles

A tile can show two things, and they travel differently.

- **The sharp wallpaper.** Each computer makes a reduced version of its wallpaper, at most 640 pixels on the longest side. The host fetches it over the encrypted connection, and only from a computer it is connected to at that moment. It is never put in the local network announcement and never offered to a computer that is still waiting to be added or to any other computer. It is kept in memory only, not on disk and not in the log. The wallpaper file itself never leaves the computer. The host fetches it when a computer connects and when its colours change, and asks again every 30 seconds; with no window open it fetches nothing. Both computers need this version: against an older one the tile keeps the colour blocks.
- **The colour blocks.** Each computer also works out 40 colour blocks (8 across, 5 down; each is the average colour of its part of the wallpaper) and puts them in its announcement on the local network. Only these 40 colours are public. Nothing in 40 blocks can be read as text or a face, but any other device on the same network can see them.

Until the sharp version has arrived, the tile shows a blurred version made of the 40 colour blocks. When no wallpaper is available at all, the tile gets a colour of its own that never changes for that computer.

When a wallpaper comes in a light and a dark version, the tile shows the one on that computer's desktop: the version you fixed in the system's settings, or otherwise the one that goes with light or dark mode. A change of wallpaper, or of light and dark mode, reaches the host in about 20 seconds, or up to about 50 seconds for the sharp version if an announcement is lost.

A wallpaper cannot be read when it is a plain colour, a video wallpaper or one of a few file formats. It is also not read when the file lies in a place that would make macOS ask for permission: external or network disks, the Desktop, Documents or Downloads folders, and iCloud. RoamKey does not read from there, so that no permission prompt appears. The tile shows the colour of its own until you move the file elsewhere.

There is no switch for this in the interface. The environment variable `ROAMKEY_NO_WALLPAPER`, meant for testing, makes a computer behave as if it had no readable wallpaper: it sends neither form.

## Typing over a poor connection

While you control another computer, every key press and click is numbered and repeated until that computer confirms it. A short drop-out on the network therefore does not lose or double a key: what you typed is carried out in order, as soon as the link recovers.

- If the connection stays down for more than 5 seconds, the mouse and keyboard come back to the host. A notification says how many key presses did not arrive and for which computer, never which keys. They are not typed later by themselves, because by then you may be working somewhere else. Look at what is on that computer and type again what is missing.
- The shortcut that takes the mouse back always works, also while the connection is down.
- Both computers need a version with this feature. With an older version on either side, keys behave as before.
- This has been tested between Macs, not yet on a real Windows or Linux computer.

## Limits

- Dragging files from one controlled computer to another controlled computer is not supported; copy and paste instead. Dragging files from the host through one computer to a farther one has not been verified.
- While a mouse button is held down, for example while selecting text or dragging a window, the pointer does not move from one controlled computer to the next. It stays inside the screen edge of the first. Release the button and push again. A file drag that starts on the host is the exception.
- A computer running a version from before the arrangement canvas works as before. It can only be entered when it sits right next to the host, and it cannot be used as a way through to another computer. It has no **Identify** and cannot take over or be taken over as host.
- Arranging several computers has not been tested on Linux yet. The canvas, crossing several computers and the wallpaper tiles may not work there as described.
- Edit the `[arrangement]` table in the configuration file by hand only while RoamKey is not running. A change made while it runs does not take effect and is overwritten the next time RoamKey saves the arrangement. See [The configuration file](/docs/configuration/).
