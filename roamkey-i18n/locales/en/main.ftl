# English: main window, arrangement canvas, choosing and joining a host.
#
# Each message has a comment for translators right above it: where it appears and what its
# variables are. Two kinds of comment line are read by the checks in src/checks.rs and apply
# to every language; they are written in the English files only:
#   "max-chars: 24"   Length limit. $n, $m and $count are counted as 3 characters, any other
#                     variable as 6.
#   "plural: n, m"    English has one form for these numbers, but languages with several
#                     plural forms must branch on them.
# Branch on numbers with the plural categories of your language, ending in "*[other]", and
# write "{ $n }" in every branch that stands for more than one number: Russian "one" is
# also used for 21.
# Left, right, up and down are always the real directions, also in right-to-left languages.

## Home screen

# Home screen, main button: makes this computer the host.
# max-chars: 30
home-make-host = Make This the Host

# Home screen, line under the main button explaining what a host is.
home-hint = The host is the computer with the keyboard and mouse

# Home screen, status line while no host has connected yet.
home-status-waiting = Waiting for a host…

# Home and controlled screens, shown in place of this computer's IP address.
home-no-network = Not connected to a network

# Host screen, status line while a search for computers is running.
home-discovering = Looking for nearby computers…

# Host screen, status line after a search. $n: number of computers found.
home-found-count =
    { $n ->
        [one] Found { $n } computer
       *[other] Found { $n } computers
    }

# Host screen, status line after a search when every new computer is waiting to be
# dragged into the arrangement. $n: number of new computers. "The arrangement" is the
# area where the computers are laid out, as in host-pending-drag-hint.
home-found-awaiting =
    { $n ->
        [one] Found { $n } new computer; drag it into the arrangement to add it
       *[other] Found { $n } new computers; drag them into the arrangement to add them
    }

# Host screen, status line after a search when only some of the new computers are waiting
# to be added. $n: number of new computers, always 2 or more; $m: how many of them
# are waiting, 1 or more. Languages that inflect around both numbers can branch on both.
home-found-some-awaiting =
    { $m ->
        [one] Found { $n } new computers, { $m } waiting to be added
       *[other] Found { $n } new computers, { $m } waiting to be added
    }

# Host screen, status line after a search that found nothing new.
home-none-new = No new computers nearby

# Host screen, title of the tips shown when no computer was found at all.
home-troubleshoot-title = No other computers found

# Host screen, first tip. "They" are the other computers.
home-troubleshoot-1 = Make sure they are on the same network as this computer

# Host screen, second tip. "Them" are the other computers.
home-troubleshoot-2 = Make sure RoamKey is open on them

# Host screen, third tip; a button that opens the settings.
home-troubleshoot-3 = You can also add one by IP address

# Host screen, button that searches for computers nearby.
home-discover-button = Discover

## Host screen

# Host screen, title of the area under the arrangement that lists the new computers
# waiting to be dragged in.
host-pending-title = Computers waiting to be added

# Item in the menu of a waiting computer's card: add it without dragging.
# max-chars: 16
host-pending-admit = Add

# Tooltip of the close button on a waiting computer's card, and item in its menu; hides it
# for now. It is the opposite of host-pending-admit; use the same word.
# max-chars: 16
host-pending-dismiss = Don’t Add

# Accessible description of a waiting computer's card. $name: name of that computer.
host-pending-card-label = { $name }, waiting to be added. Drag it into the arrangement to add it, or press Enter for the menu

# Host screen, line below the arrangement while a waiting computer's card is being dragged
# and the pointer is outside the arrangement.
host-pending-drag-hint = Drop it on the arrangement above to add it; drop it anywhere else to cancel

# Host screen, the same line while the pointer is over the arrangement. "The dashed outline"
# shows where the computer will be placed.
host-pending-drop-hint = Release to add it where the dashed outline is

# Host screen, counter. $n: number of computers connected to this host.
# plural: n
# max-chars: 40
host-connected-count = { $n } connected

# Host screen, button: this computer stops being the host.
host-stop = Stop Being the Host

# Small badge on the tile of the computer that is the host.
# max-chars: 22
host-badge = Host

# Controlled screen, line that tells which host this computer belongs to.
# $name: name of the host; $addr: its IP address.
host-owner-line = { $name } · { $addr }

# Item in a computer's menu; opens the settings of that connection.
host-details = Details…

# Name of a computer when several have the same one, e.g. "Office PC (.23)".
# $name: computer name; $suffix: last part of its IP address, with the dot.
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

# Controlled screen, title while the host is connected.
controlled-status = Connected to the host

# Controlled screen, line under that title.
controlled-hint = Keyboard, mouse, clipboard and files are shared

# Controlled screen, title while the host cannot be reached.
controlled-host-offline = The host is offline

# Controlled screen, button: stop being controlled by the host.
# max-chars: 16
controlled-disconnect = Disconnect

## Choosing and joining a host

# Home screen, title of a list of hosts to choose from.
choose-host-prompt = There are several hosts nearby. Choose one

# Button next to a host: let that host control this computer.
# max-chars: 12
choose-join = Join

# Question on the home and controlled screens. $name: name of the computer that is a host.
stranger-host-prompt = “{ $name }” wants to control this computer. Join it instead?

# Button below that question: refuse. The other button is choose-join.
# max-chars: 18
stranger-host-decline = Don't Join

# Home screen, button. $name: name of the host this computer was connected to before.
reconnect-host = Reconnect to “{ $name }”

## Settings

# Title of the settings window, and tooltip of the button that opens it.
settings-open = Settings

# Settings window, title of a switch.
settings-ask-before-join = Ask before joining a host

# Settings window, explanation under that switch.
settings-ask-before-join-hint = When on, this computer asks you before a host can control it

