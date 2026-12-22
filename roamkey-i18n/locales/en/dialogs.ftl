# English: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.
# See main.ftl for how to write messages and comments.

## Permission guide (macOS only)

# Title of the permission guide window.
perm-title = Set Up RoamKey

# Name of a macOS permission, in the list of the guide. Must match the name in the system
# settings of the same language.
perm-accessibility-title = Accessibility

# Line under perm-accessibility-title.
perm-accessibility-hint = Lets RoamKey move the pointer and type on this Mac while you control it from another computer.

# Button next to a permission: opens the system settings for it. Mentioned in
# perm-summary-waiting, which must use the same words.
# max-chars: 24
perm-open-settings = Open Settings

# Name of a macOS permission, in the list of the guide. Must match the name in the system
# settings of the same language, and the one in macos-usage-input-monitoring.
perm-input-monitoring-title = Input Monitoring

# Line under perm-input-monitoring-title. "Mac" is the computer you are using.
perm-input-monitoring-hint = Lets RoamKey follow this Mac's keyboard and mouse so they can move over to your other computers.

# Shown with the button perm-restart when only Accessibility is on. The word "Input Monitoring"
# is perm-input-monitoring-title.
perm-restart-explain = Accessibility is on, which is all RoamKey needs to work. Restart RoamKey to start using it; you can turn on Input Monitoring later.

# Button: restarts the app. Same words as perm-headline-restarting.
# max-chars: 30
perm-restart = Restart RoamKey

# Headline while permissions are missing. $n: number of permissions still missing, 1 or 2.
perm-headline-missing =
    { $n ->
        [one] RoamKey needs { $n } more permission
       *[other] RoamKey needs { $n } more permissions
    }

# Text under perm-headline-missing. "Open Settings" is the button perm-open-settings and must
# be translated the same.
perm-summary-waiting = macOS only lets you turn these on yourself. For each item that is not allowed yet, click Open Settings and switch RoamKey on.

# Small text at the bottom while permissions are missing.
perm-footer-waiting = This window updates by itself. When everything is allowed, RoamKey restarts on its own.

# Headline when the guide re-checks and finds everything allowed.
perm-headline-all-allowed = Everything is allowed

# Text under perm-headline-all-allowed.
perm-summary-checking = Checking again…

# Headline when every permission is allowed and the app is about to restart, or has to be
# reopened by hand.
perm-headline-all-set = All set

# Text under perm-headline-all-set: the app restarts by itself. "They" are the permissions.
perm-summary-relaunching = Every permission is allowed. RoamKey is restarting so they take effect…

# Headline when only Accessibility is on and the app is restarting. Same words as perm-restart.
perm-headline-restarting = Restarting RoamKey

# Text under perm-headline-restarting. "Accessibility" is perm-accessibility-title.
perm-summary-relaunching-ax = Accessibility is on. RoamKey is restarting so it takes effect…

# Text under perm-headline-all-set when the app cannot restart by itself.
perm-summary-reopen-all = Every permission is allowed. Quit RoamKey and open it again so they take effect.

# Small text at the bottom when the app cannot restart by itself.
perm-footer-cannot-restart = This copy of RoamKey can't restart itself.

# Headline when only Accessibility is on and the app cannot restart by itself.
perm-headline-almost-done = Almost done

# Text under perm-headline-almost-done. "Accessibility" is perm-accessibility-title.
perm-summary-reopen-ax = Accessibility is on. Quit RoamKey and open it again so it takes effect.

# Status of a permission that is on.
# max-chars: 16
perm-allowed = Allowed

# Status of a permission that is off.
# max-chars: 16
perm-not-allowed = Not allowed

## Lock recovery window (macOS only)

# Button: closes the window. Not a way to unlock the Mac.
# max-chars: 20
lock-hide = Hide

# Tooltip of lock-hide. The Mac is the computer that is being controlled. The apostrophe is a
# typographic one.
lock-hide-tooltip = Hide this guidance; it does not change the Mac’s lock state

# Title of the window and headline when the Mac is locked.
lock-locked-title = Mac is locked

