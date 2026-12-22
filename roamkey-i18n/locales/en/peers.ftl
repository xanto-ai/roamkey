# English: details of each connection in the settings window.
# See main.ftl for how to write messages and comments.
#
# "Peer" is the computer at the other end of the connection; "this device" is the computer
# the settings window is open on.

## Settings window, row of a computer this one connects to

# Title of the row while no host name or address has been entered.
peer-no-hostname = No Hostname

# Tooltip of the switch that turns the connection on and off.
peer-enable-tooltip = Enable

# Tooltip of the button that looks up the computer's addresses, when none are known.
# Otherwise the tooltip lists the addresses.
peer-no-ip-tooltip = No IP addresses known for that computer

# Line under the title. $local: version code of RoamKey on this device.
peer-version-unknown = Peer version: unknown · Ours: { $local }

# Line under the title: both computers run the same version. $peer: version code of RoamKey
# on the other computer (a version, not a computer name).
peer-version-matched = Peer version: { $peer } · matched

# Line under the title: the versions differ. $peer: version code of RoamKey on the other
# computer (a version, not a computer name); $local: the one on this device.
peer-version-differs = Peer version: { $peer } · Ours: { $local }

# Title of a text field.
peer-hostname-title = Hostname

# Line under peer-hostname-title: what can be entered.
peer-hostname-hint = IP address or DNS hostname

# Title of a text field: network port number.
peer-port-title = Port

# Title of a list: the side of this computer's screen the peer is on.
peer-position-title = Position

# Line under peer-position-title.
peer-position-hint = Where this device sits relative to your screen.

# Entry of the list peer-position-title. Left and right are the real directions, also in
# right-to-left languages.
# max-chars: 20
peer-position-left = Left

# Entry of the list peer-position-title.
# max-chars: 20
peer-position-right = Right

# Entry of the list peer-position-title: above this computer's screen.
# max-chars: 20
peer-position-top = Top

# Entry of the list peer-position-title: below this computer's screen.
# max-chars: 20
peer-position-bottom = Bottom

# Title of a switch: the pointer only moves over to the peer while a modifier key is held.
peer-require-modifier-title = Require Modifier to Cross

# Line under peer-require-modifier-title. "Edge" is the screen edge towards the peer.
peer-require-modifier-hint = Keep this edge local unless the selected modifier is held.

# Title of a list: the key to hold for peer-require-modifier-title.
peer-crossing-modifier-title = Crossing Modifier

# Line under peer-crossing-modifier-title. Left and right are the two keys of the same name
# on the keyboard.
peer-crossing-modifier-hint = Either the left or right key will allow the crossing.

# Entry of the list peer-crossing-modifier-title: name of a key.
peer-modifier-control = Control

# Entry of the list peer-crossing-modifier-title: names of one key on PCs and on Macs.
peer-modifier-alt = Alt / Option

# Entry of the list peer-crossing-modifier-title: name of a key.
peer-modifier-shift = Shift

# Entry of the list peer-crossing-modifier-title: names of one key on Linux, macOS and
# Windows.
peer-modifier-super = Super / Command / Windows

# Title of a list: which network address of the peer to connect to.
peer-address-title = Connection Address

# Line under peer-address-title. "Auto" and "Fastest" are the entries peer-address-auto and
# peer-address-fastest; use the same words.
peer-address-hint = Auto races all addresses; Fastest sticks to the lowest-latency one; or pin a specific address on this network.

# Entry of the list peer-address-title: try all addresses at once, use the first to answer.
# max-chars: 20
peer-address-auto = Auto

# Entry of the list peer-address-title: use the address with the lowest latency.
# max-chars: 20
peer-address-fastest = Fastest

# Entry of the list peer-address-title: an address the user chose that the peer does not
# have at the moment. $ip: the address.
peer-address-locked = { $ip } — locked

# Entry of the list peer-address-title. $marker: a dot and a space for the address in use,
# otherwise empty; $ip: the address; $detail: peer-address-detail or only the latency.
peer-address-entry = { $marker }{ $ip } — { $detail }

# Part of peer-address-entry. $kind: one of the peer-iface-* texts; $latency:
# peer-latency-ms, or a sign when it is not known.
peer-address-detail = { $kind } · { $latency }

