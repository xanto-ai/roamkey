# English: system notifications sent by the background service.
# See main.ftl for how to write messages and comments.
#
# The title of every notification is "RoamKey". The text is plain and is cut off at the end
# when it is too long, so keep to the length limits and say what went wrong.
#
# Many messages say which files they are about and branch on $count:
#   [0]       Not known which files, or how many: "the files". No number in the text.
#   [1]       One file or folder; $what is its name, up to 40 characters.
#   *[other]  Several files and folders. English calls them "items"; $count is how many.
# Keep [0] and [1] first and exactly as they are, then add the plural categories of your
# language for the other numbers. Use $what only in the [1] branch, in the quotation marks
# of your language; it has none of its own.
#
# $name is the name of another computer. Where it may be unknown, there is a second message
# with the same key plus "-no-name", which the code uses instead when the name is empty.
# Write that one as a natural sentence of its own, without quotation marks.

## While files arrive

# Files that were dragged here have been arriving for a while; there is more to come. $count,
# $what: the files, see the top; $name: the computer they come from.
# max-chars: 150
notify-receiving =
    { $count ->
        [0] Receiving the files from “{ $name }”…
        [1] Receiving “{ $what }” from “{ $name }”…
       *[other] Receiving { $count } items from “{ $name }”…
    }

# Same as notify-receiving, when the name of that computer is not known.
# max-chars: 150
notify-receiving-no-name =
    { $count ->
        [0] Receiving the files from another computer…
        [1] Receiving “{ $what }” from another computer…
       *[other] Receiving { $count } items from another computer…
    }

# Copied files are being fetched because the user pasted them; a large transfer that has just
# started. $count, $what: the files, see the top; $name: the computer they come from; $size:
# their total size, like "1.5 GB".
# max-chars: 150
notify-receiving-sized =
    { $count ->
        [0] Receiving the files from “{ $name }” ({ $size })…
        [1] Receiving “{ $what }” from “{ $name }” ({ $size })…
       *[other] Receiving { $count } items from “{ $name }” ({ $size })…
    }

# Same as notify-receiving-sized, when the name of that computer is not known.
# max-chars: 150
notify-receiving-sized-no-name =
    { $count ->
        [0] Receiving the files from another computer ({ $size })…
        [1] Receiving “{ $what }” from another computer ({ $size })…
       *[other] Receiving { $count } items from another computer ({ $size })…
    }

# Copied files have arrived, but too late to paste them by themselves. "Paste" is the keyboard
# shortcut. $count, $what: the files, see the top.
# max-chars: 190
notify-paste-ready =
    { $count ->
        [0] The files are ready. Press paste again to paste them
        [1] “{ $what }” is ready. Press paste again to paste it
       *[other] { $count } items are ready. Press paste again to paste them
    }

## Files that did not arrive

# $count, $what: the files, see the top; $name: the computer they come from.
# max-chars: 150
notify-failed-connection-lost =
    { $count ->
        [0] Did not receive the files: the connection to “{ $name }” was lost
        [1] Did not receive “{ $what }”: the connection to “{ $name }” was lost
       *[other] Did not receive { $count } items: the connection to “{ $name }” was lost
    }

# Same as notify-failed-connection-lost, when the name of that computer is not known.
# max-chars: 150
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Did not receive the files: the connection to another computer was lost
        [1] Did not receive “{ $what }”: the connection to another computer was lost
       *[other] Did not receive { $count } items: the connection to another computer was lost
    }

# "This computer" is the one showing the notification: its disk is full. $count, $what: the
# files, see the top.
# max-chars: 190
notify-failed-no-space =
    { $count ->
        [0] Did not receive the files: this computer is out of space
        [1] Did not receive “{ $what }”: this computer is out of space
       *[other] Did not receive { $count } items: this computer is out of space
    }

# Files were dropped into a folder the user may not change.
# max-chars: 200
notify-failed-not-writable = Can't drop into this folder: no permission to write there

# The full path of a file would be longer than the system allows. $count, $what: the files, see
# the top.
# max-chars: 190
notify-failed-path-too-long =
    { $count ->
        [0] Did not receive the files: the destination path is too long
        [1] Did not receive “{ $what }”: the destination path is too long
       *[other] Did not receive { $count } items: the destination path is too long
    }

