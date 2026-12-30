# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- *(update)* RoamKey now looks for new versions on Gitee as well as on GitHub and uses whichever answers first. Until now only the installer could come from Gitee, so a computer that could not reach GitHub never learned about a new version. One of the two being reachable is now enough for the whole update; there is nothing to set. Versions up to 0.19.5 do not have this yet: where GitHub is blocked, install this version by hand once

### Fixed

- *(macos)* Shift, Control, Option and Command typed from another computer now look exactly like those of a keyboard on the controlled Mac. RoamKey used to send an extra event without a key code first and never said whether the left or the right key was held. In Windows App (Microsoft Remote Desktop) Shift+8 therefore arrived as 8, and Sogou and other input methods could miss a Shift tap that switches between Chinese and English, or take the right Shift for the left one. Caps Lock is one event with the new state, too. Install this version on the Mac you are typing on from the other computer

## [0.19.5] - 2026-12-29

### Fixed

- *(macos)* a Mac can be controlled again after its screen turned black and it asked for the password without having been restarted. macOS had restarted its display service; RoamKey's background process survived that without a connection to the screen and refused the pointer from then on, and neither quitting RoamKey nor installing a new version replaced it. The background process now ends together with the app that started it, and RoamKey replaces one that was left behind when it starts. Install this version on the computer you are moving to
- *(macos)* the pointer no longer lands on a virtual display, such as the one UU Remote adds next to the monitor, where clicks work but nothing can be seen. RoamKey uses only the real displays and AirPlay displays; a Mac without a monitor still uses its virtual one

## [0.19.4] - 2026-12-29

### Fixed

- *(macos)* re-enable the input event tap during the periodic unlock check when macOS misses the distributed unlock notification after a password unlock. This prevents a controlled Mac from staying locked after its screen is unlocked.
- *(macos)* a Mac whose display is asleep, for example behind its login or lock screen, turns the display on when you move the pointer onto it. Until now it refused the pointer without a display, but only input that follows the pointer would have turned the display on, so the pointer never appeared there. Install this version on the computer you are moving to
- *(input)* a computer that does not answer no longer keeps taking the mouse and keyboard away from the host: they return after 5 seconds at the latest, also when talking to an older version, and the edge does not grab the pointer again for 2 seconds, so you can move away. Install this version on the host
- *(input)* when the host was locked while controlling one computer and later while controlling another, the first one could keep treating the host as locked and refuse the pointer. Every computer that was told about the lock is now told about the unlock until it confirms
- *(macos)* crossings work again after the input capture was restarted while the Mac was locked
- *(windows)* the installed program and its uninstaller are signed again. In 0.19.3 only the installer was, so a Windows computer with 0.19.3 cannot update itself: install this version there by hand once

## [0.19.3] - 2026-12-28

### Added

- RoamKey tells you about a new version, and one click on the host updates all your computers: each one downloads and checks it while you keep working, then after a countdown of 10 seconds they restart together and reconnect. If a computer cannot get ready you decide what happens, and a new version that does not start is replaced by the old one again. Both macOS and Windows; Linux only tells you. This works from this version on, so it still has to be installed by hand on each computer
- RoamKey now uses the internet to look for new versions: once a day it asks github.com and roamkey.ai for one small file, without sending anything about you. Turn it off with **Check for new versions automatically** in the settings
- *(clipboard)* screenshots and other clipboard images now cross paired computers as images, including screenshots copied from WeChat. Image pixels use the authenticated TLS transfer channel and are checked before the receiving clipboard is changed. Both computers need this version

## [0.19.2] - 2026-12-25

### Added

