# English strings. Source: specs/002-host-home-discovery/contracts/interfaces.md section 7.
# One line of UI text per key. Keys must match zh-CN.ftl exactly.

## Home screen
home-make-host = Make This the Host
home-hint = The host is the computer with the keyboard and mouse
home-status-waiting = Waiting for a host…
home-no-network = Not connected to a network
home-discovering = Looking for nearby computers…
home-found-count =
    { $n ->
        [one] Found { $n } computer
       *[other] Found { $n } computers
    }
home-found-awaiting =
    { $n ->
        [one] Found { $n } new computer waiting for you to allow it
       *[other] Found { $n } new computers waiting for you to allow them
    }
home-found-some-awaiting =
    { $m ->
        [one] Found { $n } new computers, { $m } waiting for you to allow it
       *[other] Found { $n } new computers, { $m } waiting for you to allow them
    }
home-none-new = No new computers nearby
home-troubleshoot-title = No other computers found
home-troubleshoot-1 = Make sure they are on the same network as this computer
home-troubleshoot-2 = Make sure RoamKey is open on them
home-troubleshoot-3 = You can also add one by IP address
home-discover-button = Discover

## Host screen
host-approval-title = New computers found
host-approval-explain = Once allowed, it receives your keyboard and mouse input and shares the clipboard and files with this computer. Only allow computers you recognize.
host-approval-allow = Allow
host-approval-ignore = Ignore
host-connected-count = { $n } connected
host-stop = Stop Being the Host
host-badge = Host
host-details = Details…
# Same computer name twice: append the last segment of the address, e.g. "Office PC (.23)".
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen
controlled-status = Connected to the host
controlled-hint = Keyboard, mouse, clipboard and files are shared
controlled-host-offline = The host is offline
controlled-disconnect = Disconnect

## Choosing and joining a host
choose-host-prompt = There are several hosts nearby. Choose one
choose-join = Join
stranger-host-prompt = “{ $name }” wants to control this computer. Join it instead?
stranger-host-decline = Don't Join
reconnect-host = Reconnect to “{ $name }”

## Settings
settings-open = Settings
settings-ask-before-join = Ask before joining a host
settings-ask-before-join-hint = When on, this computer asks you before a host can control it

## Added in round 2 (main window)
app-title = RoamKey
device-status-connected = Connected
device-status-connecting = Connecting…
device-status-offline = Offline
device-status-disconnected = Disconnected
device-status-waiting-confirm = Waiting for them to accept
controlled-connecting = Waiting for the host to connect
controlled-approve-hint = If “{ $name }” shows a prompt, click Allow there
device-status-waiting-approval = Waiting for you to allow it
os-macos = macOS
os-windows = Windows
os-linux = Linux

## Arrangement canvas (specs/003-screen-arrangement/contracts/interfaces.md section 10)
arrange-hint = Drag the computers to match how they sit on your desk
arrange-step-left = Move Left
arrange-step-right = Move Right
arrange-step-up = Move Up
arrange-step-down = Move Down
arrange-identify = Identify
arrange-remove = Remove
arrange-no-room = There's no room on that side
arrange-fit = Fit to Window
arrange-remove-title = Remove “{ $name }”?
arrange-remove-explain = It goes back to its home screen. After you click Discover, it shows up again and you can click Allow to add it back.
arrange-remove-cancel = Cancel
device-unreachable = A computer on the way is offline, so this one can't be reached right now

## Canvas tiles, for screen readers
tile-label = { $name }, { $position }, { $status }
tile-label-host = { $name }, Host
tile-position-right-below = { $n } right and { $m } down from the host
tile-position-right-above = { $n } right and { $m } up from the host
tile-position-left-below = { $n } left and { $m } down from the host
tile-position-left-above = { $n } left and { $m } up from the host
tile-position-right =
    { $n ->
        [1] to the right of the host
       *[other] { $n } to the right of the host
    }
tile-position-left =
    { $n ->
        [1] to the left of the host
       *[other] { $n } to the left of the host
    }
tile-position-below =
    { $n ->
        [1] below the host
       *[other] { $n } below the host
    }
tile-position-above =
    { $n ->
        [1] above the host
       *[other] { $n } above the host
    }

## Taking over as host
takeover-button = Make This the Host Instead
takeover-in-progress = Taking over…
takeover-failed-no-answer = Couldn't take over: the host didn't answer
takeover-failed-denied = Couldn't take over: the host declined
takeover-host-offline = The host is offline. Disconnect first, then make this the host
takeover-host-too-old = The host runs an older version of RoamKey that can't hand over
takeover-busy = The host is handing over to another computer
follow-host-prompt = The host has handed over to “{ $name }”. Join it?