## Main window and computer status

# Title of the main window: the product name.
app-title = RoamKey

# Status on a computer's tile.
# max-chars: 20
device-status-connected = Connected

# Status on a computer's tile.
# max-chars: 20
device-status-connecting = Connecting…

# Status on a computer's tile: it cannot be found on the network.
# max-chars: 20
device-status-offline = Offline

# Status on a computer's tile: the user of that computer ended the connection.
# max-chars: 20
device-status-disconnected = Disconnected

# Status on a computer's tile: a question is open on that computer.
# max-chars: 27
device-status-waiting-confirm = Waiting for them to accept

# Controlled screen, title while the host is online but not connected yet.
controlled-connecting = Waiting for the host to connect

# Controlled screen, line under the title. $name: name of the host. The user drags this
# computer into the arrangement on that host; "the arrangement" is the same word as in
# host-pending-drag-hint.
controlled-approve-hint = On “{ $name }”, drag this computer into the arrangement

# Status of a new computer: it waits to be dragged into the arrangement on this computer.
# max-chars: 27
device-status-waiting-approval = Waiting to be added

# Name of an operating system; not translated.
os-macos = macOS

# Name of an operating system; not translated.
os-windows = Windows

# Name of an operating system; not translated.
os-linux = Linux

# Line under a computer's name. $os: one of the os-* names; $addr: its IP address.
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

# Host screen, line above the canvas where the computers are arranged.
arrange-hint = Drag the computers to match how they sit on your desk

# Item in a computer's menu: one place to the left. Left and right are the real
# directions, also in right-to-left languages.
arrange-step-left = Move Left

# Item in a computer's menu: one place to the right.
arrange-step-right = Move Right

# Item in a computer's menu: one place up.
arrange-step-up = Move Up

# Item in a computer's menu: one place down.
arrange-step-down = Move Down

# Item in a computer's menu: shows that computer's name on its own screen.
arrange-identify = Identify

# Item in a computer's menu, and button that confirms the removal.
# max-chars: 16
arrange-remove = Remove

# Message when a computer cannot be moved because that side is taken.
arrange-no-room = There's no room on that side

# Button on the canvas: zoom so that all computers are visible.
arrange-fit = Fit to Window

# Title of the question before removing a computer. $name: its name.
arrange-remove-title = Remove “{ $name }”?

# Text of that question. "It" is the computer being removed. "Discover" is the button
# home-discover-button; use the same word. "The arrangement" is the same word as in
# host-pending-drag-hint.
arrange-remove-explain = It goes back to its home screen. After you click Discover, it shows up again and you can drag it back into the arrangement.

# Button that closes the question without removing.
# max-chars: 16
arrange-remove-cancel = Cancel

# On a computer's tile, when the pointer would have to pass through a computer that is offline.
# max-chars: 72
device-unreachable = A computer on the way is offline, so this one can't be reached right now

## Canvas tiles, for screen readers

# Spoken by screen readers for a computer. $name: its name; $position: one of the
# tile-position-* texts; $status: one of the device-status-* texts or device-unreachable.
tile-label = { $name }, { $position }, { $status }

# Spoken by screen readers for a computer that has no place on the canvas yet. $name: its
# name; $status: one of the device-status-* texts.
tile-label-no-position = { $name }, { $status }

# Spoken by screen readers for the host. $name: its name.
tile-label-host = { $name }, Host

# Part of tile-label. $n: places to the right of the host; $m: places below it. Left and
# right are the real directions, also in right-to-left languages.
# plural: n, m
tile-position-right-below = { $n } right and { $m } down from the host

# Part of tile-label. $n: places to the right of the host; $m: places above it.
# plural: n, m
tile-position-right-above = { $n } right and { $m } up from the host

# Part of tile-label. $n: places to the left of the host; $m: places below it.
# plural: n, m
tile-position-left-below = { $n } left and { $m } down from the host

# Part of tile-label. $n: places to the left of the host; $m: places above it.
# plural: n, m
tile-position-left-above = { $n } left and { $m } up from the host

# Part of tile-label. $n: places to the right of the host; 1 means right next to it.
tile-position-right =
    { $n ->
        [1] to the right of the host
       *[other] { $n } to the right of the host
    }

# Part of tile-label. $n: places to the left of the host; 1 means right next to it.
tile-position-left =
    { $n ->
        [1] to the left of the host
       *[other] { $n } to the left of the host
    }

# Part of tile-label. $n: places below the host; 1 means right next to it.
tile-position-below =
    { $n ->
        [1] below the host
       *[other] { $n } below the host
    }

# Part of tile-label. $n: places above the host; 1 means right next to it.
tile-position-above =
    { $n ->
        [1] above the host
       *[other] { $n } above the host
    }

## Taking over as host

# Controlled screen, button: this computer becomes the host in place of the current one.
# max-chars: 40
takeover-button = Make This the Host Instead

# Controlled screen, line under that button.
takeover-in-progress = Taking over…

# Controlled screen, line under that button.
takeover-failed-no-answer = Couldn't take over: the host didn't answer

# Controlled screen, line under that button.
takeover-failed-denied = Couldn't take over: the host declined

# Controlled screen, line under that button while it is disabled.
takeover-host-offline = The host is offline. Disconnect first, then make this the host

# Controlled screen, line under that button while it is disabled.
takeover-host-too-old = The host runs an older version of RoamKey that can't hand over

# Controlled screen, line under that button while it is disabled.
takeover-busy = The host is handing over to another computer

# Question on the controlled screen; the buttons are choose-join and stranger-host-decline.
# $name: name of the new host.
follow-host-prompt = The host has handed over to “{ $name }”. Join it?
