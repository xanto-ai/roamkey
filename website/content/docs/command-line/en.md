---
title: Run RoamKey from the command line or as a background service
description: The roamkey commands for the window, the command line interface and daemon mode, the firewall ports, the systemd service, and where the logs are.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: The title of this page about the command line, next to the RoamKey logo on a dark background
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Running `roamkey` opens the window. `roamkey cli` gives access to the commands of the command line interface, and `roamkey daemon` keeps RoamKey running in the background without a window, for example as a systemd service. RoamKey always writes its log to a file, so there is a record even when it was started without a terminal.

## Open the window

By default the GTK frontend opens when you run `roamkey`. The steps from there are in [How to set up RoamKey](/docs/getting-started/): open RoamKey on every computer, press **Make This the Host** on the one with the keyboard and mouse, and drag each computer you recognize from the **Computers waiting to be added** section into the arrangement.

If discovery cannot find a computer, add it by IP address in **Settings**; see [Add a computer](/docs/adding-a-computer/#add-a-computer-by-ip-address). Authorized fingerprints can be kept in the configuration file; see [The configuration file](/docs/configuration/).

To start without the main window, run `roamkey --hidden`; see [Launch at login](/docs/installation/#launch-at-login).

## Command line interface

Pass `cli` as an argument to reach the command line interface. To list the available commands:

```sh
roamkey cli help
```

![Three commands typed into a terminal: roamkey cli help, roamkey firewall and roamkey daemon](/media/terminal-commands.webp)

For information on how to use a specific command:

```sh
roamkey cli <cmd> help
```

There is no command-line equivalent of adding or dismissing a new computer; that is done in the host window.

A known limit: on Windows, a command sent with `roamkey cli` can get lost.

## Daemon mode

RoamKey can be launched in daemon mode to keep it running in the background, for example in a systemd service. Use the `daemon` subcommand:

```sh
roamkey daemon
```

## On Windows

`roamkey.exe` is a GUI application, so it prints to the terminal only when you give it something to do: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. A plain `roamkey.exe` typed at a prompt stays silent and detached, so closing that terminal does not take the app with it. Set `ROAMKEY_LOG_LEVEL` (for example to `debug`) to make a GUI launch log to the terminal anyway.

As with any Windows GUI program, the prompt returns immediately and does not wait for the command to finish.

With only `roamkey daemon` running, Windows notices are not shown, because they are tray balloons of the RoamKey app.

## Firewall and ports

If a computer still does not show up, make sure that UDP port `4252` (or the one you selected) is open in your firewall. Copying files and long text between computers also needs the same port number open for TCP. Automatic discovery additionally needs multicast (mDNS) to pass on the local network.

On Windows, RoamKey adds the firewall rule itself; see [Install RoamKey](/docs/installation/#windows). On Linux, run `sudo roamkey firewall`. With ufw or firewalld it adds the rule itself; with nftables or iptables it only prints the command, and you run it yourself. It opens UDP only. For long text, also allow the same port number over TCP yourself.

## Systemd service

To start RoamKey automatically with a graphical session, use the [systemd service file](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) from the source. Copy the file to `~/.config/systemd/user/` and enable the service:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Make sure that `ExecStart=/usr/bin/roamkey daemon` in the file points to the actual `roamkey` binary. Change it if the binary is not under `/usr/bin`, for example when you installed it by hand.

Choosing **Quit RoamKey** from the Linux tray stops the running user service without disabling it. An enabled service therefore starts again automatically with the next graphical session.

## Logs

RoamKey always writes its log to a file as well as to stderr. There is a record to inspect even when the app was started from the Dock, Finder, a login item or the Start menu, where stderr is discarded.

| System | Directory |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

The background service writes `roamkey.log` and the window writes `roamkey-gui.log`. Each file rotates at 20 MiB and keeps three older generations (`roamkey.log.1` is the newest), so the logs never use more than about 160 MiB in total. Crashes go to `panic.log` in the same directory; on Windows that is `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Two environment variables change this:

- `ROAMKEY_LOG_LEVEL` sets the filter, in `env_logger` syntax. The default is `info`, plus `debug` for the code that handles crossing an edge and handing over (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` turns the file off and logs to stderr only.
