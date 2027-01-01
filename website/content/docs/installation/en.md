---
title: Install RoamKey on macOS, Windows and Linux, and upgrade it
description: Install RoamKey with the macOS or Windows installer or on Linux, set up permissions and the firewall, start it at login, and upgrade from older versions.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: The title of this page about installing and upgrading, next to the RoamKey logo on a dark background
product: 0.19.5
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Get the installer for macOS or Windows from the [download page](/download/) and run it. On Linux there is no package yet, so you build RoamKey from source. RoamKey does not update itself: to upgrade, quit it and install the new version over the old one, on every computer. Settings, connections and authorizations are kept.

## macOS

1. Download the `.dmg`. It needs Apple silicon and macOS 15 or later. On an Intel Mac, [build from source](/docs/building-from-source/).
2. Open the `.dmg` and drag `RoamKey.app` into `Applications`.
3. Launch the app. Release builds are signed with a Developer ID and notarized by Apple, so macOS opens the app without the warning it shows for apps from unidentified developers.
4. Grant the system permissions RoamKey needs. When Accessibility is not allowed yet, a **Set Up RoamKey** window opens. It lists Accessibility and Input Monitoring with their current status and an **Open Settings** button for each, which jumps to the matching pane of System Settings. The window refreshes by itself, and once everything is allowed RoamKey restarts on its own.

![The setup window on a Mac with the two permissions RoamKey asks for, Accessibility and Input Monitoring, both not allowed yet](/media/window-permissions.en.webp)

About the permissions:

