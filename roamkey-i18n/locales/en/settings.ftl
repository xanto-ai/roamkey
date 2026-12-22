# English: settings window, release shortcut and language setting.
# See main.ftl for how to write messages and comments.

# Settings window, message shown for a few seconds when the language the user picked could
# not be saved; the interface goes back to the previous language.
# max-chars: 60
language-save-failed = Couldn't save the language setting

# Settings window, "General" group: title of the list for choosing the language of the
# interface.
language-title = Language

# Settings window, first entry of the language list: use the language of the operating
# system. The other entries are the names of the languages in their own language.
# max-chars: 40
language-follow-system = Same as System

## Settings window, warnings at the top

# Title of the group of warnings shown while this computer cannot read or produce keyboard
# and mouse input. "Capture" is reading the input of this computer to send it to others;
# "emulation" is producing the input received from others.
settings-capture-status-title = Capture / Emulation Status

# Warning: this computer cannot read its keyboard and mouse.
settings-capture-disabled-title = Input Capture Disabled

# Line under settings-capture-disabled-title.
settings-capture-disabled-hint = Required for outgoing and incoming connections.

# Warning: this computer cannot produce the input received from others.
settings-emulation-disabled-title = Input Emulation Disabled

# Line under settings-emulation-disabled-title.
settings-emulation-disabled-hint = Required for incoming connections.

# Button next to the two warnings above: try to turn the function on again.
# max-chars: 20
settings-reenable = Reenable

# macOS only. Warning: the permission was given, but the app must be started again.
settings-relaunch-required-title = Relaunch Required

# macOS only. Line under settings-relaunch-required-title. "Accessibility" is the name of a
# permission in the macOS system settings; use the name macOS has in your language.
settings-relaunch-required-hint = Accessibility granted — restart to activate capture and emulation.

# macOS only. Button next to settings-relaunch-required-title: quit the app and open it again.
# max-chars: 20
settings-relaunch = Relaunch

# macOS only. Line under settings-capture-disabled-title when the permission is missing.
# "Accessibility" is the macOS permission, see settings-relaunch-required-hint.
settings-grant-hint = Grant accessibility permission to enable.

# macOS only. Button next to settings-grant-hint: opens the macOS system settings, where the
# permission is given.
# max-chars: 20
settings-grant = Grant

# macOS only. Message shown for a few seconds after pressing settings-relaunch when the app
# cannot restart by itself.
settings-relaunch-manually = Quit RoamKey and open it again.

## Settings window, "General" group

# Title of the group.
settings-general-title = General

# Title of the row with the name of this computer on the network and the network port.
settings-hostname-port-title = Hostname & Port

# Shown in place of the name of this computer when the system does not tell it.
settings-hostname-unknown = Could not determine hostname

# Title of the row with the fingerprint (a long hexadecimal code) that identifies this
# computer to others.
settings-fingerprint-title = Certificate Fingerprint

# Title of a switch.
settings-launch-at-login = Launch at login

# Line under settings-launch-at-login.
settings-launch-at-login-hint = Start RoamKey in the background when you sign in

# Message shown for a few seconds when the port the user entered could not be used.
# $detail: the reason given by the operating system, in English.
settings-port-failed = The port wasn't changed: { $detail }

## Settings window, "Outgoing Auto-Release" group
##
## While this computer controls another one, the pointer comes back when it is pushed against
## the edge of the other screen for a while.

# Title of the group.
settings-auto-release-title = Outgoing Auto-Release

# Text under settings-auto-release-title. "Peer" is the computer being controlled, "release"
# is giving the pointer back to this computer, and "cursor-release keybind" is the shortcut
# of the group shortcut-title.
settings-auto-release-hint = Fallback release when the peer can't tell us the cursor reached its edge — typically because the peer's screen is locked. No effect on peers that release themselves; the cursor-release keybind still works either way.

# Title of the slider that sets how far the pointer has to be pushed.
settings-release-threshold-title = Release Threshold

# Line under settings-release-threshold-title. "Wall-press" is pushing on against the screen
# edge; "entry edge" is the edge at which the pointer entered the other screen.
settings-release-threshold-hint = Pixels of wall-press past the entry edge before auto-release fires.

# Value of the slider when it is at 0: never release automatically.
# max-chars: 20
settings-threshold-disabled = Disabled

# Value of the slider. $n: number of pixels, 1 to 500.
# max-chars: 20
settings-threshold-px = { $n } px

# Mark below the left end of the slider, next to the marks 50, 100, 200 and 500; same meaning
# as settings-threshold-disabled.
# max-chars: 10
settings-threshold-off = off

