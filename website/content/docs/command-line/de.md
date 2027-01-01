---
title: RoamKey über die Befehlszeile oder als Hintergrunddienst ausführen
description: Die roamkey-Befehle für das Fenster, die Befehlszeilenschnittstelle und den Daemon-Modus, die Firewall-Ports, den systemd-Dienst und den Speicherort der Protokolle.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über die Befehlszeile neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Mit `roamkey` öffnen Sie das Fenster. `roamkey cli` gibt Zugriff auf die Befehle der Befehlszeilenschnittstelle, und `roamkey daemon` hält RoamKey ohne Fenster im Hintergrund am Laufen, zum Beispiel als systemd-Dienst. RoamKey schreibt sein Protokoll immer in eine Datei, sodass es auch dann eine Aufzeichnung gibt, wenn es ohne Terminal gestartet wurde.

## Das Fenster öffnen

Standardmäßig öffnet sich die GTK-Oberfläche, wenn Sie `roamkey` ausführen. Die weiteren Schritte stehen unter [So richten Sie RoamKey ein](/docs/getting-started/): RoamKey auf jedem Computer öffnen, auf dem Computer mit Tastatur und Maus **Als Hauptcomputer festlegen** drücken und jeden Computer, den Sie kennen, aus dem Abschnitt **Computer, die aufs Hinzufügen warten** in die Anordnung ziehen.

Findet die Suche einen Computer nicht, fügen Sie ihn in den **Einstellungen** per IP-Adresse hinzu; siehe [Computer hinzufügen](/docs/adding-a-computer/#add-a-computer-by-ip-address). Autorisierte Fingerabdrücke lassen sich in der Konfigurationsdatei speichern; siehe [Die Konfigurationsdatei](/docs/configuration/).

Um ohne das Hauptfenster zu starten, führen Sie `roamkey --hidden` aus; siehe [Beim Anmelden starten](/docs/installation/#launch-at-login).

## Befehlszeilenschnittstelle

Übergeben Sie `cli` als Argument, um die Befehlszeilenschnittstelle zu erreichen. So listen Sie die verfügbaren Befehle auf:

```sh
roamkey cli help
```

![Drei in ein Terminal eingegebene Befehle: roamkey cli help, roamkey firewall und roamkey daemon](/media/terminal-commands.webp)

Hinweise zur Verwendung eines bestimmten Befehls erhalten Sie so:

```sh
roamkey cli <cmd> help
```

Für das Hinzufügen oder Ablehnen eines neuen Computers gibt es keine Entsprechung in der Befehlszeile; das geschieht im Fenster des Hauptcomputers.

Eine bekannte Einschränkung: Unter Windows kann ein mit `roamkey cli` gesendeter Befehl verloren gehen.

## Daemon-Modus

RoamKey kann im Daemon-Modus gestartet werden, damit es im Hintergrund weiterläuft, zum Beispiel in einem systemd-Dienst. Verwenden Sie den Unterbefehl `daemon`:

```sh
roamkey daemon
```

## Unter Windows

`roamkey.exe` ist eine GUI-Anwendung und gibt daher nur dann etwas im Terminal aus, wenn Sie ihr etwas zu tun geben: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Ein einfaches `roamkey.exe` an der Eingabeaufforderung bleibt still und abgekoppelt, sodass das Schließen dieses Terminals die App nicht mitnimmt. Setzen Sie `ROAMKEY_LOG_LEVEL` (zum Beispiel auf `debug`), damit auch ein GUI-Start im Terminal protokolliert.

Wie bei jedem Windows-GUI-Programm kehrt die Eingabeaufforderung sofort zurück und wartet nicht, bis der Befehl fertig ist.

Läuft nur `roamkey daemon`, werden keine Windows-Hinweise angezeigt, denn sie sind Tray-Ballons der RoamKey-App.

## Firewall und Ports

Wenn ein Computer trotzdem nicht erscheint, stellen Sie sicher, dass der UDP-Port `4252` (oder der von Ihnen gewählte) in Ihrer Firewall offen ist. Für das Kopieren von Dateien und langen Texten zwischen Computern muss dieselbe Portnummer auch für TCP offen sein. Die automatische Erkennung braucht zusätzlich, dass Multicast (mDNS) im lokalen Netzwerk durchkommt.

Unter Windows legt RoamKey die Firewall-Regel selbst an; siehe [RoamKey installieren](/docs/installation/#windows). Unter Linux führen Sie `sudo roamkey firewall` aus. Bei ufw oder firewalld fügt der Befehl die Regel selbst hinzu; bei nftables oder iptables gibt er den nötigen Befehl nur aus, und Sie führen ihn selbst aus. Er öffnet nur UDP. Geben Sie für lange Texte dieselbe Portnummer auch über TCP selbst frei.

## Systemd-Dienst

Um RoamKey automatisch mit einer grafischen Sitzung zu starten, verwenden Sie die [systemd-Dienstdatei](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) aus dem Quellcode. Kopieren Sie die Datei nach `~/.config/systemd/user/` und aktivieren Sie den Dienst:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Stellen Sie sicher, dass `ExecStart=/usr/bin/roamkey daemon` in der Datei auf die tatsächliche `roamkey`-Programmdatei zeigt. Ändern Sie es, wenn die Programmdatei nicht unter `/usr/bin` liegt, zum Beispiel wenn Sie sie von Hand installiert haben.

Wenn Sie im Linux-Tray **RoamKey beenden** wählen, wird der laufende Benutzerdienst gestoppt, ohne ihn zu deaktivieren. Ein aktivierter Dienst startet daher mit der nächsten grafischen Sitzung automatisch wieder.

## Protokolle

RoamKey schreibt sein Protokoll immer in eine Datei und auch nach stderr. So gibt es etwas zum Nachsehen, selbst wenn die App aus dem Dock, dem Finder, einem Anmeldeobjekt oder dem Startmenü gestartet wurde, wo stderr verworfen wird.

| System | Verzeichnis |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (Standard `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Der Hintergrunddienst schreibt `roamkey.log`, das Fenster schreibt `roamkey-gui.log`. Jede Datei wird bei 20 MiB rotiert und behält drei ältere Generationen (`roamkey.log.1` ist die neueste), sodass die Protokolle insgesamt nie mehr als etwa 160 MiB belegen. Abstürze gehen in `panic.log` im selben Verzeichnis; unter Windows ist das `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Zwei Umgebungsvariablen ändern das:

- `ROAMKEY_LOG_LEVEL` legt den Filter fest, in der Syntax von `env_logger`. Standard ist `info`, dazu `debug` für den Code, der das Überqueren eines Rands und die Übergabe behandelt (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` schaltet die Datei ab und protokolliert nur nach stderr.
