# English: new versions of RoamKey: the card in the main window, two rows in the settings,
# and system notifications. See main.ftl for how to write messages and comments.
#
# "Update" is replacing RoamKey with a newer version. The user clicks once on the host, and
# the host and the computers it is connected to are updated together.
# Do not talk about signatures, checksums or rollback: these texts are for everyone.

## Card in the main window: titles

# A new version can be installed. Also shown in the settings as the result of a check.
# $version: its number, for example 0.21.0.
# max-chars: 60
update-available = RoamKey { $version } is available

# This computer already has the newest version, but others in the group do not. Also shown in
# the settings as the result of a check.
# max-chars: 60
update-behind = Some computers have an older version

# While the computers download the new version. $version: its number.
# max-chars: 60
update-preparing = Getting RoamKey { $version } ready…

# Everything is downloaded, but files copied between the computers are still on their way.
# max-chars: 60
update-waiting-files = Waiting for files to arrive

# Preparing stopped: something went wrong on one other computer. $name: that computer.
update-blocked-one = “{ $name }” isn't ready

# Same as update-blocked-one, for the computer the text is shown on.
# max-chars: 60
update-blocked-here = This computer isn't ready

# Same as update-blocked-one, for several computers. $n: how many, 2 or more.
# plural: n
# max-chars: 60
update-blocked-some = { $n } computers aren't ready

# Countdown before the installation starts by itself. $n: seconds left, 0 to 10.
# max-chars: 60
update-countdown =
    { $n ->
        [one] Installing in { $n } second
       *[other] Installing in { $n } seconds
    }

# While the new version is installed. $version: its number.
# max-chars: 60
update-installing = Installing RoamKey { $version }…

# Result: every computer was updated. $version: the new version.
# max-chars: 60
update-done = Updated to RoamKey { $version }

# Result: updated, but on at least one computer the user has to do something, see
# update-needs-permission.
# max-chars: 60
update-one-more-step = Updated, with one step left

# Result: some computers were updated and some were not.
# max-chars: 60
update-not-all = Some computers weren't updated

# Result: no computer was updated.
# max-chars: 60
update-not-done = The update didn't work

## Card in the main window: explanations below the title

# Below update-available. $version: the version this computer has now.
update-this-has = This computer has { $version }

# Below update-behind. $version: the version this computer has.
update-this-is-new = This computer already has { $version }

# Below update-available, when there are several computers. $n: how many of them will be
# updated, 0 or more; $m: how many there are, 2 or more.
update-count = { $n } of { $m } computers will be updated

# On a computer that belongs to a host, below update-available: the update is started on the
# host. $name: the host.
update-on-host = Update it from the host “{ $name }”

# Below update-available, when the list has computers that RoamKey cannot update by itself.
# "Download Page" is the button update-page and must be translated the same.
update-by-hand = For computers you update by hand, get the installer from “Download Page”

# Below update-preparing, when only this computer is updated.
update-keep-working = You can keep working. It installs once it's ready

# Below update-preparing, when several computers are updated.
update-keep-working-all = You can keep working. Nothing is installed until every computer is ready

# Below update-waiting-files.
update-files-moving = The update goes on when all files have arrived

# Below update-blocked-one and the like.
update-nothing-installed = Nothing has been installed yet

# Below update-countdown and update-installing. RoamKey is the app.
update-will-reopen = RoamKey closes and opens again by itself; the keyboard and mouse pause for a moment

# On a computer that belongs to a host, while it is updated. $name: the host where the user
# started the update.
update-started-by = Started on the host “{ $name }”

# Below update-done, when several computers were updated. $n: how many, 2 or more.
# plural: n
update-all-done = All { $n } computers are up to date

## Card in the main window: list of computers

# In place of the name, for the computer the text is shown on.
# max-chars: 30
update-this-computer = This computer

# The update includes this computer.
update-plan-update = Will be updated

# The computer has the new version already.
update-plan-current = Up to date

# The computer is not reachable, so it is left out.
update-plan-offline = Offline, not updated this time

# The computer has a version from before RoamKey could update itself.
update-plan-too-old = This version is too old to update by itself; update it by hand

# The computer runs Linux, where RoamKey cannot install itself.
update-plan-platform = Update it by hand on this system; “Download Page” shows how

# A Mac where RoamKey was opened without installing it. "Applications" is the macOS folder;
# use the name macOS has in your language.
update-plan-disk-image = Move RoamKey to the Applications folder first, then open it from there

# The folder RoamKey is in cannot be changed.
update-plan-not-writable = RoamKey can't be replaced where it is; update it by hand

# RoamKey was not put there by the installer.
update-plan-not-installed = Not set up with the installer; update it by hand

# The host cannot start an update for others, for example because it runs Linux.
update-plan-there = Update it on that computer

# Taking part, but nothing has happened yet.
update-stage-idle = Waiting