## Settings window, "Outgoing Connections" group

# Title of the group: computers that this one controls.
settings-outgoing-title = Outgoing Connections

# Button next to settings-outgoing-title: add a computer.
# max-chars: 20
settings-add = Add

# Shown in place of the list while it is empty.
settings-no-connections-title = No Connections

# Line under settings-no-connections-title. "Client" is a computer to control; "the + button"
# is settings-add, which has a plus sign as its icon.
settings-no-connections-hint = Add a new client via the + button.

## Settings window, "Incoming Connections" group

# Title of the group: computers that may control this one.
settings-incoming-title = Incoming Connections

# Button next to settings-incoming-title, and in the window asking about an unknown computer:
# allow a computer to control this one.
# max-chars: 20
settings-authorize = Authorize

# Shown in place of the list while it is empty.
settings-no-devices-title = No Devices Registered

# Line under settings-no-devices-title. The word in quotes is the button settings-authorize
# and must be translated the same.
settings-no-devices-hint = Authorize a new device via the "Authorize" button.

## Settings window, "Network Discovery" group

# Title of the group.
settings-discovery-title = Network Discovery

# Text under settings-discovery-title. "Peers" are other computers with RoamKey;
# "multi-homed hosts" are computers with several network connections, not the RoamKey host.
settings-discovery-hint = Advertise (and consume) Bonjour records so peers can pick the OS-preferred interface on multi-homed hosts. Turn off on networks where mDNS multicast is firewalled.

# Title of a switch.
settings-mdns-title = mDNS Discovery

# Line under settings-mdns-title. "_roamkey._udp.local." is a technical name: keep it.
settings-mdns-hint = Use _roamkey._udp.local. for service order hints.

## Settings window, "Clipboard Privacy" group

# Title of the group, and of the window that opens from it.
settings-clipboard-privacy-title = Clipboard Privacy

# Text under settings-clipboard-privacy-title. "Peers" are the other computers.
settings-clipboard-privacy-hint = Apps in this list never share their clipboard with peers — useful for password managers and other tools whose clipboard you don't want syncing.

# Title of the list of apps whose clipboard is never shared.
settings-suppressed-apps = Suppressed Apps

# Line under settings-suppressed-apps. $n: number of apps in the list, may be 0.
settings-apps-count =
    { $n ->
        [one] { $n } app
       *[other] { $n } apps
    }

# Button next to settings-suppressed-apps: opens the window for changing the list.
# max-chars: 20
settings-manage = Manage

## Settings window, "Release Shortcut" group

# Title of the group.
shortcut-title = Release Shortcut

# Text under shortcut-title. "Chord" is a combination of keys pressed together, "this host" is
# this computer, "peer" is another computer, and "the chip" is the button showing the keys.
shortcut-hint = Hold this chord to release the cursor back to this host while another peer has captured it. Click the chip and press a new combination to change it.

# Title of the row with the button that shows the keys.
shortcut-release-title = Release Mouse

# Line under shortcut-release-title. Ctrl, Shift, Alt and Super are names of keys.
shortcut-release-hint = Default: Ctrl + Shift + Alt + Super.

# Tooltip of the button that shows the keys. Escape is the name of a key.
shortcut-button-tooltip = Click and press a key combination to set the release chord. Escape cancels.

# On the button that shows the keys, while no shortcut is set.
# max-chars: 30
shortcut-click-to-set = Click to set

# On the same button after clicking it, while waiting for the new keys.
# max-chars: 30
shortcut-press = Press a shortcut…

## Settings window, "About" group

# Title of the group.
settings-about-title = About

# Title of the row with the version of the app.
settings-version-title = Version

# Value of that row. $version: version number, for example 0.17.1; $commit: hexadecimal code
# of the source code it was built from. "Build" is a noun here.
settings-version-value = { $version } · build { $commit }

# Tooltip of the button next to the version.
settings-copy-version-tooltip = Copy full version details

# Title of the row with the date on which the app was built from its source code.
settings-built-title = Built

# Title of the row with the web address of the source code.
settings-source-title = Source

## Messages shown for a few seconds in the settings window or the main window

# The other Mac, which could not be controlled while it was locked, was unlocked.
settings-mac-unlocked = Mac unlocked. Move across the configured screen edge to resume forwarding.

# Files were copied on a computer, but this one cannot receive them. $name: that computer.
settings-local-unsupported = { $name } copied files, but this device doesn't support file transfer yet.

# Same as settings-local-unsupported, when the name of that computer is not known.
settings-local-unsupported-no-name = Another computer copied files, but this device doesn't support file transfer yet.