- *(input)* key presses are no longer lost or doubled while controlling another computer over a poor connection: every key press and click is repeated until the other computer confirms it and is carried out in order, a hiccup of up to a second no longer hands the control back, and releasing a key that was lost on the way no longer leaves the next press swallowed. If the connection is down for more than 5 seconds, the mouse and keyboard return to the host and a notification says how many key presses did not arrive and for which computer; they are not typed afterwards by themselves. The shortcut that takes the mouse back always works. Both computers need this version
- *(clipboard)* text up to 100 MiB can be copied between computers; longer text is fetched over the same encrypted connection as files, notifications say when it is too long, the other computer is too old or it did not arrive, and "receiving" and "you can paste now" show during a slow transfer. Both computers need this version
- *(macos)* files arrive in the background: after dropping them into a Finder window or on the desktop, or pressing ⌘V once in Finder, you can carry on with something else and they appear in that folder when complete. For pasting, macOS asks once whether RoamKey may control Finder
- *(macos)* a small window shows what is arriving, from which computer and how far it is, with a button to cancel, and says where the files went or why they did not arrive. It no longer depends on the notification settings of another app

### Changed

- *(gtk)* a new computer is now added by dragging its card from **Computers waiting to be added** into the arrangement, and it lands where you let go; this replaces the **Allow** and **Ignore** buttons. Closing the card (**Don’t Add**) means not adding it, and the card's menu has **Add** for adding without dragging. The card looks like a tile on the canvas, with the computer's wallpaper, and a short animation shows the drag instead of a paragraph of text. Computers that have not accepted joining yet are no longer listed in the host window
- *(macos)* files dropped into another app but not handed over, because of a click, a key press or a scroll meanwhile, are kept for a day instead of being deleted

### Fixed

- *(input)* the pointer no longer gets stuck on a controlled Mac after the release of a right, middle or side mouse button was lost on the way: the release is repeated until it arrives. The log now says when the pointer stays inside because a mouse button is held
- *(macos)* files dropped into a Finder window were treated as dropped into an app on recent macOS versions, so touching the mouse or keyboard during the transfer lost them without a word
- *(macos)* files could not be put into a folder on an exFAT disk
- text longer than about 4 KB is no longer lost silently when copied to another computer
- *(gtk)* a computer can be dropped between two others on the arrangement canvas and goes in between them in one drag, the row making room; before, it swapped with one of the two and getting it in between took several drags. Dropping it on the middle of a tile still swaps the two

## [0.19.1] - 2026-12-23

### Fixed

- computers connect again by themselves after changing to another network or back: the change of address could go unannounced until RoamKey was restarted, so the host neither found the computer nor learned its new address
- a connection made before the upgrade to automatic discovery follows a computer whose host name changes with the network, and no longer takes the address of another computer that has the same name

## [0.19.0] - 2026-12-22

### Added

- *(gtk)* tiles show the computer's real wallpaper, sharp by default, and turn it into frosted glass while the pointer is on them; the same on the first screen and on a controlled computer's window. Until the picture arrives, or when it cannot be had, the tile keeps the colour blocks or the gradient
- *(wallpaper)* a host fetches a reduced copy of the wallpaper (longest side 640 pixels) from each connected computer over the encrypted connection; it stays in memory and is not part of the local network announcement. Both computers need this version
- *(wallpaper)* a wallpaper with a light and a dark version is shown in the one the desktop uses, and follows a switch between light and dark mode
- new app, tray and menu bar icon: a keycap split between two computers, with the pointer crossing the seam
- *(packaging)* the installers contain the license of RoamKey and those of the libraries they include

### Fixed

- an event to the window larger than the socket buffer is no longer cut short, and a window that stops reading is disconnected instead of holding up the others

## [0.18.1] - 2026-12-22

### Security

- the log file no longer records which keys are pressed while controlling another computer, nor the copied text

### Fixed

- copying longer text in Chinese and other non-Latin scripts no longer crashes the background service
- moving the pointer through a computer between two others no longer shows "disconnected" there each time
- *(macos)* signed packages can ask which app is in front, which the clipboard privacy list needs

## [0.18.0] - 2026-12-22

First release under the name RoamKey (漫键). Computers running an earlier
Mousehop or lan-mouse version need to be updated together.

### Added

