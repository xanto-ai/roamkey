---
title: Copy and drag files between Mac and Windows computers
description: Copy files on one computer and paste them on another, or drag them across the screen edge. How the transfer works, where files land, and the limits.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about copying files, next to the RoamKey logo on a dark background
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copy files or folders in Finder on macOS or in File Explorer on Windows, move to another computer and paste. The files are sent only when you paste. You can also drag them across the screen edge. This works between Macs and Windows computers. It is new on Windows and needs more testing, and Linux does not support it yet.

![Two files copied on one Mac appear in a folder on another Mac after pasting](/media/files.en.webp)

## Copy and paste

Files and folders, one or many and of any size, can be pasted on another computer. Copying only announces the list of files. The bytes move when you press **⌘V** (macOS) or **Ctrl+V** (Windows) on the receiving computer.

On macOS, press ⌘V once in a Finder window or on the desktop and carry on with something else. RoamKey asks Finder which folder is open at that moment, downloads in the background and puts the files there, however long it takes. The first time, macOS asks whether RoamKey may control Finder. If you do not allow it, pasting in Finder works as in other apps, described below, except that this first time you press ⌘V once more. You can change it later in System Settings → Privacy & Security → Automation. A Finder window that does not show a real folder, such as Recents, search results or a tag, cannot take the files directly: pasting there also works as in other apps.

In any other app on macOS:

1. RoamKey holds back the ⌘V and downloads the files into `~/Library/Caches/RoamKey/received/`.
2. It puts them on the pasteboard as regular file URLs and then sends the ⌘V on to the app.
3. If the download takes longer than 15 seconds, RoamKey does not paste automatically, because you may be doing something else by then. It tells you when the files are ready; press ⌘V again to paste.

