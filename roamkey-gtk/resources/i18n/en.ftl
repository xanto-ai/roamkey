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
home-none-new = No new computers nearby
home-troubleshoot-title = No other computers found
home-troubleshoot-1 = Make sure they are on the same network as this computer
home-troubleshoot-2 = Make sure RoamKey is open on them
home-troubleshoot-3 = You can also add one by IP address
home-discover-button = Discover

## Host screen
host-connected-count = { $n } connected
host-stop = Stop Being the Host
host-badge = Host
host-waiting-arrange = Found, waiting to be arranged
host-waiting-reason = All four sides of this computer are taken
host-move-left = Move to Left
host-move-right = Move to Right
host-move-top = Move to Top
host-move-bottom = Move to Bottom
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
device-status-waiting-arrangement = Waiting to be arranged
device-status-waiting-confirm = Waiting for them to accept
controlled-connecting = Connecting to the host…
os-macos = macOS
os-windows = Windows
os-linux = Linux
