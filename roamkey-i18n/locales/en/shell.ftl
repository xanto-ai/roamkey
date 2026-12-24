# English: tray, menu bar, application menu, short messages and macOS permission texts.
# See main.ftl for how to write messages and comments.

## Tray and menu bar

# Menu of the tray icon (Windows, Linux) or menu bar icon (macOS): shows the main window; on
# Windows and Linux it hides the window if it is already open.
# max-chars: 32
tray-open = Open RoamKey

# Menu of the tray icon or menu bar icon: quits the app, which also stops sharing the mouse
# and keyboard.
# max-chars: 32
tray-quit = Quit RoamKey

## Application menu, macOS only

# Title of the "File" menu in the macOS menu bar. Use the name other Mac apps have in your
# language. The underscore marks a shortcut letter and is not shown; it can be left out.
menu-file = _File

# Item of menu-file: closes the front window. The app keeps running.
menu-close-window = Close Window

# Item of menu-file: quits the app.
menu-quit = Quit

## Short messages, shown for a few seconds at the bottom of the window

# Another computer has connected to this one. $addr: its IP address and port.
toast-device-connected = Device connected: { $addr }

# The pointer of another computer has moved onto this one. $addr: IP address and port of that
# computer; $pos: the side it is on, one of toast-position-left, -right, -top and -bottom.
toast-device-entered = Device entered: { $addr } ({ $pos })

# Another computer has disconnected from this one. $addr: its IP address and port.
toast-device-disconnected = { $addr } disconnected

# Side of this computer's screen, in parentheses in toast-device-entered. Left and right are
# the real directions, also in right-to-left languages.
toast-position-left = left

# Like toast-position-left.
toast-position-right = right

# Like toast-position-left: above this computer's screen.
toast-position-top = top

# Like toast-position-left: below this computer's screen.
toast-position-bottom = bottom

## macOS permission texts

# macOS permission prompt for Input Monitoring. Not shown by the app itself: the text is
# copied into build-aux/macos/<language>.lproj/InfoPlist.strings, and the system picks it by
# the system language. The two must match exactly (check K13).
macos-usage-input-monitoring = RoamKey needs Input Monitoring access to capture keyboard and mouse input and forward it to remote machines on your network.

# macOS permission prompt for Apple Events. Same rules as above.
macos-usage-apple-events = RoamKey asks Finder which folder is open, so it can put the files you paste into it. It also needs to know which app you are using.

# macOS permission prompt for the local network, shown the first time the app runs.
# Same rules as above.
macos-usage-local-network = RoamKey finds and connects to your other computers on the local network. Without this access it can't find any of them.