Windows works the same way with Ctrl+V. The files are downloaded into `%LOCALAPPDATA%\RoamKey\Cache\received\`, put on the clipboard as a file list, and then Ctrl+V is sent on to the program.

On Windows, a download over 50 MB shows a notice when it starts, and so does a failure. On macOS, a small window shows both; it is described in the next section. Failures are also written to the log.

## The transfer window on a Mac

A transfer that takes more than a second shows up in a small window in the top right corner of the screen of the receiving Mac: what is coming, from which computer, how much has arrived, and a button to cancel. Several transfers can run at once, each with its own row; up to five rows are shown, those in progress first. The window says where the files went and disappears after a few seconds; a failure stays until you close it. It belongs to RoamKey itself, so it does not depend on the notification settings of the Mac.

![The small window in the corner of a Mac: one transfer in progress with its progress bar, and one that is complete](/media/window-transfer.en.webp)

There is never half a file in the folder. Files are collected in RoamKey's own cache first and only then moved to the folder, so a cancelled or broken transfer leaves nothing there. If the folder is deleted or renamed in the meantime, or its disk is full or unplugged, the files are kept in `~/Library/Caches/RoamKey/drops/` for a day, and the window says so. For a folder on another disk, the startup disk needs enough free space as well, and the files are copied once more at the end.

## The switches for files

Copying files and dragging them across the screen edge are governed by two switches for each pair of computers: **Send files** (`file_send`) and **Receive files** (`file_receive`). They are independent of the switches for clipboard text; see [One switch for each direction](/docs/clipboard-sync/#one-switch-for-each-direction).

![The four sharing switches of a connection in the Settings window: two for the clipboard and two for files, all turned on](/media/window-sharing.en.webp)

Files take the same route as text. This includes a host that relays between two controlled computers.

## How the transfer works

- **Shortcut.** Only plain ⌘V (macOS) or Ctrl+V (Windows) is held back. ⌘⇧V, Ctrl+Shift+V and Edit → Paste in a menu behave as usual.
- **Transport.** Files go over TLS on TCP, on the same port number as the UDP input traffic (`4252` by default). The computer that dials the input connection also opens the TCP connection, so no extra pairing is needed. The connection is authenticated with the same certificates; the server certificate must match the one seen on the live input session.
- **Relaying.** A computer in the middle streams the files straight through and does not write them to its disk.
- **Size.** Files are streamed in chunks, so their size does not affect memory use. Transfers run on their own threads, so input stays responsive during a large copy.
- **Received files.** The last two downloads stay in the cache until a restart, so pasting the same files again works without a second download. Pasting in Finder on macOS leaves nothing in the cache and downloads again the next time.
- **Availability.** The source computer must still be connected and still hold the copied files when you paste.

## Which computers can take part

macOS and Windows have file transfer, in every combination. A peer announces this when it connects. Linux does not take part in file offers or drags, and neither does a Windows computer running a version from before this feature. Keyboard, mouse and text clipboard work as usual with them.

For such a peer, the settings window greys out **Send files** and **Receive files** and says "This peer doesn't support file transfer yet", or "This device doesn't support file transfer yet" when this computer is the one that cannot. The values of the switches are not changed.

If you drag files towards a peer that cannot take them, you get a notification (a macOS notification, or a tray balloon on Windows). If a peer announces a file copy to a computer that cannot take files, a note appears in the settings window.

## Drag files across the screen edge

Copying and dragging files on Windows is new. The transfer itself has been tested between a Mac and a Windows computer, but copying, dragging and pasting have not yet been run from start to finish on a real Windows desktop. Expect rough edges, and please [report what you find](https://github.com/xanto-ai/roamkey/issues).

On Windows, select files or folders in File Explorer or on the desktop, hold the left button and cross the configured screen edge. A small icon with the name and count follows the pointer on the other computer. Let go over a File Explorer window or the desktop and the files are copied there. Press Esc before letting go to cancel. The source files stay where they are, and the clipboard is not touched.

On a Mac, dragging works the same way. Let go over a Finder window, a folder icon or the desktop and carry on. Clicking, typing, scrolling, switching apps or closing the window does not matter: the files appear there once they are complete. A name that already exists gets a number. A Finder window that does not show a real folder, such as Recents, search results or a tag, cannot take a drop: the files then stay in the receive folder (`~/Library/Caches/RoamKey/drops/`) for a day.

![Files are dropped into a folder, the work goes on somewhere else, and the files appear in the folder once they are complete](/media/files-background.webp)

Dragging works in both directions, between Windows and macOS and between two Windows computers.

![Between two Macs: a file is dragged from a folder across the edge of the screen and dropped into a folder on the other computer; the original stays where it is](/media/drag-file.webp)

## Drop into a program window

Dropping into a program window, such as a browser upload area or a chat window, is **experimental**, on macOS and on Windows. The program needs the complete files, so RoamKey hands them over once they have all arrived. A new click, key press or scroll before that cancels the hand-over. On Windows, a different window in front or a pointer that has moved away by more than a few pixels cancels it as well, so keep the window and the pointer where you let go. On macOS the pointer may be moved away after letting go, but the place where you let go must stay visible: if another window covers it by the time the files have arrived, the hand-over is cancelled too.

After a cancelled hand-over the files are kept for a day. On macOS they are in `~/Library/Caches/RoamKey/drops/`, and the transfer window offers to show them in Finder. On Windows they are in `%LOCALAPPDATA%\RoamKey\Cache\drops\` and shown in File Explorer. On Windows, the same happens when you let go over the taskbar or another place that cannot take files. Programs running as administrator cannot be dropped into either.

## File names and links on Windows

- **File names.** Names that Windows does not allow are changed on arrival: forbidden characters become `_`, reserved names such as `CON` get a `_`, trailing spaces and dots are removed, and names that are too long are shortened. A name that already exists gets a number (`report (1).txt`). A notice lists what was renamed. If the final path would be longer than 259 characters, the transfer fails and says so.
- **Symbolic links** and junctions are not transferred. A dragged folder that contains a link is not transferred at all, and a notice says why. When pasting, the links are left out and the rest arrives with a notice.

## Limits on Windows

- **Notices need the window or the tray icon.** Windows notices are tray balloons shown by the RoamKey app. With only the background service running (`roamkey daemon`) they are not shown; the log only says that a notice was not shown, without its text.
- **Controlled folder access.** If *Controlled folder access* in Windows Security is turned on (it is off by default), Windows may block RoamKey from writing to the Desktop or Documents and show its own prompt. This has not been tested.
- **File Explorer tabs and special places.** Dropping into a File Explorer window with tabs (Windows 11) works only when RoamKey can tell which tab is under the pointer. If it cannot, or if the window shows Home, This PC, a library, the Recycle Bin, search results or the inside of a zip, the files go to the receive folder (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) and are shown in File Explorer. Let go over a subfolder icon and the files go into the folder the window is showing, not into the subfolder. Icons dropped on the desktop are placed by Windows, not at the pointer.
- **Large drops** show the "receiving" notice once 50 MB have arrived, without the total size.

## Limits on every system

- **Not next to the host.** Dragging files from a controlled computer that is not next to the host towards the host is not supported, because the pointer would have to pass another controlled computer. Copy and paste instead. Two more limits of dragging are in [Arrange your computers](/docs/arranging-computers/#limits).
- **Slow first data.** A transfer that receives nothing for 30 seconds is treated as a lost connection; this also applies between Macs. The first data of a transfer may take up to 2 minutes, to leave time for the system to ask for access. Files that exist only in the cloud (OneDrive, iCloud) and take longer than that to be downloaded by the system may be reported as a lost connection.
- **Text.** The limits of clipboard text are in [How clipboard sync works](/docs/clipboard-sync/#limits).