- If Accessibility is on but Input Monitoring still reads "not allowed" after about ten seconds, the window offers a **Restart RoamKey** button. Accessibility alone is enough for RoamKey to work.
- Closing the window early is fine. The next launch checks again and shows the window again while Accessibility is still missing.
- The first time you paste files in Finder that were copied on another computer, macOS also asks whether RoamKey may control Finder; see [Copy and drag files](/docs/copying-files/#copy-and-paste).
- A development build, which does not run from an `.app` bundle, asks you to quit and reopen it instead of restarting by itself.

The installed app runs as a menu bar app and does not keep a Dock icon visible. Use the menu bar item to open the RoamKey window or to quit RoamKey.

### Screen saver and a locked Mac

While this Mac is controlling a peer, RoamKey keeps macOS from starting the idle screen saver or turning off the display. This ends as soon as the cursor returns to this Mac.

If the Mac nevertheless locks after a controlled peer sleeps or disconnects, RoamKey releases capture and shows the confirmed recovery status on that peer. Use the keyboard physically attached to the Mac: Shift is a harmless wake key. Then wait for the status, and type the Mac password only while the peer still reports **locked**. The dialog has no password field, and RoamKey never reads or transports the password. If the status becomes **unavailable**, switch the monitor to the Mac, or use Touch ID, Apple Watch or your hardware input switch instead.

## Windows

1. Download the `-setup.exe` and run it. It needs 64-bit Windows 10 or later, installs for the current user into `%LOCALAPPDATA%\Programs\RoamKey` and needs no administrator rights.
2. Start RoamKey from the last page of the installer or from the Start menu.

Running a newer installer replaces the installed version and closes RoamKey first. Uninstalling keeps your settings.

**Notification area.** Closing the RoamKey window does not quit RoamKey. It hides to the notification area (the "system tray") and keeps sharing input.

- Left-click the tray icon to show or hide the RoamKey window.
- Right-click it for **Open RoamKey** and **Quit RoamKey**. Quitting from that menu is the only thing that stops input sharing.
- Windows 11 puts new tray icons into the overflow flyout (the `^` chevron) by default. Drag the RoamKey icon out of the flyout onto the taskbar to keep it visible, or find it under Settings → Personalization → Taskbar → Other system tray icons.

**Windows Firewall.** When RoamKey starts and the firewall has no rule for this program yet, it asks once for administrator confirmation and adds an inbound rule that allows `roamkey.exe` for TCP and UDP. If you decline, RoamKey does not ask again. Run `roamkey firewall` from an elevated prompt to add the rule later; `roamkey firewall --remove` deletes it, and `--dry-run` prints the commands.

**Start with Windows.** RoamKey registers itself to start when you sign in; there is nothing to set up by hand. See [Launch at login](#launch-at-login).

## Linux

RoamKey is not yet packaged in distribution repositories (Arch, Fedora, nixpkgs). Build it from source, or use the Nix flake, which is described in the [flake README](https://github.com/xanto-ai/roamkey/blob/v0.19.5/nix/README.md). The steps are in [Build RoamKey from source](/docs/building-from-source/).

After building, the optional commands below install the program, the app icon, the desktop entry and a rule for firewalld. The rule covers UDP only; for long text, also allow the same port number over TCP yourself.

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
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Launch at login

RoamKey starts in the background when you sign in, so a machine that is only controlled is ready after a reboot without anyone opening the app. It starts with `--hidden`: no main window, only the menu bar or tray icon. On macOS the **Set Up RoamKey** window still appears if a system permission is missing.

It is on by default. Turn it off with **Launch at login** in the General section of the settings window, or with `launch_at_login = false` in `config.toml`. On every start the background service compares the login item with the setting and the current program path, and corrects the item if the app was moved.

![The General group of the Settings window: language, host name and port, certificate fingerprint and Launch at login](/media/window-general.en.webp)

| System | Where the login item lives |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, which opens the `.app` bundle with `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Value `RoamKey` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, running `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (default `~/.config/autostart/`), running `roamkey --hidden` |

Limits:

- The Flatpak build does not register itself to start at login, because the sandbox hides its config directory and program path from the desktop. Use the autostart settings of your desktop environment if you want it.
- If you set `launch_at_login` to `false` in `config.toml` by hand, the login item is removed only the next time RoamKey starts. The switch in the settings window takes effect immediately.
- On Windows, when the program path contains non-ASCII characters (for example a Chinese user name), RoamKey cannot reliably read the output of `reg` and `netsh`. It then rewrites the login item on every start, and the one-time firewall prompt may appear again even though the rule exists. Everything keeps working.
- A build run from a source checkout (a program path below a `target` directory, or on macOS anywhere outside an `.app` bundle) is never registered.

`--hidden` works on any launch (`roamkey --hidden`), and the environment variable `ROAMKEY_HIDDEN` has the same effect. On Windows, if the tray icon cannot be created, the main window is shown anyway, so the app stays reachable. The background service ignores the flag.

## Upgrade to a new version

RoamKey does not update itself. Quit it, install the new version over the old one, and do the same on your other computers. Use the same version on all computers.

### From a version with connections set up by hand

Connections and authorizations you already have keep working, and nothing has to be set up again. RoamKey picks the screen from what the configuration contains:

- A computer with outgoing connections opens as a **host**, even if it also has authorized incoming computers.
- A computer with only incoming authorizations opens as **controlled**.
- A computer with neither opens on the home screen.

An authorized computer counts as a host this computer already belongs to: it reconnects without asking, and any other host has to ask you first. When such a host shows up, connects and announces itself as a host, RoamKey records it as the host of this computer.

A host now actively keeps a connection to every enabled connection, including those you added by hand. Before, the connection was made when the pointer first moved to that side. Every tile therefore shows an accurate connected or offline state. A computer that is not the host behaves as before.

Going back to an older version is possible. The older version ignores the new configuration keys and reads the file as usual, but as soon as it saves the configuration it drops them. If you upgrade again afterwards, the role is worked out again from the content, and the recorded fingerprints on connections are learned again. The keys are described in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md).

### From a version without the arrangement canvas

Nothing has to be set up again. The first time a host starts, RoamKey builds the arrangement from what is there: the host sits in the middle, and each connection goes to the cell on the side it had (`position`). If two connections had the same side, the second one is placed automatically. The arrangement is saved at once.

Connections that already exist count as added, so they connect without being dragged in. Computers you had dismissed but not added are asked about again once, because that choice used to be kept only while RoamKey ran.

RoamKey keeps writing `position` as the side next to the host, and leaves it unchanged for a computer that is not next to the host. A version without the canvas therefore still finds the computers that touch the host on the sides they were on. Going back to such a version has these consequences:

- Computers that do not touch the host cannot be placed there. Each one shows up on the side where it last touched the host, possibly on top of another computer, and only one of two computers on the same side is switched on.
- The `[arrangement]` table and the other new keys are ignored, and are lost as soon as the older version saves the configuration. When you upgrade again, the arrangement is built again from `position` as above, so computers that were further out have to be moved again.
- If you go back to a version that asked about new computers with **Allow** and **Ignore** but did not have the canvas, computers you dismissed are asked about again after a restart. Computers that came along in a change of host and had not connected yet show "Waiting for you to allow it" there.

## Upgrading from Mousehop

RoamKey and Mousehop use different protocol identifiers and cannot connect to each other. Replace Mousehop with RoamKey on all of your computers together.

RoamKey keeps its settings in `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` on Windows). Mousehop, the previous release, used the `mousehop` directory. On start, RoamKey imports the Mousehop settings if two conditions are met:

- RoamKey has no configuration of its own yet: there is no `roamkey.pem`, and `config.toml` is missing or empty.
- The Mousehop directory exists.

RoamKey then copies Mousehop's `config.toml` and its certificate, renamed to `roamkey.pem`. The Mousehop directory is left untouched. If the copy fails, the partial files are removed and the import is tried again on the next start. Nothing is imported when you pass `--config`, or when RoamKey already has a certificate or a non-empty `config.toml`.

Because the certificate is carried over, the fingerprint stays the same, and connections and authorizations keep the settings they had. See [Sharing defaults](/docs/configuration/#sharing-defaults).