- *(gtk)* one small first screen on every computer: its name and address, and a button to make it the host
- *(discovery)* the host finds the other computers by itself and asks to allow or ignore each new one
- *(gtk)* arrange the computers like displays, with their blurred wallpapers; any number of computers, on any side
- *(crossing)* move from one computer straight to the next, and hand the host role to another computer
- *(windows)* drag and paste files to and from Windows
- *(i18n)* the whole interface in 18 languages, switchable at any time
- *(packaging)* a Windows installer, and signed packages for macOS and Windows

### Changed

- clipboard sharing and file transfer are on from the start

### Fixed

- *(macos)* tell local input from remote-control input by its event source
- the background service no longer misses a stop signal while it is busy

## [0.17.1](https://github.com/jondkinney/mousehop/compare/v0.17.0...v0.17.1) - 2026-09-05

### Fixed

- *(layer-shell)* place fallback returns at the current display edge

## [0.17.0](https://github.com/jondkinney/mousehop/compare/v0.16.0...v0.17.0) - 2026-09-02

### Added

- *(crossing)* optionally require a per-client Control, Alt/Option, Shift, or Super/Command/Windows modifier to cross an edge

### Fixed

- *(crossing)* preflight an enabled crossing modifier before taking pointer ownership, avoiding repeated grab/release resistance at a blocked edge
- *(linux/tray)* stop the systemd user daemon on Quit without disabling automatic startup

## [0.16.0](https://github.com/jondkinney/mousehop/compare/v0.15.6...v0.16.0) - 2026-09-01

### Added

- *(recovery)* guide peers through macOS lock recovery

### Fixed

- *(input)* restore keyboard and topology-aware handoff
- *(libei)* reuse portal session for barrier updates

### Added

- *(macos/gtk)* report confirmed Mac lock state to the controlled peer, release capture, and show password-safe recovery guidance

## [0.15.6](https://github.com/jondkinney/mousehop/compare/v0.15.5...v0.15.6) - 2026-08-25

### Fixed

- *(macos)* prevent screen saver during outgoing capture

## [0.15.5](https://github.com/jondkinney/mousehop/compare/v0.15.4...v0.15.5) - 2026-08-25

### Fixed

- *(emulation/wlroots)* release keymap subscription

## [0.15.4](https://github.com/jondkinney/mousehop/compare/v0.15.3...v0.15.4) - 2026-08-24

### Added

- *(windows)* drop the console window, keep the command line
- *(gtk)* Windows notification-area icon with close-to-tray

## [0.15.3](https://github.com/jondkinney/mousehop/compare/v0.15.2...v0.15.3) - 2026-08-19

### Other

- *(emulation)* cache the display union used by warps

## [0.15.2](https://github.com/jondkinney/mousehop/compare/v0.15.1...v0.15.2) - 2026-08-19

### Fixed

- release a stale capture when capture is re-enabled
- *(linux)* always tear down the pointer lock in ungrab

## [0.15.1](https://github.com/jondkinney/mousehop/compare/v0.15.0...v0.15.1) - 2026-08-15

### Fixed

- *(emulation/macos)* warp to the right monitor
- *(emulation/windows)* warp to the right monitor

## [0.15.0](https://github.com/jondkinney/mousehop/compare/v0.14.4...v0.15.0) - 2026-08-15

### Added

- *(macos)* map Command to Control per peer

### Fixed

- *(cursor)* restore position on one-way return
- *(config)* persist deleting the last client
- *(macos)* keep accessibility grant flow responsive

## [0.14.4](https://github.com/jondkinney/mousehop/compare/v0.14.3...v0.14.4) - 2026-08-14

### Fixed

- *(macos)* bundle transitive dylib dependencies

## [0.14.3](https://github.com/jondkinney/mousehop/compare/v0.14.2...v0.14.3) - 2026-08-14

### Other

- unblock Windows checks
- Only recreate the capture session on device change under GNOME/mutter
- Wait for the previous EIS backend before recreating a capture session
- Map MOD5 (altgr) to CGEventFlagAlternate (option)