# Instructions while the Mac is locked. Safety-critical: the password is typed only on the keyboard
# attached to the Mac itself, never in RoamKey. Keep "Shift" and "Return" as the names of the keys
# on a Mac keyboard in your language.
lock-locked-instructions = RoamKey paused forwarding and returned the keyboard to the Mac. Use the keyboard physically attached to the Mac: press Shift once to wake it without entering a character, then wait. If this window still says locked, type your Mac password and press Return.

# Reassurance under lock-locked-instructions.
lock-locked-assurance = Nothing is entered here. RoamKey never reads, stores, or sends your password.

# Status line while the Mac is locked.
lock-locked-status = Waiting for confirmed unlock…

# Title of the window and headline when the state of the Mac is not known.
lock-unavailable-title = Mac status unavailable

# Instructions when the state of the Mac is not known. Safety-critical: the user must NOT type
# the password now. "Touch ID" and "Apple Watch" are product names. The apostrophe is a
# typographic one.
lock-unavailable-instructions = RoamKey can no longer confirm the Mac’s lock state. Do not type your password while this message is shown. Switch the monitor to the Mac, use Touch ID or Apple Watch, or use your hardware input switch.

# Reassurance under lock-unavailable-instructions.
lock-unavailable-assurance = RoamKey will never ask for or transmit your Mac password.

# Status line when the state of the Mac is not known.
lock-unavailable-status = Waiting for the Mac to reconnect…

# Title of the window and headline when the Mac is unlocked.
lock-unlocked-title = Mac is unlocked

# Instructions when the Mac is unlocked. The "screen edge" is the edge of the screen where the
# pointer leaves this computer for the Mac.
lock-unlocked-instructions = Move the pointer across the configured screen edge to start a new forwarding session.

# Line under lock-unlocked-instructions.
lock-unlocked-assurance = The previous capture was not resumed automatically.

# Status line when the Mac is unlocked.
lock-unlocked-status = Confirmed unlocked

# Small text at the bottom: which computer reported the state. $addr: network address of that
# computer, for example 192.0.2.7:4242.
lock-peer-source = Authenticated status from { $addr }

## Windows for adding and confirming a computer

# Title of the window that asks whether to allow an unknown computer to connect.
authorize-title = Unauthorized Device

# Question in that window. The button is settings-authorize.
authorize-explain = An unauthorized Device is trying to connect. Do you want to authorize this Device?

# Label above the fingerprint, in the windows for adding and for authorizing a computer.
# "SHA-256" is the name of the algorithm: keep it.
fingerprint-sha256 = SHA-256 Fingerprint

# Title of the window for adding a computer by its fingerprint.
fingerprint-title = Add Certificate Fingerprint

# First line of the window for adding a computer by its fingerprint.
fingerprint-explain = The certificate fingerprint uniquely identifies a computer.

# Second line of the window for adding a computer. The word in backticks is the title of a group
# in the settings window: it is settings-general-title and must be translated the same. Keep the
# backticks.
fingerprint-where = You can find it under the `General` section of the device you want to connect.

# Label above the field where the user names the computer.
fingerprint-description = Description

# Button: adds the computer.
# max-chars: 20
fingerprint-confirm = Confirm

## Clipboard privacy window

# Line under settings-suppressed-apps in the window that lists apps whose clipboard is never
# shared. "Peers" are the other computers.
privacy-suppressed-hint = When the frontmost app on this device matches an entry below, its clipboard contents will not be broadcast to peers.

# Shown in place of the list while it is empty.
privacy-empty = No apps suppressed yet — add one below.

# Title of the group where an app is added to the list.
privacy-add-title = Add an App

# Button: adds the chosen app to the list.
# max-chars: 36
privacy-add-button = Add to Suppression List

# Title of the drop-down that lists the apps that are running now.
privacy-app-picker-title = App

# Line under privacy-add-title.
privacy-pick-hint = Pick a running app to suppress.

# Tooltip of the button that removes an app from the list.
privacy-remove-tooltip = Remove from suppression list