# Dragged files contain symbolic links, or are links themselves; nothing was transferred.
# Copying and pasting them works. $count, $what: the files, see the top.
# max-chars: 190
notify-failed-contains-link =
    { $count ->
        [0] Did not transfer the files: they contain symbolic links, which dragging can't carry. Use copy and paste instead
        [1] Did not transfer “{ $what }”: it contains symbolic links, which dragging can't carry. Use copy and paste instead
       *[other] Did not transfer { $count } items: they contain symbolic links, which dragging can't carry. Use copy and paste instead
    }

# The user dragged files from another computer back to this one and lost them on the way.
# $count, $what: the files, see the top; so far always [0].
# max-chars: 190
notify-failed-return-lost =
    { $count ->
        [0] Did not receive the files dragged back to this computer. Drag again, or use copy and paste
        [1] Did not receive “{ $what }” dragged back to this computer. Drag again, or use copy and paste
       *[other] Did not receive { $count } items dragged back to this computer. Drag again, or use copy and paste
    }

# The user dragged files of this computer to another one and dropped them there. "Sending
# files" is a switch in the settings of the connection. $count, $what: the
# files, see the top; $name: the other computer.
# max-chars: 150
notify-failed-not-sent =
    { $count ->
        [0] Did not send the files to “{ $name }”: that computer is not connected, or sending files to it is turned off
        [1] Did not send “{ $what }” to “{ $name }”: that computer is not connected, or sending files to it is turned off
       *[other] Did not send { $count } items to “{ $name }”: that computer is not connected, or sending files to it is turned off
    }

# Same as notify-failed-not-sent, when the name of that computer is not known.
# max-chars: 150
notify-failed-not-sent-no-name =
    { $count ->
        [0] Did not send the files to another computer: that computer is not connected, or sending files to it is turned off
        [1] Did not send “{ $what }” to another computer: that computer is not connected, or sending files to it is turned off
       *[other] Did not send { $count } items to another computer: that computer is not connected, or sending files to it is turned off
    }

# Shown on the computer the files come from, when a file cannot be read, or was changed by the
# user or a program while it was being sent. $count, $what: the files, see the top.
# max-chars: 190
notify-send-failed =
    { $count ->
        [0] Did not send the files: a file could not be read, or it changed while being sent
        [1] Did not send “{ $what }”: a file could not be read, or it changed while being sent
       *[other] Did not send { $count } items: a file could not be read, or it changed while being sent
    }

# Any other problem. $count, $what: the files, see the top.
# max-chars: 190
notify-failed-other =
    { $count ->
        [0] Did not receive the files: see the RoamKey log for details
        [1] Did not receive “{ $what }”: see the RoamKey log for details
       *[other] Did not receive { $count } items: see the RoamKey log for details
    }

## Files dropped on an app that did not take them; they are kept

# Files were dropped on something that does not take files. The "receive folder" is the folder
# of RoamKey for files that arrive; it opens by itself.
# max-chars: 200
notify-failed-cannot-drop = Files can't be dropped here. The files were saved to the receive folder

# The files arrived, but the user had moved the cursor away before that. The "receive folder"
# is the folder of RoamKey for files that arrive; it opens by itself.
# max-chars: 200
notify-failed-moved-away = The cursor left the drop position, so nothing was put into the app. The files were saved to the receive folder

# The user did something else before the files had arrived. The "receive folder" is the folder
# of RoamKey for files that arrive; it opens by itself.
# max-chars: 200
notify-failed-input-changed = A click, key press or window change happened during the transfer, so nothing was put into the app. The files were saved to the receive folder

# The app may or may not have taken the files; the user should look there first. The "receive
# folder" is the folder of RoamKey for files that arrive; it opens by itself.
# max-chars: 200
notify-failed-not-accepted = The app did not confirm receiving the files. They were saved to the receive folder. Check the app, then drag them in again if needed

# Windows only: files were dropped on a program that was started with "Run as administrator".
# The "receive folder" is the folder of RoamKey for files that arrive; it opens by itself.
# max-chars: 200
notify-failed-elevated = This window runs as administrator and can't take a drop. The files were saved to the receive folder

# The folder where the files were to be put, in the Finder, no longer exists when they have
# arrived. The "receive folder" is the folder of RoamKey for files that arrive; the button
# notify-window-reveal shows the files there.
# max-chars: 200
notify-failed-folder-gone = The original folder no longer exists, so nothing was put into it. The files were saved to the receive folder