# Downloading the new version. $n: percent, 0 to 100.
update-stage-downloading = Downloading, { $n }%

# The download is finished and being looked at.
update-stage-checking = Checking the download

# Ready to install.
update-stage-ready = Ready

# The new version is being put in place on this computer.
update-stage-installing = Installing

# The computer runs the new version.
update-stage-done = Updated

# The new version did not work and was removed.
update-rolled-back = Not updated; the old version is back

# Updated, but the system does not let RoamKey use the keyboard and mouse any more until the
# user allows it again. RoamKey shows a window that explains how.
update-needs-permission = Updated, but the keyboard and mouse don't work yet. On that computer, follow the steps shown to allow RoamKey again

# Same as update-needs-permission, for the computer the text is shown on.
update-needs-permission-here = Updated, but the keyboard and mouse don't work yet. Follow the steps shown to allow RoamKey again

## Why something did not work: in the list of computers, below the title of the card, or in the
## settings. These are about any computer, so do not write "this computer".

# Neither website could be reached.
update-error-no-info = No answer from GitHub, Gitee or roamkey.ai. Check the internet connection

# Shown when what came back is not from the makers of RoamKey or makes no sense.
update-error-bad-info = What came back about new versions can't be trusted, so it wasn't used. Try again later

# The version was taken back after it was published.
update-error-not-offered = This version was withdrawn and can't be installed any more

# The connection broke off or was too slow.
update-error-download = The download didn't finish. Check the internet connection

# The download is not the same as what was published.
update-error-corrupt = The downloaded file isn't the right one, so it wasn't installed

# The download was made by someone else.
update-error-publisher = The downloaded app isn't from the makers of RoamKey, so it wasn't installed

# The disk is full.
update-error-no-space = Not enough free space

# RoamKey is in a folder that this user must not change.
update-error-not-writable = No permission to replace RoamKey; update it by hand

# For example an old version of macOS or Windows.
update-error-system-too-old = The operating system is too old for this version

# Putting the new version in place did not work, and nothing was changed.
update-error-install = Couldn't install it; the old version is still in use

# The new version was installed but did not start.
update-error-did-not-start = The new version didn't open, so the old one is back

# The computer is taking part in an update started somewhere else.
update-error-busy = Busy with another update

# The update was cut off in the middle.
update-error-interrupted = RoamKey was closed or the computer was turned off halfway

# The connection to the computer was lost before the installation.
update-error-offline = The computer went offline

# After installing, the computer did not connect to the host again.
update-error-missing = Hasn't connected again since the update. Make sure it's on and RoamKey is open

# Any other problem.
update-error-other = Something unexpected went wrong. Try again

## Card in the main window: buttons

# Start the update, when one computer will be updated.
# max-chars: 20
update-start = Update

# Start the update, when several computers will be updated.
# max-chars: 24
update-start-all = Update All

# Do not show the card for this version again.
# max-chars: 32
update-skip = Skip This Version

# Show what is new in the version. The text itself is written by the makers of RoamKey.
# max-chars: 24
update-whats-new = What's New

# Show the whole card when there is only room for its title.
# max-chars: 24
update-details = Details

# Hide what update-whats-new or update-details showed.
# max-chars: 24
update-less = Show Less

# Open the web page with the installers. Mentioned in update-by-hand and update-plan-platform.
# max-chars: 28
update-page = Download Page

# After something went wrong: try again with the computers that failed.
# max-chars: 24
update-retry = Try Again

# Go on without the computers that are not ready.
# max-chars: 32
update-without-failed = Update the Others First

# Stop the update; every computer keeps its version.
# max-chars: 20
update-cancel = Cancel

# Close the result.
# max-chars: 20
update-dismiss = Got It

## Settings window, "About" group

# Title of a switch.
update-auto-title = Check for new versions automatically

# Line under update-auto-title. GitHub, Gitee and roamkey.ai are websites.
update-auto-hint = Visits GitHub, Gitee and roamkey.ai once a day. Nothing about you is sent.

# Title of the row with the result of the last check and the button update-check-button.
update-check-title = New Version

# Button: look for a new version now.
# max-chars: 24
update-check-button = Check Now

# Button: go to the card in the main window. Shown when there is a new version.
# max-chars: 20
update-view = View

# Result in the row update-check-title: never looked.
update-check-never = Not checked yet

# While looking.
update-checking = Checking…

# Result: there is nothing newer.
update-up-to-date = You have the newest version

# Result: looking did not work. The reason, one of the update-error-… messages, is on the
# next line.
update-check-failed = Couldn't check for a new version

## System notifications, once per version while the window is closed

# $version: the new version.
update-notify-available = RoamKey { $version } is available. Open RoamKey to update.

# On a computer that belongs to a host. $version: the new version; $name: the host.
update-notify-on-host = RoamKey { $version } is available. Update it from the host “{ $name }”.
