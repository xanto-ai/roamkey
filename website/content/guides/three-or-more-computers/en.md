---
title: How to use one keyboard and mouse with three or more computers
description: How to arrange three or more computers in RoamKey, in a row or a grid, what happens at an edge without a neighbour, and how to change the host later.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this guide next to the RoamKey logo
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Make one computer the host and drag each of the others into the arrangement. Every computer becomes a tile on a grid, and you place the tiles so that they match your desk. The pointer crosses wherever two tiles share an edge, and it can cross several computers in a row. There is no limit on the number.

## Add the computers

1. Open RoamKey on every computer.
2. On the computer with the keyboard and mouse, click **Make This the Host**.
3. The others appear as cards under **Computers waiting to be added**. Drag each one you recognize into the arrangement and let go where it stands on your desk. A dashed outline shows where it will land; this can also be between two computers.

If you choose **Add** in the menu of a card, the computer gets the free cell nearest to the host. The first one added this way lands on the right of the host, the second on the left, the third below and the fourth above. Later ones fill the corners, then the next ring. You can change the layout at any time.

![An arrangement grows from three computers in a row to five and then to nine around the host, and the pointer visits them across the edges they share](/media/grid-nine.webp)

## How the grid works

- The canvas is a grid of equal cells, and each computer takes one cell.
- A computer with several monitors is one tile. The pointer crosses at the outer edge of its whole desktop.
- Two tiles that share an edge are neighbours. The pointer crosses that edge at the matching height or width.
- Corners do not connect. The pointer reaches a tile that is diagonally next to another only by way of tiles that share an edge.
- The computers always stay in one connected block. If a move would leave a computer on its own, it is pulled back against the others.

## A row

Three screens side by side are a simple example: the host in the middle, one computer on the left, one on the right.

The host does not have to be in the middle. With the host on the left, then computer B, then computer C, you reach C by crossing B: push the pointer over the right edge of the host and then over the right edge of B. It comes back the same way. Wherever the pointer is, it is still the keyboard and mouse of the host.

![Dragging a computer's tile to another side on the canvas; a dashed outline shows where it will land](/media/arrange.en.webp)

## A grid

Computers can also be above and below. A laptop that sits under a monitor gets the cell below that computer's tile.

![Nine computers in a grid on the canvas: the host in the middle and eight connected computers around it](/media/window-nine.en.webp)

## Move a tile

- Drag a tile and let go. A dashed outline shows where it will land. This works for the tile of the host too.
- Drop a tile on the middle of another tile, and the two change places.
- Drop a tile between two others, near the edge they share, and it goes in between them. The tiles on one side make room.
- Or select a tile and press an arrow key, or open the menu on the tile and choose **Move Left**, **Move Right**, **Move Up** or **Move Down**. When no place is free in that direction, RoamKey says "There's no room on that side".
- With many tiles, **Fit to Window** rescales the canvas.

![A tile is dragged between two computers, and the tiles on one side make room for it](/media/window-insert.en.webp)

The new arrangement works at once and is saved. It is still there after a restart, and after a computer went offline and came back.

Each tile shows the wallpaper of its computer. If you are still not sure which is which, **Identify** in the menu of a tile makes that computer show its name on its own screen for a few seconds.

## Edges without a neighbour

An edge with no tile next to it behaves like the edge of an ordinary screen: the pointer stops there.

When a computer in the middle is offline, the pointer passes over it in a straight line to the next computer that is online. A computer that can only be reached by going around the offline one cannot be reached for the moment. Its tile says so.

![One computer is offline, and the tile behind it says that it cannot be reached right now](/media/window-unreachable.en.webp)

## Clipboard and files with several computers

Clipboard text is shared with every connected computer, also with those that are not next to the host. Between two controlled computers it passes through the host.

Files can be copied and pasted between Macs and Windows computers in the same way. Dragging files has limits:

- Dragging files from one controlled computer to another controlled computer is not supported. Copy and paste them.
- Dragging files from the host through one computer to a farther one has not been verified.

## Other limits to know

- While a mouse button is held down, the pointer does not move from one controlled computer to the next. Release the button and push again. A file drag that starts on the host is the exception.
- Arranging several computers has not been tested on Linux yet.

## Change the host

To work from the keyboard and mouse of another computer, click **Make This the Host Instead** in its RoamKey window.

- The arrangement stays. All computers keep their positions relative to each other.
- The other computers follow the new host by themselves, and you do not have to add them again. A computer that has **Ask before joining a host** turned on asks first, and a computer on which you pressed **Disconnect** does not follow.
- If the old host is offline, the button is disabled. Click **Disconnect**, then **Make This the Host**. This is a new start, and the other computers have to be added again.

The details and the messages you may see are in [Changing the host](/docs/changing-the-host/).