# The files arrived, but could not be put into the folder in the Finder where they were
# dropped or pasted (no permission, or the disk refused). The "receive folder" is the folder
# of RoamKey for files that arrive; the button notify-window-reveal shows the files there.
# max-chars: 200
notify-failed-not-placed = The files could not be put into the original folder. They were saved to the receive folder

# Like notify-failed-not-placed, because the disk of that folder is full. It may be another
# disk than the one of the receive folder.
# max-chars: 200
notify-failed-no-room = There is not enough space on the disk of that folder, so the files could not be put into it. They were saved to the receive folder

## The transfer window (macOS)

# A small window in the corner of the screen shows files that are arriving. Detail line
# of a row, under its title, while the other computer has not started sending yet. The text
# may take two lines.
# max-chars: 60
notify-window-waiting = Waiting for the other computer to send…

# Detail line of a row while files arrive and the total size is not known. $done: the size
# received so far, already formatted, like "120 MB".
# max-chars: 40
notify-window-received = Received { $done }

# Same as notify-window-received, when the total size is known. $done, $total: sizes, already
# formatted, like "120 MB" and "707 MB".
# max-chars: 50
notify-window-received-of = Received { $done } of { $total }

# Detail line of a row, under its title, while the arrived files are being moved into their
# folder. $folder: name of that folder, in the Finder.
# max-chars: 60
notify-window-placing = Putting into “{ $folder }”…

# Title of a row when the files have been put into a folder of the Finder. $count, $what: the
# files, see the top; $folder: name of the folder.
# max-chars: 100
notify-window-done-folder =
    { $count ->
        [0] The files were put into “{ $folder }”
        [1] “{ $what }” was put into “{ $folder }”
       *[other] { $count } items were put into “{ $folder }”
    }

# Title of a row when the files have been handed to the app they were dropped on.
# $count, $what: the files, see the top.
# max-chars: 100
notify-window-done-app =
    { $count ->
        [0] The files were put into the app
        [1] “{ $what }” was put into the app
       *[other] { $count } items were put into the app
    }

# Title of a row when files that the user pasted have arrived and the paste keys were pressed for
# the user. $count, $what: the files, see the top.
# max-chars: 100
notify-window-pasted =
    { $count ->
        [0] The files were received and pasted
        [1] “{ $what }” was received and pasted
       *[other] { $count } items were received and pasted
    }

# Title of a row when the user cancelled receiving. $count, $what: the files, see the top.
# max-chars: 80
notify-window-cancelled =
    { $count ->
        [0] Cancelled receiving the files
        [1] Cancelled receiving “{ $what }”
       *[other] Cancelled receiving { $count } items
    }

# Button in a row of that window; stops the transfer.
# max-chars: 14
notify-window-cancel = Cancel

# Button in a row of that window; opens the folder with the files in the Finder. Use the
# official wording of the Finder in the system of your language ("Show in Finder" or
# "Reveal in Finder").
# max-chars: 26
notify-window-reveal = Show in Finder

# Button in a row of that window; removes the row.
# max-chars: 14
notify-window-close = Close

## Links that were left out