## [0.14.2](https://github.com/jondkinney/mousehop/compare/v0.14.1...v0.14.2) - 2026-06-18

### Added

- auto-restart the daemon if it crashes

### Fixed

- *(listen)* tolerate an already-evicted conn slot
- *(emulation/macos)* drop click when screen is locked

## [0.14.1](https://github.com/jondkinney/mousehop/compare/v0.14.0...v0.14.1) - 2026-06-10

### Fixed

- *(tray)* match the menu-bar/tray glyph to the app-icon mark
- *(capture/macos)* poll display bounds to catch clamshell changes

## [0.14.0](https://github.com/jondkinney/mousehop/compare/v0.13.4...v0.14.0) - 2026-06-07

### Added

- *(scroll)* drop forwarded macOS momentum on non-mac sinks
- *(scroll)* [**breaking**] stop a forwarded coast on a finger rest

## [0.13.4](https://github.com/jondkinney/mousehop/compare/v0.13.3...v0.13.4) - 2026-06-06

### Fixed

- *(capture/macos)* recompute display bounds from scratch each refresh

## [0.13.3](https://github.com/jondkinney/mousehop/compare/v0.13.2...v0.13.3) - 2026-06-05

### Added

- *(input)* match host key-repeat settings for forwarded keys

## [0.13.2](https://github.com/jondkinney/mousehop/compare/v0.13.1...v0.13.2) - 2026-06-05

### Fixed

- *(macos)* document the menu-bar template flatten step in bundle metadata

## [0.13.1](https://github.com/jondkinney/mousehop/compare/v0.13.0...v0.13.1) - 2026-06-04

### Fixed

- *(macos)* bundle the icon, menu-bar template, and LSUIElement plist

### Other

- Merge pull request #46 from jondkinney/fix/macos-bundle-resources

## [0.13.0](https://github.com/jondkinney/mousehop/compare/v0.12.0...v0.13.0) - 2026-06-04

### Added

- *(macos)* MOUSEHOP_DISABLE_TCC_WATCH to keep the daemon alive without an AX grant
- `mousehop firewall` subcommand to open the LAN port
- dual-homed peer connection support

### Fixed

- *(firewall)* re-include windows in the `s` helper's cfg gate
- *(firewall)* gate Linux-only helpers to silence dead-code on other targets

### Other

- *(latency)* skip the refused-connect probe on windows

## [0.12.0](https://github.com/jondkinney/mousehop/compare/v0.11.8...v0.12.0) - 2026-05-28

### Added

- *(gtk)* record the release shortcut from preferences
- *(gtk)* raise the existing prefs window on a second launch

## [0.11.8](https://github.com/jondkinney/mousehop/compare/v0.11.7...v0.11.8) - 2026-05-26

### Added

- *(gtk)* About preferences group with copyable build info
- *(macos)* wake-aware listener teardown for DTLS reconnect
- *(network)* IPv6 dual-stack support

## [0.11.7](https://github.com/jondkinney/mousehop/compare/v0.11.6...v0.11.7) - 2026-05-22

### Other

- Offload config file write to the blocking pool
- Harden Windows capture against hook freeze and loss
- Fix macOS capture dying on lock and input lag

## [0.11.6](https://github.com/jondkinney/mousehop/compare/v0.11.5...v0.11.6) - 2026-05-22

### Fixed

- *(emulation)* refresh display bounds when monitors change

## [0.11.5](https://github.com/jondkinney/mousehop/compare/v0.11.4...v0.11.5) - 2026-05-21

### Added

- *(gtk)* single-instance guard for the preferences GUI

### Other

- rename mousehop-app/ -> mousehop/ for package/folder alignment

## [0.11.4](https://github.com/jondkinney/mousehop/compare/v0.11.3...v0.11.4) - 2026-05-20

### Other

- move root crate into mousehop-app/ subdirectory ([#17](https://github.com/jondkinney/mousehop/pull/17))