# Kind of network connection, part of peer-address-detail.
# max-chars: 20
peer-iface-wired = Wired

# Kind of network connection, part of peer-address-detail.
# max-chars: 20
peer-iface-wifi = Wi-Fi

# Kind of network connection, part of peer-address-detail: neither wired nor Wi-Fi.
# max-chars: 20
peer-iface-other = Other

# Time a signal takes to the peer and back, in milliseconds. $ms: the number, always with a
# decimal point. Keep "ms".
peer-latency-ms = { $ms } ms

# macOS only. Title of a switch. "Command" and "Control" are keys.
peer-command-as-ctrl-title = Use Command as Control

# macOS only. Line under peer-command-as-ctrl-title.
peer-command-as-ctrl-hint = Send Command as Control when this Mac controls this peer. Useful for Windows and Linux peers.

# Title of a switch.
peer-share-clipboard-title = Share Clipboard With This Peer

# Line under peer-share-clipboard-title.
peer-share-clipboard-hint = When you copy text on this device, send it to this peer.

# Title of a switch; also in the row of a computer that may control this one.
peer-accept-clipboard-title = Accept Clipboard From This Peer

# Line under peer-accept-clipboard-title, for a computer this one connects to.
peer-accept-clipboard-hint-out = When this peer sends its copied text back over this connection, paste it into this device's clipboard. The peer must enable sending for this device.

# Title of a switch; also in the row of a computer that may control this one.
peer-send-files-title = Send files

# Line under peer-send-files-title.
peer-send-files-hint = Files you copy or drag on this device can be sent to this peer.

# Title of a switch; also in the row of a computer that may control this one.
peer-receive-files-title = Receive files

# Line under peer-receive-files-title.
peer-receive-files-hint = Files this peer copies or drags can be received on this device. Dropping files into other apps' windows is experimental.

# Shown in place of peer-send-files-hint and peer-receive-files-hint; the switches are
# disabled.
peer-file-peer-unsupported = This peer doesn't support file transfer yet

# Shown in place of peer-send-files-hint and peer-receive-files-hint; the switches are
# disabled.
peer-file-local-unsupported = This device doesn't support file transfer yet

# Title of the last line, next to a button that removes the connection from the list. No
# file is deleted; "client" is the peer.
peer-delete-title = Delete This Client

## Settings window, row of a computer that may control this one

# Line under the computer's name when it has never connected.
peer-not-connected = (not yet connected)

# Line under the computer's name. $hostname: its name on the network; $addr: its IP address.
peer-identity = { $hostname } ({ $addr })

# Short note at the end of the row: peer-natural-scrolling-title is on. Notes are joined with
# "·", for example "Natural · 1.5× · Clipboard".
# max-chars: 20
peer-summary-natural = Natural

# Short note at the end of the row, like peer-summary-natural: the clipboard is shared in at
# least one direction.
# max-chars: 22
peer-summary-clipboard = Clipboard

# Title of a line showing the code that identifies the computer (a certificate fingerprint).
peer-fingerprint-title = Fingerprint

# Tooltip of the button next to the fingerprint.
peer-copy-fingerprint-tooltip = Copy fingerprint to clipboard

# Title of a switch: the content follows the fingers. Use the name macOS has for it in your
# language.
peer-natural-scrolling-title = Natural Scrolling

# Line under peer-natural-scrolling-title.
peer-natural-scrolling-hint = Invert the direction of forwarded scroll events.

# Title of a number field: factor for the speed of the pointer.
peer-sensitivity-title = Mouse Sensitivity

# Line under peer-sensitivity-title.
peer-sensitivity-hint = Adjust the speed of forwarded mouse movement.

# Line under peer-accept-clipboard-title, for a computer that may control this one.
peer-accept-clipboard-hint-in = Apply text this peer copies to your clipboard.

# Title of a switch.
peer-send-clipboard-back-title = Send Clipboard Back To This Peer

# Line under peer-send-clipboard-back-title.
peer-send-clipboard-back-hint = When you copy text on this device, send it to this peer over its incoming connection. The peer must accept clipboard from this device.

# Title of the last line, next to a button: the computer may no longer control this one.
peer-revoke-title = Revoke Authorization

# Tooltip of the button next to peer-revoke-title.
peer-revoke-tooltip = Revoke authorization