# Files copied on another computer were pasted on this Windows computer, and all of them were
# symbolic links. $count: number of links.
# max-chars: 200
notify-links-skipped =
    { $count ->
        [one] { $count } link was not transferred (symbolic links can't be sent to Windows)
       *[other] { $count } links were not transferred (symbolic links can't be sent to Windows)
    }

# Same as notify-links-skipped, but there were other files too, and they arrived. $count:
# number of links.
# max-chars: 200
notify-links-skipped-rest =
    { $count ->
        [one] { $count } link was not transferred (symbolic links can't be sent to Windows); the other files were received
       *[other] { $count } links were not transferred (symbolic links can't be sent to Windows); the other files were received
    }

# Files copied on this Windows computer were pasted on another computer, and all of them were
# links. "Junctions" are links to folders in Windows. $count: number of links.
# max-chars: 200
notify-links-not-sent =
    { $count ->
        [one] { $count } link was not sent (symbolic links and junctions can't be sent to other computers)
       *[other] { $count } links were not sent (symbolic links and junctions can't be sent to other computers)
    }

# Same as notify-links-not-sent, but there were other files too, and they were sent. $count:
# number of links.
# max-chars: 200
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } link was not sent (symbolic links and junctions can't be sent to other computers); the other files were sent
       *[other] { $count } links were not sent (symbolic links and junctions can't be sent to other computers); the other files were sent
    }

## Files that were renamed

# First line of a notification that lists files which got another name because this system
# does not allow the original one. Lines like notify-renamed-item follow. $count: number of
# files. The limits of these messages make sure that at least one file can be listed.
# max-chars: 59
notify-renamed-head =
    { $count ->
        [one] { $count } name can't be used on this computer and was renamed:
       *[other] { $count } names can't be used on this computer and were renamed:
    }

# One line of that notification. $from: the original name; $to: the new name. In a
# right-to-left language the arrow has to point the other way: ←
# max-chars: 20
notify-renamed-item = { $from } → { $to }

# Last line of that notification, when not all files fit. $count: number of files that are
# not listed. "Log" is the log file.
# plural: count
# max-chars: 51
notify-renamed-more = and { $count } more; see the RoamKey log for the full list

# Short form of notify-renamed-more, used when there is no room for the long one.
# $count: number of files that are not listed.
# plural: count
# max-chars: 20
notify-renamed-more-short = and { $count } more

## Long text

# Text was copied on this computer that is longer than the limit, so it is not sent to the
# others. $size: size of the copied text, like "120 MB"; $limit: the largest size that is
# sent, like "100 MB".
# max-chars: 150
notify-text-too-long = This text is too long to copy to your other computers ({ $size }, the limit is { $limit }). Save it as a file and copy the file instead.

# Text was copied on this computer, but another computer runs a RoamKey version too old to
# receive long text. Short text still reaches it. $name is that computer; it is never empty,
# see notify-text-peer-outdated-no-name.
# max-chars: 150
notify-text-peer-outdated = “{ $name }” needs a newer version of RoamKey to receive long text. Short text keeps working.

# Same as notify-text-peer-outdated, when the name of that computer is not known.
# max-chars: 150
notify-text-peer-outdated-no-name = The other computer needs a newer version of RoamKey to receive long text. Short text keeps working.

# Long text copied on another computer did not arrive here (connection lost or the text was
# damaged). $name is the computer where it was copied; it is never empty, see
# notify-text-failed-no-name.
# max-chars: 150
notify-text-failed = The long text copied on “{ $name }” didn't arrive. Copy it again.

# Same as notify-text-failed, when the name of that computer is not known.
# max-chars: 150
notify-text-failed-no-name = The long text copied on another computer didn't arrive. Copy it again.

# Long text copied on another computer has been arriving for a while; there is more to come.
# $name: the computer where it was copied, never empty, see notify-text-receiving-no-name;
# $size: size of the text, like "20 MB".
# max-chars: 150
notify-text-receiving = Receiving long text from “{ $name }” ({ $size })…

# Same as notify-text-receiving, when the name of that computer is not known. $size: see above.
# max-chars: 150
notify-text-receiving-no-name = Receiving long text from another computer ({ $size })…

# The long text announced by notify-text-receiving has arrived and is on the clipboard now.
# max-chars: 150
notify-text-ready = The long text has arrived. You can paste it now.

## Other

# System notification, and message shown for a few seconds in the settings window: files were
# copied or dragged to a computer that cannot receive them. $name is that computer; it is
# never empty, see notify-peer-unsupported-no-name.
# max-chars: 150
notify-peer-unsupported = “{ $name }” doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working.

# Same as notify-peer-unsupported, when the name of that computer is not known.
# max-chars: 150
notify-peer-unsupported-no-name = The other computer doesn't support file transfer yet. Keyboard, mouse and text clipboard keep working.

# Label next to the cursor while something is dragged from another computer and its name is
# not known. It takes the place of a file name, so use one or two words.
# max-chars: 20
notify-unnamed-files = File

## Keys not delivered

# Shown when the connection to another computer broke while the user was typing, and
# some key presses could not be delivered before control came back to this computer. They are
# not typed afterwards. $count: how many key presses, at least 1; $name: the computer they were
# meant for, never empty, see notify-keys-undelivered-no-name. The text never says which keys.
# max-chars: 150
notify-keys-undelivered =
    { $count ->
        [one] { $count } key press didn't reach “{ $name }”. Check what you typed there.
       *[other] { $count } key presses didn't reach “{ $name }”. Check what you typed there.
    }

# Same as notify-keys-undelivered, when the name of that computer is not known.
# max-chars: 150
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } key press didn't reach the other computer. Check what you typed there.
       *[other] { $count } key presses didn't reach the other computer. Check what you typed there.
    }
