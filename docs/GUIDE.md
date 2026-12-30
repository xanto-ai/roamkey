# RoamKey guide

The full manual: every screen, setting and platform detail. For a quick look, start with the [README](../README.md).

- **Everyday use:** [Getting Started](#getting-started) · [Arranging computers](#arranging-computers) · [Changing the host](#changing-the-host) · [Settings](#settings) · [Language](#language) · [Clipboard Sync](#clipboard-sync) · [Copying files](#copying-files)
- **Security:** [Encryption](#encryption) · [Security of automatic joining](#security-of-automatic-joining)
- **Setup:** [OS Support](#os-support) · [Installation](#installation) · [Updates](#updates) · [Launch at Login](#launch-at-login) · [Configuration](#configuration) · [Upgrading](#upgrading-from-the-previous-version)
- **Working on it:** [Development](#development) · [Usage](#usage) · [Logs](#logs) · [Roadmap](#roadmap) · [Detailed OS Support](#detailed-os-support)

<p align="center">
  <img src="../screenshots/roamkey-prefs.png" alt="The Settings window with sample data" width="420">
</p>

## Getting Started

1. Install RoamKey on every computer and open it. Each one shows the same small
   window: the computer's name, its address on the local network, a
   **Make This the Host** button, and the hint "The host is the computer with
   the keyboard and mouse". The status line reads "Waiting for a host…".
2. On the computer that has the keyboard and mouse attached, click
   **Make This the Host**. The window grows and starts "Looking for nearby
   computers…".
3. The other computers show up in that window one by one, as cards in a
   **Computers waiting to be added** section below the canvas. A computer that
   has never joined a host has nothing to confirm on its own side, but the host
   does not connect to it yet, and its status reads "Waiting to be added". You
   do not type an address. (Computers that already belong to another host, or
   that ask first, see
   [Who may control a computer](#who-may-control-a-computer).)
4. Drag the card of each computer you recognize into the arrangement above and
   release it where you want that computer to sit. The host connects to it,
   puts its tile there, and remembers it, so it connects by itself from then on
   and you are not asked again. The close button on a card (**Don’t Add**) leaves
   it unconnected and removes the card; see
   [Adding a new computer](#adding-a-new-computer).
5. Drag the tiles so they match how the computers sit on your desk; see
   [Arranging computers](#arranging-computers).
6. Move the pointer over the screen edge where a computer's tile touches this
   computer's tile; the keyboard and mouse now control that computer. You can
   keep going: a tile beyond that one is reached by crossing that computer's
   edge in turn.

Closing the window does not disconnect anything: RoamKey keeps running in the
menu bar or tray. A computer that opens RoamKey
later, while the host window is showing, appears by itself (as a card
waiting to be added); press **Discover** if one was missed.

If automatic discovery cannot find a computer (for example on a guest Wi-Fi that
blocks devices from seeing each other), add it by hand, see
[Adding a computer by IP address](#adding-a-computer-by-ip-address).

### Roles

Every computer is in exactly one of three states.

| Role | What you see | What it means |
|---|---|---|
| Standby | The home screen with **Make This the Host** | Nothing is shared. The computer can be found by a host. |
| Host | A larger window with the arrangement canvas (one tile per computer), a **Computers waiting to be added** section below it with one card per new computer, **Discover** and **Stop Being the Host** | The keyboard and mouse are attached here. Only the host's keyboard and mouse can move over to other computers. The host keeps a connection open to every enabled computer, so each tile shows whether it is connected. A computer that has not been added yet is not connected. |
| Controlled | "Connected to the host", the host's name, **Make This the Host Instead** and **Disconnect** | A host controls this computer; keyboard, mouse, clipboard and files are shared. This computer's own keyboard and mouse only operate this computer. See [Changing the host](#changing-the-host). |

**Stop Being the Host** returns the host to the home screen and the computers it
was controlling return to standby. Connections the host created stay in its
settings (switched off), and so does the arrangement, so the positions are still
there the next time it becomes the host.

Connections you configured by hand in an earlier version keep working in both
directions as before; see [Upgrading from the previous version](#upgrading-from-the-previous-version).

### Who may control a computer

A computer joins a host on its own only in one situation. In every other
situation it asks you, or does nothing.

| Situation on the computer that would be controlled | What happens |
|---|---|
| It has never joined a host and sees exactly one, and has seen no other host since RoamKey started | It joins that host automatically, after watching for about 3 seconds in case another host appears at the same moment. |
| It has never joined a host, sees exactly one, but has seen two or more since RoamKey started | It does not join by itself. It asks, like for a new host when **Ask before joining a host** is on: "<name> wants to control this computer. Join it instead?" with **Join** and **Don't Join**. |
| It has never joined a host and sees several | It lists them ("There are several hosts nearby. Choose one") and waits for you to pick one with **Join**. If you decline one, the rest are still not joined automatically. |
| It has joined a host before | It accepts only that host. When the host comes back, the connection resumes by itself. |
| A different host appears | It does not join. It asks: "<name> wants to control this computer. Join it instead?" with **Join** and **Don't Join**. If you join, the previous host loses access at once. **Don't Join** is remembered until RoamKey restarts. |
| **Ask before joining a host** is on | Every new host is asked about first. Hosts it already belongs to reconnect without asking. |
| You pressed **Disconnect** | The host loses access immediately and the computer returns to the home screen. It never reconnects by itself: when that host is on the network the home screen offers "Reconnect to <name>", and only clicking it restores the connection. Clicking **Make This the Host** on this computer also ends the disconnected state. |

**Ask before joining a host** is in Settings, in the Incoming Connections group.

The record of hosts seen is kept only while RoamKey runs. See [Security of automatic joining](#security-of-automatic-joining) for why.

If the host disappears from the network (it quit or went to sleep), the
controlled computer stays on its screen and shows "The host is offline", then
recovers by itself when the host returns. If the host stops being the host, the
computer returns to the home screen but still remembers it, and rejoins it when
it becomes a host again. A computer that is itself a host never joins another
host; if two computers are made hosts at about the same time, both stay hosts
and the others ask you to choose.

<a id="allowing-a-new-computer"></a>

### Adding a new computer

A computer that has never been added on this host and announces "I belong to
you" is shown as a card in the **Computers waiting to be added** section of the
host window instead of being connected. There is no text under that title: a
short animation shows what to do instead. A see-through copy of the first card
lifts off, moves up to a dashed outline on the canvas and fades; it plays three
times and stops, plays again when another new card appears, plays once more when
the pointer rests on a card, and no longer plays by itself once you have dragged
a computer in (until RoamKey restarts). It adds nothing and moves nothing. When
the system has animations turned off it does not play; resting the pointer on a
card then just shows the dashed outline. Adding a computer means it receives your keyboard and
mouse input and shares the clipboard and files with this computer, so only add
computers you recognize. Each card looks like a tile on the canvas: the same
size, the computer's wallpaper (a blurred version until it is added; the sharp
picture is only sent once the two are connected), its name, system and address,
and the status **Waiting to be added**. You can do three things with it:

- **Drag it into the arrangement** and release it. This connects to it right
  away, puts it on the canvas where you released it (a dashed outline shows the
  spot while you drag; you can also drop it between two computers), and
  remembers it. Releasing outside the arrangement, or pressing Esc, cancels:
  nothing is added and the card stays. Dropping it onto a computer that is
  already there puts it in the nearest free spot; it does not swap or push
  anything. The record is the connection itself in the host's configuration, so when that
  computer restarts, changes address, or you stop being the host and become one
  again, it reconnects without asking. Clipboard and files are shared according
  to the usual switches (see [Sharing defaults](#sharing-defaults)) from the
  moment it connects; you do not have to move the pointer onto it first.
  Anything you copied before adding it is not sent afterwards; copy
  again. If you dragged it to the wrong place, choose **Remove** on its tile.
  A card is greyed right after you let go; if the computer was not added (for
  example because the limit of computers is reached), the card can be used again
  after five seconds.
- **Add** in the card's menu (right-click, or select the card with the keyboard
  and press Enter) does the same without dragging: the computer goes to the
  automatic spot described in [Arranging computers](#arranging-computers).
- **Don’t Add** (the close button that appears in the card's corner when the
  pointer is on it, or the same item in its menu)
  does not connect and removes the card. A computer you dismissed
  stays quiet, even if it goes offline and comes back or changes address, until
  you press **Discover** or make this computer the host again. The choice is
  saved in the configuration, so it also holds across a restart of RoamKey.

Until you add it, the host does not connect to that computer, gives it
no place on the canvas, and sends it no keyboard or mouse input, no clipboard text and no file
notices; it also ignores any clipboard change that computer tries to make. The
card stays until you act: it does not time out, and it goes away when the
computer leaves the network (about ten seconds after its announcements stop) and
returns if it is still waiting. A host window
that is not showing does not pop up or send a notification; the card is there
when you open it. Stopping being the host clears all cards (computers you
dismissed stay dismissed until the next **Discover**).

This protects against computers the host has never trusted. It does not take
back trust this computer gave earlier: a computer that this one once joined as
*its* host stays in this computer's list of authorized computers (Settings,
Incoming Connections) until you disconnect from it or join another host. Making
this computer the host does not remove it, so that older host can still connect
in without being added again. Remove it from that list if it should no longer be able
to.

Several computers can be waiting at once, and each is added or dismissed on its
own. To take back an addition, choose **Remove** on its tile (see
[Arranging computers](#arranging-computers)) or delete the computer in Settings
(Outgoing Connections); it asks again after the next **Discover** or the next
time this computer becomes the host. There is no command-line equivalent of adding or dismissing.

A computer that has not accepted joining this host yet (its question about
joining is still open, for example because **Ask before joining a host** is on
there; that setting is off by default) is not shown in the host window. Its card
appears once it accepts.

On the computer waiting to be added, which has already joined this host, the
window reads "Waiting for the host to connect", and under it "On “<host name>”,
drag this computer into the arrangement". The same text also shows when the host
simply has not dialed yet, so it does not always mean a card is waiting.

Computers this host connected to before this version, and computers you added by
IP address, are not asked about. See [Security of automatic
joining](#security-of-automatic-joining).

### Arranging computers

On the host, the main window shows a canvas with one tile per computer, laid out
the way the computers sit on your desk. The tile of the host itself is marked
**Host**. Every tile shows the computer's name over that computer's own desktop
wallpaper, sharp by default. Move the pointer onto a tile and the wallpaper
turns into frosted glass over about 0.2 seconds; move away and it sharpens
again. The same goes for the tile of this computer on the first screen and on a
controlled computer's window. While the sharp picture has not arrived (or the
other computer is too old to send one), the tile shows a blurred copy made of
the 40 colour blocks described under **Wallpaper**; when no wallpaper is
available at all, it gets a colour of its own that never changes for that
computer. A tile that is not
connected is greyed out and says "Offline".

**Placement.** The tiles sit on a grid of equal cells, one per computer, and
there is no limit on how many computers you can arrange. A computer you allow
takes the free cell nearest to the host that touches a computer already on the
canvas, so computers added from a card's menu (**Add**) one after another land
in the order you choose it. A computer dragged in lands where you released it.
The first four land on the right, then left, then below, then above
the host; later ones fill the corners and the next ring outward.

**Moving a tile.**

- Drag a tile (the host's own tile included) and let go. A dashed outline shows
  where it will land. Drop it on the middle of another tile and the two swap
  places. Drop it between two tiles that are next to each other (side by side
  or one above the other), near the edge they share, and it goes in between
  them: the row (or column) makes room by moving the tiles on one side a cell
  outwards, and everything keeps its order. Drop it in empty space and it
  lands in the nearest spot that touches another computer.
- Or select a tile and press an arrow key, or open the menu on the tile and
  choose **Move Left**, **Move Right**, **Move Up** or **Move Down**. The tile
  moves one cell, or swaps with the computer in that cell. If that cell cannot
  be used, the tile goes to the nearest usable place in that direction; when
  there is none you see "There's no room on that side".
- The computers always stay in one connected block: when a move would leave a
  computer on its own, it is pulled back against the others. The dashed outline
  shows the final spot.
- The new arrangement takes effect for the pointer at once and is saved
  automatically. It stays the same after a restart, and when a computer goes
  offline and comes back.

**Moving between computers.** Two tiles that share an edge are neighbours:
push the pointer over that edge and it moves to the neighbour, at the matching
height or width. Corners do not connect, and an edge with no neighbour stops
the pointer inside the screen. The pointer can cross several computers in a row
(host, then B, then C) and come back the same way, and it always stays the
host's keyboard and mouse. A computer with several monitors counts as one tile;
the pointer crosses at the outer edge of its whole desktop. Clipboard text is
shared with computers that are not next to the host as well, under the usual
switches; copying and dragging files works between Macs and Windows computers (see
[Copying files](#copying-files)).

If a computer on the way is offline, the pointer passes over it in a straight
line to the next online computer. A computer that can be reached only by going
around the offline one cannot be reached for the time being; its tile says "A
computer on the way is offline, so this one can't be reached right now".

**Menu on a tile.**

- **Identify** makes that computer show its name on its own screen for a few
  seconds. It is offered only for computers running a version that supports it.
- **Details…** opens Settings with that computer's row expanded.
- **Remove** asks "Remove “<name>”?" and, once confirmed, takes the computer off
  the canvas and withdraws your adding it. It goes back to its home screen. The
  others close up the gap. It does not come back by itself: after the next
  **Discover** it appears again under **Computers waiting to be added**, and you
  have to add it again; it is then placed afresh, not in its old cell. The host
  cannot be removed, and neither can a computer you added by IP address (delete
  that one in Settings).
- **Fit to Window** (a button on the canvas) rescales the canvas; with many
  tiles you can zoom in and scroll.

The **Position** option of a connection (Settings, and the command line) still
works: it now means "the cell right next to the host on that side". If a
computer is already there, the two swap.

**Wallpaper.** A tile can show two things, and they travel differently.

- *The sharp picture.* Each computer makes a reduced copy of its wallpaper, at
  most 640 pixels on the longest side. The host fetches it over the encrypted
  connection, and only from a computer it is connected to at that moment. It is
  never put in the local network announcement, never offered to a computer that
  is still waiting to be added or to any other computer, and kept in
  memory only, not on disk and not in the log. The wallpaper file itself never
  leaves the computer. The host fetches the picture when a computer connects and
  when its colours change, and asks again every 30 seconds; with no window open
  it fetches nothing. Both computers need this version: against an older one the
  tile keeps the colour blocks. There is no switch for this in the interface. The
  environment variable `ROAMKEY_NO_WALLPAPER` (meant for testing) makes a
  computer behave as if it had no readable wallpaper: it sends neither the
  picture nor the colour blocks.
- *The colour blocks.* Each computer also works out 40 colour blocks (8 across,
  5 down; every block is the average colour of its part of the picture) and puts
  them in its announcement on the local network. Only these 40 colours are
  public; nothing in 40 blocks can be read as text or a face, but any other
  device on the same network can see them.

When a wallpaper comes in a light and a dark version, the tile shows the one on
that computer's desktop: the version you fixed in the system's settings, or
otherwise the one that goes with light or dark mode.

A change of wallpaper, or of light and dark mode, reaches the host in about 20 seconds, up to about 50
seconds for the sharp picture if an announcement is lost. When a computer's
wallpaper cannot be read, its tile shows the colour of its own instead. This is
the case for a plain colour, a video wallpaper and a few image formats, and also
when the wallpaper file lies in a place that would make macOS ask the user for
permission: external or network disks, the Desktop, Documents or Downloads
folders, and iCloud. RoamKey does not read from there, so that no permission
prompt pops up; the tile shows the colour until you move the picture elsewhere.

### Changing the host

On a controlled computer, **Make This the Host Instead** makes this computer the
host and the old host a controlled computer. The arrangement stays the same: all
computers keep their relative positions.

- The other computers follow by themselves. The old host tells them over its
  encrypted connections, and they join the new host without asking, as long as
  the new host is in the arrangement they saved and you have not pressed
  **Disconnect** on them. A computer with **Ask before joining a host** on asks
  instead ("The host has handed over to “<name>”. Join it?"). A computer that
  was offline at the time follows when it returns.
- The computers that were already in the arrangement are treated as allowed on
  the new host: they do not show "Waiting to be added", connect at once,
  and take their old cells. Computers that appear after the handover are asked
  about as usual and have to be dragged in.
- When the old host is offline, the button is disabled with "The host is
  offline. Disconnect first, then make this the host". Then press
  **Disconnect**, and **Make This the Host**; this is not a handover, so the
  other computers have to be added again on the new host.
- Other messages: "Couldn't take over: the host didn't answer", "Couldn't take
  over: the host declined", "The host runs an older version of RoamKey that
  can't hand over", "The host is handing over to another computer".

### Discover

**Discover** searches again and shows "Looking for nearby computers…". It ends
after 15 seconds, or earlier when new computers were found and nothing new has
appeared for 4 seconds, and then reports "Found N computers" or "No new
computers nearby". ("No new computers nearby" is not shown while computers are
still waiting to be added, so it never sits next to their cards.) When
the new computers are waiting to be added, the
result says "Found N new computers; drag them into the arrangement to add them"
(or, for one, "Found 1 new computer; drag it into the arrangement to add it"),
or, when only some of them wait, "Found N new computers, M waiting to be added".
Once you have added or dismissed them all, that line changes to "Found N
computers".
Computers already in the window keep their position and connection. A computer
you removed from the canvas or deleted in Settings is not re-created by itself;
it comes back the next time you press **Discover** or make the computer a host,
and it has to be added again. Pressing **Discover** also brings back the
cards of computers you dismissed.

If nothing is found, RoamKey shows "No other computers found" with three things
to check:

- Make sure they are on the same network as this computer.
- Make sure RoamKey is open on them.
- You can also add one by IP address.

Also check that **mDNS Discovery** is on in Settings (Network Discovery) on
every computer, and that nothing blocks multicast on the local network.

### Adding a computer by IP address

This is the fallback when discovery cannot find a computer; it is the earlier
manual procedure.

1. On the host, open **Settings**, and under Outgoing Connections press **Add**.
   Enter the other computer's host name or IP address (and the port and side
   where asked).
2. On the other computer, open **Settings**, and under Incoming Connections
   press **Authorize**. Enter the host's certificate fingerprint, which the host
   shows under General.

A connection added this way has no recorded fingerprint, so the host does not
check which computer answers (it behaves as it did before). It appears in the
host window like any other computer.

### Settings

The long settings page of earlier versions is now the **Settings** window, opened
with the Settings button in the header bar of the window. Everything is still there, in these groups:

| Group | Contents |
|---|---|
| Capture / Emulation Status | Whether input capture and emulation are on, with **Reenable** |
| General | **Language**, the enable switch, host name and port, certificate fingerprint, **Launch at login** |
| Outgoing Auto-Release | Release threshold |
| Outgoing Connections | **Add** (by IP address), and one row per connection with its own options: clipboard and file sharing, Command as Control, required crossing modifier, connection address. Choosing **Details…** on a tile opens Settings with that computer's row expanded |
| Incoming Connections | **Authorize**, the list of authorized computers, **Ask before joining a host** |
| Network Discovery | mDNS Discovery |
| Clipboard Privacy | Suppressed apps |
| Release Shortcut | The key combination that releases the mouse |
| About | Version, **Check for new versions automatically**, **Check Now**, build, source |

### Language

The interface is available in 18 languages, each listed in the language picker under its
own name:

English, 简体中文 (Chinese, Simplified), 繁體中文 (Chinese, Traditional), Español (Spanish),
العربية (Arabic), Bahasa Indonesia (Indonesian), Português (Brasil) (Portuguese, Brazil),
Français (French), 日本語 (Japanese), Русский (Russian), Deutsch (German), Italiano (Italian),
Nederlands (Dutch), Polski (Polish), Türkçe (Turkish), Tiếng Việt (Vietnamese),
한국어 (Korean) and हिन्दी (Hindi).

Change it in **Settings › General › Language**. The interface switches at once, without
restarting, and the choice is remembered. The first entry, **Same as System**, is the default.

**Following the system.** RoamKey goes through the system's list of preferred languages and
uses the first one it supports; if none is supported, it uses English. Regional variants map
to the language they belong to, and each language has a single translation:

- Portuguese from Portugal shows Brazilian Portuguese; Spanish from any region shows the
  one Spanish translation.
- Chinese with a Traditional script, or from Taiwan, Hong Kong or Macao, shows Traditional
  Chinese; any other Chinese shows Simplified Chinese.
- With the system languages Swedish, then German, the interface is German.

The choice is stored as `ui_language` in `config.toml` (see [Configuration](#configuration)),
and notifications sent by RoamKey use the same language. The command line output and the log
stay in English.

Arabic is shown right to left. The arrangement canvas is not mirrored: a computer on the
right is still drawn on the right, so the real directions stay correct.

**Known limitations**

- A few texts come from GTK and libadwaita and do not follow the language chosen in RoamKey: the
  context menu of text fields (Cut, Copy, Paste, Select All, Insert Emoji), the "Search" hint in
  the list of apps, the tooltip of the close button of notices, and the button names read out
  by screen readers.
- A language is offered only if the computer has fonts that can display it (checked for
  Chinese, Japanese, Korean, Russian, Arabic and Hindi). If the system language lacks them,
  RoamKey uses English.
- The text of the macOS permission prompts follows the system language, not the language chosen
  in RoamKey.
- The Linux desktop entry and software-centre information keep their existing languages
  (English, German and Simplified Chinese).
- The translations were produced by AI and have not been reviewed by native speakers.
  Automatic checks cover missing translations, consistent terms and text that is cut off, not
  whether a sentence reads naturally. Corrections are welcome.

### Typing over a poor connection

While you control another computer, every key press and click is numbered and repeated
until that computer confirms it, so a short drop-out or a hiccup on the network does not lose
or double a key: what you typed is carried out in order, as soon as the link recovers.

- If the connection stays down for more than 5 seconds, the mouse and keyboard come
  back to the host. A notification says how many key presses did not arrive and for which
  computer (never which keys). They are not typed later by themselves, because by then you
  may be working somewhere else; look at what is on that computer and type again what is
  missing.
- The shortcut that takes the mouse back always works, also while the connection is down.
- While a mouse button is held, the pointer does not leave a controlled Mac, unless you are
  dragging files. Older versions could lose the release of a button on the way, and then the
  pointer stayed there for good. If that happens, press the shortcut (the left Control, Shift,
  Command and Option together, unless you changed it) on the keyboard of the host.
- Both computers need a version with this feature. With an older version on either side,
  keys behave as before.

## Encryption

RoamKey encrypts all network traffic using the DTLS implementation provided by [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
There are currently no mitigations in place for timing side-channel attacks.

### Security of automatic joining

- The host no longer connects to a new computer by itself. A computer that
  announces "I belong to you" is only shown as a card under **Computers waiting
  to be added** until you drag it into the arrangement (or choose **Add** in its
  menu). Before that the host does not connect to it, gives it no
  side, sends it no keyboard or mouse input, clipboard text or file notices, and
  does not let it change the host's clipboard. This is the main protection
  against a device that merely claims to belong to the host.
- A computer that joined a host automatically is protected exactly like one you
  authorized by hand: the same DTLS encryption for keyboard and mouse and the
  same TLS for files. Joining only decides which fingerprint is written to the
  authorized list; the encryption settings did not change.
- When the host connects to a computer that joined it, it checks that the
  computer's certificate fingerprint is the one that computer announced. A
  mismatch closes the connection, the tile shows Offline, and a warning is
  logged. Connections without a recorded fingerprint (those added by IP address)
  are not checked.
- A computer that already belongs to a host never lets another host control it
  without your answer on that computer.
- A computer that belongs to no host joins on its own only when it has seen
  exactly one host since RoamKey started. It remembers every host it sees during
  a run (up to 32; beyond that it counts as having seen several). Once it has
  seen two or more, it asks instead, even if only one is left: a
  question with **Join** and **Don't Join** when one is on the network, a list to choose from when several are. The memory
  is cleared when RoamKey restarts. Pressing **Join** or **Reconnect** yourself
  is never blocked by it.
- Announcements on the local network are not authenticated, so RoamKey does not
  trust them blindly. If several announcements claim the same certificate
  fingerprint and disagree with each other, the host treats that computer as
  disputed: it does not create a connection for it, switch it off, change its
  address or take over an older connection on the strength of those
  announcements, until they agree again. A computer is shown as offline only
  after every announcement claiming its fingerprint is gone. This guards against
  clumsy interference only: a device that copies another computer's announcement
  exactly, or withdraws it in that computer's name, can still make it show as
  offline, switched off or unreachable on the host. It cannot take control of
  anything that way, because the host still checks the certificate fingerprint
  when it connects.
- Adding a computer means consent to sharing. A computer you drag into the
  arrangement (or add from its card's menu) is connected at once and shares clipboard text and files according to the usual
  switches (see [Sharing defaults](#sharing-defaults)) from the first moment; the
  host does not wait for the pointer to enter it. This is remembered in the
  host's configuration (`entered = true`). Keyboard and mouse forwarding, and
  dragging files between Macs, are not affected.
- Connections the host created automatically in an earlier version are treated
  as already allowed and do not ask. They keep the older rule: such a computer
  gets no clipboard text or files until you have moved the pointer onto it once
  (with the connection up and its version handshake done). The first move onto
  it opens both directions and the host sends it once the clipboard text it last
  recorded. Computers you added by IP address, or older connections the host took
  over when the computer announced itself, are not held back. The host enforces
  this; the controlled computer does not check it.
- **Don’t Add** (like **Remove**) is saved in the configuration, so the card stays
  away after a restart as well. **Discover** or becoming the host again brings
  it back. The host window gives no notification when it is not showing, so a
  waiting card can go unnoticed.
- Handing the host role over (see [Changing the host](#changing-the-host)) is
  announced by the old host over its encrypted connection, and only to
  computers that belong to it. A controlled computer follows only a new host
  that is in the arrangement it saved, and not after you pressed **Disconnect**.
  Computers that were in the arrangement being handed over count as allowed on
  the new host; computers that appear later still have to be added, and so does
  every computer after a **Disconnect** followed by **Make This the Host**.
- A computer's wallpaper leaves it in two forms; see
  [Arranging computers](#arranging-computers). The 40 average colours in its
  network announcement can be read by any device on the local network. The
  sharp reduced picture (longest side 640 pixels) goes only over the encrypted
  connection to the host this computer is connected to, and stays in memory.
- Removing a computer from the authorized list, in Settings (Incoming
  Connections) or by editing the configuration file, closes that computer's
  open connection to this one and stops its running file transfers right away.

> [!Warning]
> **Known risk.** Joining is automatic on the controlled side and discovery
> relies on announcements that any device on the local network can send. RoamKey
> limits what such a device can do, but it does not remove the risk.
>
> - **On a host.** A host still believes an announcement that says "I belong to
>   you", so an untrusted device can appear in the **Computers waiting to be
>   added** section. Until you add it, it gets nothing: no connection, no side,
>   no keyboard and mouse input, no clipboard text or files, and it cannot change
>   your clipboard. (A computer this one joined as its host earlier is a separate
>   case; see [Adding a new computer](#adding-a-new-computer).) The remaining
>   risk is that you add an
>   impostor. The name and address on the card can be forged: an impostor can
>   use the same name as one of your computers. The certificate fingerprint
>   cannot be forged, but the card does not show it. After it is added it is
>   treated like any controlled computer: it receives your keyboard and mouse
>   input and shares clipboard and files at once, and it can leave your pointer
>   stuck on it until you press the release key combination or push back. Only
>   add computers you recognize. Connections added by IP address in an earlier
>   version, and an earlier manual connection that discovery takes over ("claims"
>   the first time the computer announces itself), do not go through this step,
>   and neither do connections the host created before this version.
> - **On a computer that belongs to no host.** A computer that has never joined a
>   host joins the only host it sees after it starts. If an attacker's host
>   appears first, or the real host is kept from appearing, that computer joins
>   the attacker's host. Seeing two or more hosts makes it ask instead, but that
>   protects only when you notice the question. Turn on **Ask before joining a
>   host** (Settings, Incoming Connections) on that computer to close this gap.
> - **On an untrusted network** (guest Wi-Fi, public networks). The checks above
>   reduce the damage; they do not make these networks safe. Announcements are
>   not authenticated, so a device can still interfere with discovery, for
>   example by making a computer look offline or by flooding the **Computers
>   waiting to be added** section with cards; this is denial of service, not control. Use
>   RoamKey only on a network you trust. Where you cannot, turn on **Ask before
>   joining a host**, close the cards (**Don’t Add**) of computers you do not recognize, and
>   delete one in Settings (Outgoing Connections) if it was added by mistake.
>
> Deleting is not permanent, and it withdraws the addition. The host forgets
> that you deleted a computer when you press **Discover** or make this computer
> the host again; a restart does not bring it back. If that device is still
> announcing that it belongs to you, it appears again under **Computers
> waiting to be added** and has to be added again.

## OS Support

Most current desktop environments and operating systems are fully supported, this includes
- GNOME >= 45
- KDE Plasma >= 6.1
- Most wlroots based compositors, including Sway (>= 1.8), Hyprland and Wayfire
- Windows
- MacOS


### Caveats / Known Issues

> [!Important]
> - **X11** currently only has support for input emulation, i.e. can only be used on the receiving end.
>
> - **Sway / wlroots**: Wlroots based compositors without libei support on the receiving end currently do not handle modifier events on the client side.
> This results in CTRL / SHIFT / ALT / SUPER keys not working with a sending device that is NOT using the `layer-shell` backend
>
> - **Wayfire**: If you are using [Wayfire](https://github.com/WayfireWM/wayfire), make sure to use a recent version (must be newer than October 23rd) and **add `shortcuts-inhibit` to the list of plugins in your wayfire config!**
> Otherwise input capture will not work.
>
> - **Windows**: The mouse cursor will be invisible when sending input to a Windows system if
> there is no real mouse connected to the machine.
>
> - **Arranging computers**:
>   - Dragging files from one controlled computer to another controlled computer
>     is not supported; copy and paste instead. Dragging files from the host
>     through one computer to a farther one has not been verified.
>   - While a mouse button is held down (for example while selecting text or
>     dragging a window), the pointer does not move from one controlled computer
>     to the next; it stays inside the screen edge of the first. Release the
>     button and push again. A file drag that starts on the host is the
>     exception.
>   - A computer running a version from before the arrangement canvas works as
>     before: it can only be entered when it sits right next to the host, it
>     cannot be used as a way through to another computer, it has no **Identify**
>     and cannot take over or be taken over as host.
>   - Not tested on Linux yet: the canvas, crossing several computers and the
>     wallpaper tiles may not work there as described.
>   - Wallpapers on external or network disks, in the Desktop, Documents or
>     Downloads folders or in iCloud are not read (this avoids a macOS permission
>     prompt); the tile shows a colour of its own instead.
>   - Edit the `[arrangement]` table by hand only while RoamKey is not running.
>     A change made while it runs does not take effect and is overwritten the
>     next time RoamKey saves the arrangement.

For more detailed information about os support see [Detailed OS Support](#detailed-os-support)

### Android & IOS

A proof of concept for an Android / IOS Application by [rohitsangwan01](https://github.com/rohitsangwan01) can be found [here](https://github.com/rohitsangwan01/lan-mouse-mobile).
It can be used as a remote control for any device supported by RoamKey.

## Installation

Installers for macOS and Windows are on the
[releases page](https://github.com/xanto-ai/roamkey/releases). RoamKey is not yet
packaged in distribution repositories (Arch, Fedora, nixpkgs), so on Linux build
it from source or use the Nix flake.

Later versions install themselves, see [Updates](#updates). Versions up to 0.19.2
cannot: quit RoamKey, install the new version over the old one, and do the same on
your other computers; settings, connections and authorizations are kept.

<details>
    <summary>Nix (flake)</summary>

- flake: [README.md](../nix/README.md)
</details>

<details>
    <summary>MacOS</summary>

- Download the `.dmg` from the [releases page](https://github.com/xanto-ai/roamkey/releases). It needs Apple silicon and macOS 15 or later; on an Intel Mac, build from source
- Open the `.dmg` and drag `RoamKey.app` into `Applications`
- Launch the app — release builds are signed with a Developer ID and notarized by Apple, so it opens with no Gatekeeper prompt
- Use the menu bar item to open the RoamKey window or quit RoamKey. Bundled macOS builds run as a menu bar app and do not keep a Dock icon visible.
- Grant the system permissions RoamKey needs. When Accessibility is not allowed yet, a **Set Up RoamKey** window opens: it lists Accessibility and Input Monitoring with their current status and an **Open Settings** button for each that jumps to the matching System Settings pane. The window refreshes by itself, and once everything is allowed RoamKey restarts on its own. A copy that is not running from an `.app` bundle (a development build) asks you to quit and reopen it instead. If Accessibility is on but Input Monitoring still reads "not allowed" after about ten seconds, the window offers a **Restart RoamKey** button; Accessibility alone is enough for RoamKey to work. Closing the window early is fine: the next launch checks again and shows it again while Accessibility is still missing.
- While this Mac is controlling a peer, RoamKey automatically keeps macOS from starting the idle screen saver or turning off the display. The keep-awake assertion ends as soon as the cursor returns to this Mac.
- Virtual displays, such as the one a remote-control program adds next to your monitor, are left out: the pointer does not enter or leave through them, because it could not be seen there. AirPlay displays count as usual, and so does a virtual display that is mirrored or is the only one the Mac has.
- If the Mac nevertheless locks after a controlled peer sleeps or disconnects, RoamKey releases capture and shows confirmed recovery status on that peer. Use the keyboard physically attached to the Mac: Shift is a harmless wake key, then wait for the status; type the Mac password only while the peer still reports **locked**. The dialog has no password field, and RoamKey never reads or transports the password. If status becomes **unavailable**, switch the monitor to the Mac or use Touch ID, Apple Watch, or your hardware input switch instead.
- After entering the password, RoamKey checks the macOS screen state again and re-enables its input event tap if the unlock notification was missed. If a controlled Mac still stays locked, quit and reopen RoamKey on that Mac once, then retry the crossing.
- Moving the pointer onto a Mac whose display is asleep turns the display on; the pointer appears once it is lit, usually within a few seconds. This also works while that Mac shows its lock screen. It cannot work before the first login after a restart, because RoamKey only starts with your user session.
- If a computer does not answer, the mouse and keyboard return to the host after 5 seconds, and that edge stays closed for another 2 seconds so you can move away. Check that the other computer is logged in and that RoamKey has its permissions there.

</details>

<details>
    <summary>Windows</summary>

- Download the `-setup.exe` from the [releases page](https://github.com/xanto-ai/roamkey/releases) and run it. It needs 64-bit Windows 10 or later, installs for the current user into `%LOCALAPPDATA%\Programs\RoamKey` and needs no administrator rights
- Start RoamKey from the last page of the installer or the Start menu
- Running a newer installer replaces the installed version, closing RoamKey first. Uninstalling keeps your settings

**Notification area.** Closing the RoamKey window does not quit RoamKey — it
hides to the notification area (the "system tray") and keeps sharing input.

- Left-click the tray icon to show or hide the RoamKey window
- Right-click it for **Open RoamKey** / **Quit RoamKey**
- Quitting from that menu is the only thing that stops input sharing

Windows 11 files new tray icons into the overflow flyout (the `^` chevron) by
default. Drag the RoamKey icon out of the flyout and onto the taskbar to keep
it visible, or find it under Settings → Personalization → Taskbar → Other system
tray icons.

**Start with Windows.** RoamKey registers itself to start when you sign in (see
[Launch at Login](#launch-at-login)); there is nothing to set up by hand.

**Windows Firewall.** When RoamKey starts and the firewall has no rule for this
program yet, it asks once for administrator confirmation and adds an inbound
rule that allows `roamkey.exe` for TCP and UDP. If you decline, RoamKey does not
ask again; run `roamkey firewall` from an elevated prompt to add the rule later
(`roamkey firewall --remove` deletes it, `--dry-run` prints the commands).

**Command line.** `roamkey.exe` is a GUI application, so it prints to the
terminal only when you give it something to do — `roamkey.exe cli list`,
`roamkey.exe --help`, `roamkey.exe daemon`. A plain `roamkey.exe` typed at a
prompt stays silent and detached, so closing that terminal will not take the app
with it; set `ROAMKEY_LOG_LEVEL` (e.g. `debug`) to make a GUI launch log to the
terminal anyway. As with any Windows GUI program, the prompt returns immediately
rather than waiting for the command to finish.

Crashes are recorded either way, at
`%LOCALAPPDATA%\RoamKey\logs\panic.log`.

</details>


<details>
    <summary>Manual Installation</summary>

First make sure to [install the necessary dependencies](#dependencies--compiling-from-source).

Installers for Windows and macOS, which include the dependencies, are available in the [releases section](https://github.com/xanto-ai/roamkey/releases).

Alternatively, the `roamkey` binary can be compiled from source (see below).

### Installing desktop file, app icon and firewall rules (optional)
```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

Instead of downloading from the releases, the `roamkey` binary
can be easily compiled via cargo or nix:

### Compiling and installing manually:
```sh
# compile in release mode
cargo build --release

# install roamkey
sudo cp target/release/roamkey /usr/local/bin/
```

### Compiling and installing via cargo:
```sh
# will end up in ~/.cargo/bin
cargo install --git https://github.com/xanto-ai/roamkey
```

### Compiling and installing via nix:
```sh
# you can find the executable in result/bin/roamkey
nix-build
```
### Conditional compilation
Support for other platforms is omitted automatically based on the active
rust toolchain.

Additionally, available backends and frontends can be configured manually via
[cargo features](https://doc.rust-lang.org/cargo/reference/features.html).

E.g. if only support for sway is needed, the following command produces
an executable with support for only the `layer-shell` capture backend
and `wlroots` emulation backend:
```sh
cargo build --no-default-features --features layer_shell_capture,wlroots_emulation
```
For a detailed list of available features, checkout the [Cargo.toml](../Cargo.toml)
</details>



## Development

### Git pre-commit hook

This repository includes a local git hooks directory `.githooks/` with a `pre-commit` script that enforces formatting, lints, and tests before allowing a commit.  It is optional to enable it, but it will prevent you from committing code with failing unit tests or that needs clippy/fmt fixes. To enable the hook locally:

1. Make the hook executable:

```sh
chmod +x .githooks/pre-commit
```

2. Point git to the hooks directory (one-time per clone):

```sh
git config core.hooksPath .githooks
```

The `pre-commit` script runs `cargo fmt --all` (and fails if files were modified), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.

### Dependencies & Compiling from Source
<details>
    <summary>MacOS</summary>

```sh
# Install dependencies
brew install libadwaita pkg-config imagemagick
cargo install cargo-bundle
# Create the macOS icon file
scripts/makeicns.sh
# Create the .app bundle
cargo bundle
# Copy all dynamic libraries into the bundle, and update the bundle to find them there
scripts/copy-macos-dylib.sh
```
</details>

<details>
    <summary>Ubuntu and derivatives</summary>

```sh
sudo apt install libadwaita-1-dev libgtk-4-dev libx11-dev libxtst-dev
```
</details>

<details>
    <summary>Arch and derivatives</summary>

```sh
sudo pacman -S libadwaita gtk libx11 libxtst
```
</details>

<details>
    <summary>Fedora and derivatives</summary>

```sh
sudo dnf install libadwaita-devel libXtst-devel libX11-devel
```
</details>
<details>
    <summary>Nix</summary>

```sh
nix-shell .
```
</details>
<details>
    <summary>Nix (flake)</summary>

```sh
nix develop
```
</details>

<details>
    <summary>Windows</summary>

- First install [Rust](https://www.rust-lang.org/tools/install).

- Then follow the instructions at [gtk-rs.org](https://gtk-rs.org/gtk4-rs/stable/latest/book/installation_windows.html)

*TLDR:*

Build gtk from source

- The following commands should be run in an **admin power shell** instance:
```sh
# install chocolatey
Set-ExecutionPolicy Bypass -Scope Process -Force; iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))

# install gvsbuild dependencies
choco install python git msys2 visualstudio2022-workload-vctools
```

- The following commands should be run in a **regular power shell** instance:

```sh
# install gvsbuild with python
python -m pip install --user pipx
python -m pipx ensurepath
```

- Relaunch your powershell instance so the changes in the environment are reflected.
```sh
pipx install gvsbuild

# build gtk + libadwaita
gvsbuild build gtk4 libadwaita librsvg adwaita-icon-theme
```

- **Make sure to add the directory** `C:\gtk-build\gtk\x64\release\bin`
to the `PATH` environment variable. Otherwise the project will fail to build.

To avoid building GTK from source, it is possible to disable
the gtk frontend (see conditional compilation).
</details>

## Usage
<details>
    <summary>Gtk Frontend</summary>

By default the gtk frontend will open when running `roamkey`. See
[Getting Started](#getting-started) for the steps: open RoamKey on every
computer, press **Make This the Host** on the one with the keyboard and mouse,
and the other computers appear as cards in the **Computers waiting to be
added** section; drag each one you recognize into the arrangement to connect it.

If discovery cannot find a computer, add it by IP address in **Settings** (see
[Adding a computer by IP address](#adding-a-computer-by-ip-address)).
Authorized fingerprints can be persisted using the configuration file (see
[Configuration](#configuration)).

If a device still does not show up, make sure you have UDP port `4252` (or the one selected) opened up in your firewall. Copying files between devices also needs the same port number open for TCP. Automatic discovery additionally needs multicast (mDNS) to pass on the local network. On Windows RoamKey adds the firewall rule itself (see Windows Firewall); on Linux, `sudo roamkey firewall` opens the UDP port with ufw or firewalld, and prints the command to run for nftables or iptables. It does not open TCP; allow the same port number over TCP yourself for text longer than about 4 KB.
</details>

<details>
    <summary>Command Line Interface</summary>

The cli interface can be accessed by passing `cli` as a commandline argument.
Use
```sh
roamkey cli help
```
 to list the available commands and
```sh
roamkey cli <cmd> help
```
for information on how to use a specific command.

</details>

<details>
    <summary>Daemon Mode</summary>

RoamKey can be launched in daemon mode to keep it running in the background (e.g. for use in a systemd-service).

To do so, use the `daemon` subcommand:

```sh
roamkey daemon
```
</details>

## Logs

RoamKey always writes its log to a file as well as to stderr, so there is a record to inspect even when the app was started from the Dock, Finder, a login item or the Start menu (where stderr is discarded):

| OS | Directory |
|---|---|
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

The background service writes `roamkey.log` and the GUI writes `roamkey-gui.log`. Each file rotates at 20 MiB, keeping three older generations (`roamkey.log.1` is the newest), so the logs never use more than about 160 MiB in total. Crashes still go to `panic.log` in the same directory.

- `ROAMKEY_LOG_LEVEL` sets the filter (`env_logger` syntax). The default is `info`, plus `debug` for the edge-crossing and handover code (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` turns the file off and logs to stderr only.

## Updates

RoamKey looks for a new version when it starts and once a day, and shows what it
found in its window. If no window is open, you get one system notification per
version. Nothing is downloaded or installed until you click.

**One click for all computers.** Start the update on the host. The window lists every
computer first and says which ones will be updated and which will not:

1. Each computer downloads the new version itself and checks it. The mouse, the
   keyboard, the clipboard and file transfers keep working meanwhile.
2. When all of them are ready, and no files are being transferred, a countdown of
   10 seconds starts. You can cancel until it ends.
3. All computers install the new version, open RoamKey again and reconnect.

If a computer cannot get ready, nothing is installed and you choose: try again, update
the others first, or cancel. A computer that was off is not updated; when it is back,
the host offers to update it. A controlled computer sends you to its host while that
host is connected, and can update itself when it is not. A computer that belongs to
no group updates only itself.

**If something goes wrong,** the old version stays or comes back: a new version that
does not start within 40 seconds is replaced by the previous one, and the window says
which computer was not updated and why.

| Not updated by itself | What to do |
|---|---|
| Version 0.19.2 or older | Install the new version over it once |
| Windows with version 0.19.3, whose program was not signed | Install the new version over it once |
| Linux | RoamKey tells you about the new version; build it from source again |
| macOS: opened from the disk image, or in a folder you cannot change | Move RoamKey to Applications |
| Windows: not installed with the installer | Run the installer |
| A computer without internet access | Install the new version over the old one |

**What RoamKey connects to.** Everything between your computers stays on the local
network. For updates RoamKey uses the internet:

- Looking for a new version asks `github.com`, `gitee.com` and `roamkey.ai` for one small
  file, all at once, and uses the first valid answer. The request says "RoamKey" and
  nothing about you: no computer name, no version, no identifier. Like any web server,
  each sees the network address the request comes from.
- Clicking the update downloads the installer from an address named in that file: GitHub
  or `gitee.com`. RoamKey measures which is faster and changes to the other one if it
  stops answering. Other download sites may be added.

You do not choose between GitHub and Gitee; one of them being reachable is enough. Up to
version 0.19.5, looking for a new version did not ask Gitee, so a computer that cannot
reach GitHub needs the next version installed by hand once.

The proxy set in the system is used, if there is one.

Turn the daily check off with **Check for new versions automatically** in Settings, or
with `update_check = false` in `config.toml`. **Check Now** still works.

**What RoamKey installs.** The file about new versions has to be signed with the RoamKey
release key, the installer has to match the checksum in it, and the program in the
installer has to be signed by the publisher of the version you are running. An older
version is never installed. A computer follows only its own host, which can name a
version but neither an address nor a file.

## Launch at Login

RoamKey starts in the background when you sign in, so a machine that is only
controlled is ready after a reboot without anyone opening the app. It starts
with `--hidden`: no main window, only the menu bar or tray icon. On macOS the
**Set Up RoamKey** window still appears if a system permission is
missing.

It is on by default. Turn it off with **Launch at login** in the settings
window's General section, or with `launch_at_login = false` in `config.toml`.
On every start the background service compares the login item with the setting
and the current program path, and corrects the item if the app was moved.

The Flatpak build does not register itself to start at login, because the
sandbox hides its config directory and program path from the desktop; use your
desktop environment's own autostart settings if you want it. If you edit
`launch_at_login` to `false` in `config.toml` by hand, the login item is only
removed the next time RoamKey starts (the switch in the settings window takes
effect immediately). On Windows, when the program path contains non-ASCII
characters (for example a Chinese user name), RoamKey cannot reliably read the
output of `reg` and `netsh`, so it rewrites the login item on every start and
the one-time firewall prompt may appear again even though the rule exists;
everything keeps working.

| OS | Where the login item lives |
|---|---|
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, which opens the `.app` bundle with `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Value `RoamKey` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, running `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (default `~/.config/autostart/`), running `roamkey --hidden` |

A copy run from a source checkout (a program path below a `target` directory,
or on macOS anywhere outside an `.app` bundle) is never registered.

`--hidden` works on any launch (`roamkey --hidden`), and the environment
variable `ROAMKEY_HIDDEN` still has the same effect. On Windows, if the tray
icon cannot be created the main window is shown anyway, so the app stays
reachable. The background service ignores the flag.

## Upgrading from the previous version

Connections and authorizations you already have keep working, and nothing has to
be set up again. RoamKey picks the screen from what the configuration contains:

- A computer with outgoing connections opens as a **host**, even if it also has
  authorized incoming computers.
- A computer with only incoming authorizations opens as **controlled**.
- A computer with neither opens on the home screen.

An authorized computer counts as a host this computer already belongs to: it
reconnects without asking, and any other host has to ask you first. When such a
host shows up, connects, and announces itself as a host, RoamKey records it as
the host of this computer.

A host now actively keeps a connection to every enabled connection, including
those you added by hand (before, the connection was made when the pointer first
moved to that side). Every tile therefore shows an accurate connected or offline
state. A computer that is not the host behaves as before.

Going back to an older version is possible. The older version ignores the new
configuration keys and reads the file as usual, but as soon as it saves the
configuration it drops them. If you upgrade again afterwards, the role is worked
out again from the content and the recorded fingerprints on connections are
learned again. The keys are described in [DOC.md](../DOC.md).

### Upgrading from the version without the arrangement canvas

Nothing has to be set up again. The first time a host starts, RoamKey builds the
arrangement from what is there: the host sits in the middle, and each connection
goes to the cell on the side it had (`position`); if two connections had the
same side, the second one is placed automatically. The arrangement is saved at
once. Connections that already exist count as added, so they connect without
being dragged in. Computers you had dismissed but not added are asked about again
once, because that choice used to be kept only while RoamKey ran.

RoamKey keeps writing `position` as the side next to the host (and leaves it
unchanged for a computer that is not next to the host), so a version without the
canvas still finds the computers that touch the host on the sides they were
on. Going back to such a version has these consequences:

- Computers that do not touch the host cannot be placed there. Each one shows
  up on the side where it last touched the host, possibly on top of another
  computer, and only one of two computers on the same side is switched on. The
  `[arrangement]` table and the other new keys are ignored, and are lost as
  soon as the older version saves the configuration; when you upgrade again,
  the arrangement is built again from `position` as above, so computers that
  were further out have to be moved again.
- If you go back to a version that already had **Allow** and **Ignore** but not
  the canvas, computers you ignored are asked about again after a restart, and
  computers that came along in a change of host and had not connected yet show
  "Waiting for you to allow it".

## Upgrading from Mousehop

RoamKey keeps its settings in `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\`
on Windows), where the previous release, Mousehop, used the `mousehop` directory.
On start, if RoamKey has no configuration of its own yet — there is no
`roamkey.pem`, and `config.toml` is missing or empty — and the Mousehop
directory exists, RoamKey copies Mousehop's `config.toml` and its certificate
(renamed to `roamkey.pem`) over. The Mousehop directory is left untouched. If
the copy fails, the partial files are removed and the import is tried again on
the next start. Nothing is imported when you pass `--config`, or when RoamKey
already has a certificate or a non-empty `config.toml`.

Because the certificate is carried over, the fingerprint stays the same, and
connections and authorizations keep the settings they had (see
[Sharing defaults](#sharing-defaults)).

> [!Important]
> RoamKey and Mousehop use different protocol identifiers and **cannot connect
> to each other**. Replace RoamKey on all of your computers together.

## Systemd Service

In order to start roamkey with a graphical session automatically,
the [systemd-service](../service/roamkey.service) can be used:

Copy the file to `~/.config/systemd/user/` and enable the service:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Choosing **Quit RoamKey** from the Linux tray stops the running user service
without disabling it. An enabled service therefore starts automatically again
with the next graphical session.

> [!Important]
> Make sure to point `ExecStart=/usr/bin/roamkey daemon` to the actual `roamkey` binary (in case it is not under `/usr/bin`, e.g. when installed manually.


## Configuration
To automatically load clients on startup, the file `$XDG_CONFIG_HOME/roamkey/config.toml` is parsed.
`$XDG_CONFIG_HOME` defaults to `~/.config/`.

To create this file you can copy the following example config:

### Example config
> [!TIP]
> key symbols in the release bind are named according
> to their names in [input-event/src/scancode.rs#L172](../input-event/src/scancode.rs#L176).
> This is bound to change

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# look for a new version once a day (defaults to true; only false is written)
# update_check = false

# a version you do not want to be reminded of; a later one is announced again
# update_skip = "0.20.0"

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "iridium"

# define a client on the right side with host name "iridium"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "iridium"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.178.156"]

# define a client on the left side with IP address 192.168.178.189
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "thorium"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

Where `left` can be either `left`, `right`, `top` or `bottom`.

The arrangement made on the canvas is saved in an `[arrangement]` table with one
`[[arrangement.cell]]` per computer (`fp`, `x`, `y`, `name`, `os`); the host is
at `x = 0, y = 0`. RoamKey rewrites it whenever the arrangement changes, and
every computer keeps its own copy, which the host refreshes. Do not edit it
while RoamKey runs: such a change does not take effect and is overwritten.

RoamKey also writes a few keys on its own once you use the host and join
features: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`,
`dismissed`, `discover_round`, `declined_rounds`, `handover_to`,
`handover_approved` and the `[arrangement]` table at the top level, and
`fingerprint`, `managed`, `entered` and `cell` on connections it created.
You normally do not write these by hand; they are described in
[DOC.md](../DOC.md#roles-and-joining-configuration-keys).

### Sharing defaults

Every connection has four sharing switches. Clipboard text and files are
separate: each direction has its own switch, per computer.

| Key | Where | Meaning |
|---|---|---|
| `clipboard_send` | `[[clients]]` | text you copy here goes to this computer |
| `clipboard_receive` | `[[clients]]` | text copied on this computer is applied here |
| `file_send` | `[[clients]]` | files you copy or drag here can go to this computer |
| `file_receive` | `[[clients]]` | files copied or dragged on this computer can arrive here |

The same four keys exist on each `[authorized_fingerprints."<fingerprint>"]`
entry, where `*_send` means "to this peer over its incoming connection" and
`*_receive` means "from this peer". See [Clipboard Sync](#clipboard-sync).

- **New connections.** A connection you add, and a computer you authorize, starts
  with all four switches on. The settings window shows them as **Share
  Clipboard With This Peer**, **Accept Clipboard From This Peer**, **Send
  files** and **Receive files**. Authorizing a computer that is already
  authorized only updates its name; its switches keep their values.
- **Existing entries.** An entry keeps the values it has in `config.toml`.
- **Hand-written files.** A missing clipboard key counts as off. A missing
  file key follows the clipboard key of the same entry (`file_send` follows
  `clipboard_send`, `file_receive` follows `clipboard_receive`). The first time
  RoamKey saves the file it writes both file keys out explicitly, true or
  false, so the file keys are independent from then on. The short
  `"<fingerprint>" = "name"` form of `authorized_fingerprints` has every switch off.

Turning a switch off takes effect at once and is kept across restarts.

### macOS Command as Control

On a Mac, each outgoing client has an optional **Use Command as
Control** switch. It is off by default and is useful when the peer runs
Windows or Linux: Command+C/V/A/Z arrives there as Ctrl+C/V/A/Z.

This is a one-way alias, not a swap. Physical Control continues to act
as Control, while Command no longer acts as the peer's Super/Windows
key for that client. The setting can also be enabled with
`command_as_ctrl = true` on the corresponding `[[clients]]` entry and
is ignored when roamkey is running on a non-macOS sender.

### Require a modifier to cross

Each outgoing client has an optional **Require Modifier to Cross** switch. When
enabled, moving into that client's configured edge does nothing unless the
selected modifier is currently held; with the modifier held, crossing behaves
exactly like automatic crossing. Either the left or right key works. On
backends that expose held-modifier state at the boundary, RoamKey checks it
before locking or hiding the pointer, so a blocked crossing rests at the local
OS edge without a grab/release delay. This preflight is skipped entirely while
the switch is off.

Choose Control, Alt/Option, Shift, or Super/Command/Windows in the GUI. The
equivalent `[[clients]]` settings are `require_crossing_modifier = true` and
`crossing_modifier = "control"`, `"alt"`, `"shift"`, or `"super"`. The
default is off, so existing clients retain automatic edge crossing.

### Multi-homed peers (interfaces, latency, locking)

A peer with more than one address — e.g. a laptop wired *and* on Wi-Fi
at the same time — advertises **every interface's** address over mDNS,
so roamkey discovers them all without you pinning anything. Simply
racing them and using whichever connects first can land on a slow Wi-Fi
path. The GUI's **Connection Address** dropdown lists every
candidate as `<ip> — Wired/Wi-Fi · <latency>` (the interface kind is
advertised by the peer; latency is a lightweight background probe), and
offers:

- **Auto**: race all candidates, biased toward the mDNS-advertised
  primary interface. Never switches by itself.
- **Fastest** (default): prefer the lowest-latency reachable candidate
  and stay on it (sticky). It only switches when the active path dies or
  another is *sustainedly and substantially* faster. Switching means
  reconnecting, and a reconnect throws the pointer back to this
  computer, so it holds off for an hour after the pointer last entered
  that peer (until the connection is replaced anyway) and switches at
  most once every five minutes per peer. Fully portable — works on any
  network with no configuration.
- **A specific address**: pin the connection to that IP **on the
  current network only**. The pin is sticky (no silent failover) and is
  scoped by a network fingerprint (the default-gateway MAC), so a pin
  set at home doesn't break connectivity on a different LAN — there,
  roamkey falls back to the base `mode`.

`mode` persists on the `[[clients]]` entry; per-network pins persist
under a `network_locks` table (keyed by network fingerprint, numeric
IPs only). Discovered addresses, latency, and interface labels are live
runtime state and are not persisted.

## Clipboard Sync

Bi-directional clipboard sync between paired peers: text and images everywhere, and files and folders on macOS and Windows (see [Copying files](#copying-files)). New connections have it on; each switch can be turned off per pair from the GUI or in `config.toml`.

Screenshots and other bitmap images copied to the system clipboard are normalized
to RGBA pixels, transferred over the same authenticated TLS connection used for
large text, and written back as an image on the receiving clipboard. This means
that a screenshot copied in WeChat or a screen capture tool can be pasted into
an image-aware app on another computer. Images are limited to 100 MiB of RGBA
data. Both computers must run a version with image clipboard support.

### Per-pair gates

Each direction is independently gated. Both ends must allow it for clipboard text to flow that way:

- **Outgoing**: `clipboard_send` on each `[[clients]]` entry — when true, copies on this device propagate to that peer.
- **Incoming**: `clipboard_receive` on each `[authorized_fingerprints]` entry — when true, clipboard text from that peer is applied to this device's clipboard.

Files have their own pair of switches, `file_send` and `file_receive`, in the same two places. Text is judged by the `clipboard_*` keys and files by the `file_*` keys, so turning files off leaves text sync running, and the other way round. Both ends are checked in each direction. A missing key in `config.toml` counts as off for the clipboard keys and follows the clipboard key for the file keys; see [Sharing defaults](#sharing-defaults) for the defaults of new connections.

### Clipboard from a controlled device (no reverse client needed)

A device that is only *controlled* (it has no `[[clients]]` entry for the controller) can still share its clipboard: copies travel back over the controller's existing incoming connection. This keeps a one-controller layout (e.g. a center machine driving left and right machines) instead of configuring every device as a client of every other one. Both ends allow it:

- **Controlled device**: `clipboard_send = true` on the controller's `[authorized_fingerprints]` entry (GUI: **Send Clipboard Back To This Peer**).
- **Controller**: `clipboard_receive = true` on that device's `[[clients]]` entry (GUI: **Accept Clipboard From This Peer**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "right-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

The controller applies the text and forwards it to its other clipboard peers, so all devices converge. Copies on the controlled device are only sent while the controller is connected; a copy made while disconnected is not queued.

### Copying files

Files and folders copied in Finder (macOS) or File Explorer (Windows), one or many and of any size, can be pasted on another device. File copying and dragging a file across the screen edge are governed by the per-pair **Send files** (`file_send`) and **Receive files** (`file_receive`) switches, which are independent of the clipboard text switches. Files route the same way as text, including through a controller that relays between two controlled devices.

Transfer is lazy: copying only announces the file list. The bytes move when you press **⌘V** (macOS) or **Ctrl+V** (Windows) on the receiving device.

On macOS, press ⌘V once in a Finder window or on the desktop and carry on with something else. RoamKey asks Finder which folder is open at that moment, downloads in the background and puts the files there, however long it takes. The first time, macOS asks whether RoamKey may control Finder. If you don't allow it, pasting in Finder works as in other apps, described below, except that this first time you press ⌘V once more (you can change it later in System Settings → Privacy & Security → Automation).

In any other app on macOS:

1. RoamKey holds back the ⌘V and downloads the files into `~/Library/Caches/RoamKey/received/`.
2. It puts them on the pasteboard as regular file URLs, then sends the ⌘V on to the app.
3. If the download takes longer than 15 seconds, it doesn't paste automatically, because you may be doing something else by then. It tells you when the files are ready; press ⌘V again to paste.

Windows works the same way with Ctrl+V: files are downloaded into `%LOCALAPPDATA%\RoamKey\Cache\received\`, put on the clipboard as a file list, and then Ctrl+V is sent on to the program.

On Windows, a download over 50 MB shows a notice when it starts, and so does a failure. On macOS a small window in the top right corner does this (see below). Failures are also written to the log.

Details:

- **Shortcut**: only plain ⌘V (macOS) or Ctrl+V (Windows) is held back. ⌘⇧V, Ctrl+Shift+V and Edit → Paste in a menu behave as usual.
- **Transport**: files go over TLS on **TCP**, on the same port number as the UDP input traffic (`4252` by default). The device that dials the input connection also opens the TCP connection, so no extra pairing is needed. The connection is authenticated with the same certificates; the server certificate must match the one seen on the live input session.
- **Relaying**: a device in the middle streams the files straight through without writing them to its disk.
- **Size and performance**: files are streamed in chunks, so their size doesn't affect memory use. Transfers run on their own threads, so input stays responsive during a large copy.
- **Received files**: the last two downloads stay in the cache until a restart, so pasting the same files again works without downloading them twice. Pasting in Finder on macOS leaves nothing in the cache and downloads again the next time.
- **Availability**: the source device must still be connected and still hold the copied files when you paste.
- **Platforms**: macOS and Windows support file transfer, in every combination. A peer announces this when it connects. Linux does not take part in file offers or drags, and neither does a Windows computer running a version from before this feature; keyboard, mouse and text clipboard work as usual.
- **Peers without file transfer**: the settings window greys out **Send files** and **Receive files** for such a peer and says "This peer doesn't support file transfer yet" (or "This device doesn't support file transfer yet" when this computer is the one that cannot). Dragging files towards a peer that cannot take them shows a notification (a macOS notification, or a tray balloon on Windows), and a file copy announced by a peer to a computer that cannot take files shows a note in the settings window. The switch values are not changed.

### Dragging files on macOS

Hold the left button on files or folders and cross the configured screen edge; a small icon with the name follows the pointer. Press Esc before letting go to cancel. The source files stay where they are and the clipboard is not touched.

- **Into a Finder window, a folder icon or the desktop**: let go and carry on. Clicking, typing, scrolling, switching apps or closing the window doesn't matter; the files appear there once they are complete. A name that already exists gets a number.
- **Into another app** (a browser upload area, a chat window) is **experimental**. The app needs the complete files, so they are handed over once all have arrived. If you click, type or scroll before that, they are not handed over but kept in `~/Library/Caches/RoamKey/drops/` for a day, and the transfer window offers to show them in Finder.

**The transfer window.** A transfer that takes more than a second shows up in the top right corner of the screen of the receiving Mac: what is coming, from which computer, how much has arrived, and a button to cancel. Several transfers can run at once, each with its own row; up to five rows are shown, those in progress first. It says where the files went and disappears after a few seconds; a failure stays until you close it. It belongs to RoamKey itself, so it doesn't depend on the notification settings of the Mac. The total size is only shown when pasting.

**Never half a file.** Files are collected in RoamKey's own cache first and only then moved to the folder, so a cancelled or broken transfer leaves nothing there. If the folder is deleted or renamed in the meantime, or its disk is full or unplugged, the files are kept in `~/Library/Caches/RoamKey/drops/` for a day, and the transfer window says so. For a folder on another disk this means that the startup disk needs enough free space as well, and that the files are copied once more at the end.

### Windows

File copying and dragging on Windows is new. It has been built and unit-tested, and the parts shared with macOS have been exercised there, but the Windows code has **not yet been run end to end on a real Windows desktop**. Expect rough edges and please report what you find.

- **Dragging**: select files or folders in File Explorer or on the desktop, hold the left button and cross the configured screen edge. A small icon with the name and count follows the pointer on the other computer. Let go over a File Explorer window or the desktop and the files are copied there; press Esc before letting go to cancel. The source files stay where they are and the clipboard is not touched. It works in both directions, between Windows and macOS and between two Windows computers.
- **Dropping into a program window** (a browser upload area, a chat window) is **experimental**. RoamKey hands the files over once they have all arrived, so keep the window and the pointer where you let go (within a few pixels): a new click, key press or scroll, a different window in front, or a pointer that has moved away cancels the hand-over. The files are then kept in `%LOCALAPPDATA%\RoamKey\Cache\drops\` and shown in File Explorer; folders there are cleaned up after a day. Programs running as administrator cannot be dropped into either. The same happens when you let go over the taskbar or another place that cannot take files.
- **File names**: names that Windows does not allow are changed on arrival (forbidden characters become `_`, reserved names such as `CON` get a `_`, trailing spaces and dots are removed, over-long names are shortened), and a name that already exists gets a number (`report (1).txt`). A notice lists what was renamed. If the final path would be longer than 259 characters the transfer fails and says so.
- **Symbolic links** (and junctions) are not transferred. A dragged folder that contains a link is not transferred at all and a notice says why; when pasting, the links are left out and the rest arrives with a notice.

### Windows limitations

- **Notices need the window or tray icon.** Windows notices are tray balloons shown by the RoamKey app. With only the background service running (`roamkey daemon`) they are not shown; the log only says that a notice was not shown, without its text.
- **Controlled folder access.** If Windows Security's *Controlled folder access* is turned on (it is off by default), Windows may block RoamKey from writing to the Desktop or Documents and show its own prompt. Not tested.
- **Explorer tabs and special places.** Dropping into a File Explorer window with tabs (Windows 11) works only when RoamKey can tell which tab is under the pointer; if it cannot, or if the window shows Home, This PC, a library, the Recycle Bin, search results or the inside of a zip, the files go to the receive folder (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) and are shown in File Explorer. Let go over a subfolder icon and the files go into the folder the window is showing, not into the subfolder. Icons dropped on the desktop are placed by Windows, not at the pointer.
- **Pointer must stay put for program windows** (see above); on macOS the pointer may be moved away after letting go, on Windows it may not.
- **Not next to the host.** Dragging files from a controlled computer that is not next to the host towards the host (the pointer would have to pass another controlled computer) is not supported, on any system. Copy and paste instead.
- **Slow first data.** A transfer that receives nothing for 30 seconds is treated as a lost connection (this now applies between Macs too); the first data of a transfer may take up to 2 minutes, to leave time for the system to ask for access. Files that exist only in the cloud (OneDrive, iCloud) and take longer than that to be downloaded by the system may be reported as a lost connection.
- **Large drops** on Windows show the "receiving" notice once 50 MB have arrived, without the total size.

### Limitations

- **Text and files only** (files on macOS and Windows only; see Platforms above). No images, RTF/HTML, or multi-format pasteboard.
- **Text up to 100 MiB** (UTF-8). Short text travels with the announcement itself; longer text is fetched right away by the other computer over the same encrypted TCP connection that files use, so both computers need a version with long-text support and the TCP port must be reachable. Long text follows only the `clipboard_*` switches, not the `file_*` ones. Text over the limit, a connected peer that is too old and a transfer that failed each show a notification; a slow transfer shows "receiving" and then "you can paste now". On Windows and Linux notifications need the RoamKey window process to be running; with only the daemon running they are not shown.
- **Long text is new.** It has been tested on macOS only so far, not yet on a real Windows or Linux computer.
- **Long text on Linux.** There is no cheap way to notice a change, so the clipboard is read in full twice a second while it holds long text; copying the same long text again does not send it again (copy something else in between); and the suppression list is checked after the text has been read, so don't switch away from a listed app right after copying a long text. On X11, programs may be unable to paste text larger than the X server's maximum request size (often around 16 MiB).
- **UTF-8 only**. Invalid byte sequences are rejected.
- Polling-based change detection (no native pasteboard event API exists on macOS), so very rapid recopies within a single poll tick may be coalesced.

### App-source suppression

A per-OS suppression list lets you mark applications whose clipboard contents must never propagate (password managers, sensitive editors, Apple Messages, etc.). The frontmost app at the moment of copy is checked against the host-OS slot of `clipboard_suppress_apps`:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Each machine reads/writes only the slot matching its own OS — the others round-trip untouched, so a single config can be shared across machines (dotfiles / Syncthing / etc.) without any one machine bleeding identifiers into the wrong section.

The GUI exposes this via **Clipboard Privacy → Manage**: a searchable picker of the apps currently running on this device (with name + icon), plus a list of currently-suppressed apps with one-click removal.

### Automatic suppression on macOS

In addition to the user list, macOS clipboards stamped with the [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) UTI (the community convention used by 1Password, Bitwarden, KeePassXC, and most modern password managers) are auto-suppressed without needing a manual entry.

### Loop prevention for 3+ peer fan-out

The wire frame carries the originator's TLS certificate fingerprint. The Service tracks `(originator_fp, content_hash)` for 1 second to prevent rebroadcast cycles in N-peer topologies (A→B→C won't echo back to A).

## Roadmap
- [x] Graphical frontend (gtk + libadwaita)
- [x] respect xdg-config-home for config file location.
- [x] IP Address switching
- [x] Liveness tracking Automatically ungrab mouse when client unreachable
- [x] Liveness tracking: Automatically release keys, when server offline
- [x] MacOS KeyCode Translation
- [x] Libei Input Capture
- [x] MacOS Input Capture
- [x] Windows Input Capture
- [x] Encryption
- [ ] X11 Input Capture
- [ ] Latency measurement and visualization
- [ ] Bandwidth usage measurement and visualization
- [x] Clipboard support (text, per-pair, with app-source suppression)
- [x] Clipboard file copy/paste (macOS and Windows, lazy transfer on paste)
- [x] Dragging files across the screen edge (macOS and Windows; Windows is new and not yet verified on a real desktop)
- [x] Screen arrangement canvas (drag to arrange, any number of computers, crossing several in a row, sharp wallpaper tiles that turn to frosted glass on hover)


## Detailed OS Support

In order to use a device for sending events, an **input-capture** backend is required, while receiving events requires
a supported **input-emulation** *and* **input-capture** backend.

A suitable backend is chosen automatically based on the active desktop environment / compositor.

The following sections detail the emulation and capture backends provided by roamkey and their support in desktop environments / operating systems.

### Input Emulation Support

| Desktop / Backend         | wlroots                  | libei                    | remote-desktop portal    | windows                  |   macos                                | x11                |
|---------------------------|--------------------------|--------------------------|--------------------------|--------------------------|----------------------------------------|--------------------|
| Wayland (wlroots)         | :heavy_check_mark:       |                          |                          |                          |                                        |                    |
| Wayland (KDE)             |                          | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |                    |
| Wayland (Gnome)           |                          | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |                    |
| Windows                   |                          |                          |                          | :heavy_check_mark:       |                                        |                    |
| MacOS                     |                          |                          |                          |                          |   :heavy_check_mark:                   |                    |
| X11                       |                          |                          |                          |                          |                                        | :heavy_check_mark: |

- `wlroots`: This backend makes use of the [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) and [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1) protocols and is supported by most wlroots based compositors.
- `libei`: This backend uses [libei](https://gitlab.freedesktop.org/libinput/libei) and is supported by GNOME >= 45 or KDE Plasma >= 6.1.
- `xdp`: This backend uses the [freedesktop remote-desktop-portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop) and is supported on GNOME and Plasma.
- `x11`: Backend for X11 sessions.
- `windows`: Backend for Windows.
- `macos`: Backend for MacOS.



### Input Capture Support

| Desktop / Backend         | layer-shell              | libei                    | windows                  |   macos                                | x11 |
|---------------------------|--------------------------|--------------------------|--------------------------|----------------------------------------|-----|
| Wayland (wlroots)         | :heavy_check_mark:       |                          |                          |                                        |     |
| Wayland (KDE)             | :heavy_check_mark:       | :heavy_check_mark:       |                          |                                        |     |
| Wayland (Gnome)           |                          | :heavy_check_mark:       |                          |                                        |     |
| Windows                   |                          |                          | :heavy_check_mark:       |                                        |     |
| MacOS                     |                          |                          |                          |   :heavy_check_mark:                   |     |
| X11                       |                          |                          |                          |                                        | WIP |

- `layer-shell`: This backend creates a single pixel wide window on the edges of Displays to capture the cursor using the [layer-shell protocol](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei`: This backend uses [libei](https://gitlab.freedesktop.org/libinput/libei) and is supported by GNOME >= 45 or KDE Plasma >= 6.1.
- Hyprland automatically prefers `layer-shell` capture because monitor hotplug can make its input-capture portal publish transient pointer barriers that tear down the EIS keyboard seat. An explicit backend selection still takes precedence.
- Current peers exchange their full logical monitor topology, allowing cross-screen entry, return tracking, and cursor warps to follow exposed edges in stepped or negative-origin multi-monitor layouts. Older peers continue to use rectangular display bounds.
- On layer-shell, local fallback returns explicitly place the cursor at the current display edge after releasing the pointer lock when the compositor supports virtual-pointer input. Other compositors use the pointer-lock position hint.
- `windows`: Backend for input capture on Windows.
- `macos`: Backend for input capture on MacOS.
- `x11`: TODO (not yet supported)
