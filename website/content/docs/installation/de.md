---
title: RoamKey unter macOS, Windows und Linux installieren und aktualisieren
description: RoamKey mit dem Installer für macOS oder Windows oder unter Linux installieren, Berechtigungen und Firewall einrichten, es beim Anmelden starten und von älteren Versionen aktualisieren.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieser Seite über Installation und Aktualisierung neben dem RoamKey-Logo auf dunklem Hintergrund
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Laden Sie den Installer für macOS oder Windows von der [Download-Seite](/download/) und führen Sie ihn aus. Unter Linux gibt es noch kein Paket, daher bauen Sie RoamKey aus dem Quellcode. RoamKey aktualisiert sich nicht selbst: Zum Aktualisieren beenden Sie es und installieren die neue Version über die alte, auf jedem Computer. Einstellungen, Verbindungen und Autorisierungen bleiben erhalten.

## macOS

1. Laden Sie die `.dmg` herunter. Sie braucht Apple Silicon und macOS 15 oder neuer. Auf einem Intel-Mac [bauen Sie aus dem Quellcode](/docs/building-from-source/).
2. Öffnen Sie die `.dmg` und ziehen Sie `RoamKey.app` in `Applications`.
3. Starten Sie die App. Release-Builds sind mit einer Developer ID signiert und von Apple notarisiert, sodass macOS die App ohne die Warnung öffnet, die es bei Apps unbekannter Entwickler zeigt.
4. Erteilen Sie die Systemberechtigungen, die RoamKey braucht. Ist „Bedienungshilfen“ noch nicht erlaubt, öffnet sich ein Fenster **RoamKey einrichten**. Es listet Bedienungshilfen und Eingabeüberwachung mit ihrem aktuellen Status auf, dazu je eine Schaltfläche **Einstellungen öffnen**, die zum passenden Bereich der Systemeinstellungen springt. Das Fenster aktualisiert sich selbst, und sobald alles erlaubt ist, startet RoamKey von selbst neu.

![Das Einrichtungsfenster auf einem Mac mit den beiden Berechtigungen, die RoamKey anfordert, „Bedienungshilfen“ und „Eingabeüberwachung“, beide noch nicht erlaubt](/media/window-permissions.en.webp)

Zu den Berechtigungen:

- Ist „Bedienungshilfen“ aktiviert, aber „Eingabeüberwachung“ steht nach etwa zehn Sekunden noch auf „Nicht erlaubt“, bietet das Fenster eine Schaltfläche **RoamKey neu starten** an. „Bedienungshilfen“ allein genügt, damit RoamKey funktioniert.
- Das Fenster vorzeitig zu schließen ist in Ordnung. Der nächste Start prüft erneut und zeigt das Fenster wieder, solange „Bedienungshilfen“ fehlt.
- Wenn Sie zum ersten Mal im Finder Dateien einfügen, die auf einem anderen Computer kopiert wurden, fragt macOS außerdem, ob RoamKey den Finder steuern darf; siehe [Dateien kopieren und ziehen](/docs/copying-files/#copy-and-paste).
- Ein Entwicklungs-Build, der nicht aus einem `.app`-Bundle läuft, bittet Sie, ihn zu beenden und wieder zu öffnen, statt selbst neu zu starten.

Die installierte App läuft als Menüleisten-App und zeigt kein Dock-Symbol an. Über den Eintrag in der Menüleiste öffnen Sie das RoamKey-Fenster oder beenden RoamKey.

### Bildschirmschoner und gesperrter Mac

Solange dieser Mac eine Gegenstelle steuert, hindert RoamKey macOS daran, den Bildschirmschoner im Leerlauf zu starten oder die Anzeige auszuschalten. Das endet, sobald der Zeiger zu diesem Mac zurückkehrt.

Sperrt sich der Mac trotzdem, nachdem eine gesteuerte Gegenstelle in den Ruhezustand gegangen ist oder die Verbindung getrennt hat, gibt RoamKey die Erfassung frei und zeigt auf dieser Gegenstelle den bestätigten Wiederherstellungsstatus. Verwenden Sie die Tastatur, die physisch am Mac angeschlossen ist: Umschalt ist eine harmlose Taste zum Aufwecken. Warten Sie dann auf den Status und geben Sie das Mac-Passwort nur ein, solange die Gegenstelle noch **gesperrt** meldet. Der Dialog hat kein Passwortfeld, und RoamKey liest oder überträgt das Passwort nie. Wird der Status **nicht verfügbar**, schalten Sie den Monitor auf den Mac um oder verwenden stattdessen Touch ID, Apple Watch oder Ihren Hardware-Eingabeumschalter.

## Windows

1. Laden Sie die Datei `-setup.exe` herunter und führen Sie sie aus. Sie braucht 64-Bit-Windows 10 oder neuer, installiert für den aktuellen Benutzer nach `%LOCALAPPDATA%\Programs\RoamKey` und braucht keine Administratorrechte.
2. Starten Sie RoamKey von der letzten Seite des Installers oder aus dem Startmenü.

Ein neuerer Installer ersetzt die installierte Version und schließt vorher RoamKey. Beim Deinstallieren bleiben Ihre Einstellungen erhalten.

**Infobereich.** Das Schließen des RoamKey-Fensters beendet RoamKey nicht. Es wird im Infobereich (dem „Systemtray“) ausgeblendet und teilt weiter Eingaben.

- Klicken Sie mit der linken Maustaste auf das Tray-Symbol, um das RoamKey-Fenster ein- oder auszublenden.
- Mit einem Rechtsklick erhalten Sie **RoamKey öffnen** und **RoamKey beenden**. Nur das Beenden über dieses Menü hält das Teilen der Eingaben an.
- Windows 11 legt neue Tray-Symbole standardmäßig in das Überlaufmenü (das Zeichen `^`). Ziehen Sie das RoamKey-Symbol aus dem Überlaufmenü auf die Taskleiste, damit es sichtbar bleibt, oder suchen Sie es unter Einstellungen → Personalisierung → Taskleiste → Weitere Symbole im Infobereich.

**Windows-Firewall.** Wenn RoamKey startet und die Firewall noch keine Regel für dieses Programm hat, bittet es einmal um Bestätigung als Administrator und fügt eine eingehende Regel hinzu, die `roamkey.exe` für TCP und UDP erlaubt. Lehnen Sie ab, fragt RoamKey nicht erneut. Führen Sie `roamkey firewall` in einer Eingabeaufforderung mit erhöhten Rechten aus, um die Regel später hinzuzufügen; `roamkey firewall --remove` löscht sie, und `--dry-run` gibt die Befehle aus.

**Mit Windows starten.** RoamKey trägt sich selbst ein, um beim Anmelden zu starten; von Hand ist nichts einzurichten. Siehe [Beim Anmelden starten](#launch-at-login).

## Linux

RoamKey ist noch nicht in den Paketquellen der Distributionen (Arch, Fedora, nixpkgs) enthalten. Bauen Sie es aus dem Quellcode oder verwenden Sie den Nix-Flake, der in der [Flake-README](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md) beschrieben ist. Die Schritte stehen unter [RoamKey aus dem Quellcode bauen](/docs/building-from-source/).

Nach dem Bauen installieren die folgenden optionalen Befehle das Programm, das App-Symbol, den Desktop-Eintrag und eine Regel für firewalld. Die Regel umfasst nur UDP; geben Sie für lange Texte dieselbe Portnummer auch über TCP selbst frei.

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

## Beim Anmelden starten

RoamKey startet im Hintergrund, wenn Sie sich anmelden, sodass ein Rechner, der nur gesteuert wird, nach einem Neustart bereit ist, ohne dass jemand die App öffnet. Es startet mit `--hidden`: kein Hauptfenster, nur das Symbol in der Menüleiste oder im Tray. Unter macOS erscheint das Fenster **RoamKey einrichten** weiterhin, wenn eine Systemberechtigung fehlt.

Das ist standardmäßig aktiviert. Schalten Sie es mit **Beim Anmelden starten** im Bereich Allgemein des Einstellungsfensters oder mit `launch_at_login = false` in `config.toml` aus. Bei jedem Start vergleicht der Hintergrunddienst den Anmeldeeintrag mit der Einstellung und dem aktuellen Programmpfad und korrigiert den Eintrag, wenn die App verschoben wurde.

![Die Gruppe „Allgemein“ im Fenster „Einstellungen“: Sprache, Hostname und Port, Fingerabdruck des Zertifikats und „Beim Anmelden starten“](/media/window-general.en.webp)

| System | Wo der Anmeldeeintrag liegt |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, der das `.app`-Bundle mit `/usr/bin/open -g -a <bundle> --args --hidden` öffnet |
| Windows | Wert `RoamKey` unter `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, der `"<path>\roamkey.exe" --hidden` ausführt |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (Standard `~/.config/autostart/`), der `roamkey --hidden` ausführt |

Grenzen:

- Der Flatpak-Build trägt sich nicht selbst für den Start beim Anmelden ein, weil die Sandbox sein Konfigurationsverzeichnis und seinen Programmpfad vor dem Desktop verbirgt. Nutzen Sie die Autostart-Einstellungen Ihrer Desktop-Umgebung, wenn Sie das möchten.
- Setzen Sie `launch_at_login` in `config.toml` von Hand auf `false`, wird der Anmeldeeintrag erst beim nächsten Start von RoamKey entfernt. Der Schalter im Einstellungsfenster wirkt sofort.
- Enthält der Programmpfad unter Windows Nicht-ASCII-Zeichen (zum Beispiel einen chinesischen Benutzernamen), kann RoamKey die Ausgabe von `reg` und `netsh` nicht zuverlässig lesen. Es schreibt dann bei jedem Start den Anmeldeeintrag neu, und die einmalige Firewall-Abfrage kann erneut erscheinen, obwohl die Regel existiert. Alles funktioniert weiter.
- Ein Build, der aus einem Quellcode-Checkout läuft (ein Programmpfad unterhalb eines Verzeichnisses `target`, oder unter macOS irgendwo außerhalb eines `.app`-Bundles), wird nie eingetragen.

`--hidden` funktioniert bei jedem Start (`roamkey --hidden`), und die Umgebungsvariable `ROAMKEY_HIDDEN` hat dieselbe Wirkung. Kann unter Windows das Tray-Symbol nicht erstellt werden, wird das Hauptfenster trotzdem angezeigt, damit die App erreichbar bleibt. Der Hintergrunddienst ignoriert die Option.

## Auf eine neue Version aktualisieren

RoamKey aktualisiert sich nicht selbst. Beenden Sie es, installieren Sie die neue Version über die alte und tun Sie dasselbe auf Ihren anderen Computern. Verwenden Sie auf allen Computern dieselbe Version.

### Von einer Version mit von Hand eingerichteten Verbindungen

Bestehende Verbindungen und Autorisierungen funktionieren weiter, und nichts muss neu eingerichtet werden. RoamKey wählt den Bildschirm nach dem Inhalt der Konfiguration:

- Ein Computer mit ausgehenden Verbindungen öffnet sich als **Hauptcomputer**, auch wenn er zusätzlich autorisierte eingehende Computer hat.
- Ein Computer, der nur eingehende Autorisierungen hat, öffnet sich als **gesteuert**.
- Ein Computer mit keinem von beiden öffnet sich auf dem Startbildschirm.

Ein autorisierter Computer gilt als Hauptcomputer, dem dieser Computer bereits angehört: Er verbindet sich ohne Nachfrage erneut, und jeder andere Hauptcomputer muss Sie zuerst fragen. Tritt ein solcher Hauptcomputer auf, verbindet sich und kündigt sich als Hauptcomputer an, merkt RoamKey ihn sich als Hauptcomputer dieses Computers.

Ein Hauptcomputer hält jetzt aktiv eine Verbindung zu jeder aktivierten Verbindung, auch zu denen, die Sie von Hand hinzugefügt haben. Früher wurde die Verbindung aufgebaut, wenn der Zeiger zum ersten Mal auf diese Seite wechselte. Jede Kachel zeigt daher einen genauen Zustand, verbunden oder offline. Ein Computer, der nicht der Hauptcomputer ist, verhält sich wie zuvor.

Ein Zurückgehen auf eine ältere Version ist möglich. Die ältere Version ignoriert die neuen Konfigurationsschlüssel und liest die Datei wie gewohnt, entfernt sie aber, sobald sie die Konfiguration speichert. Aktualisieren Sie danach erneut, wird die Rolle wieder aus dem Inhalt ermittelt, und die gespeicherten Fingerabdrücke der Verbindungen werden neu gelernt. Die Schlüssel sind in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md) beschrieben.

### Von einer Version ohne Anordnungsfläche

Nichts muss neu eingerichtet werden. Beim ersten Start eines Hauptcomputers baut RoamKey die Anordnung aus dem Vorhandenen auf: Der Hauptcomputer sitzt in der Mitte, und jede Verbindung kommt in die Zelle auf der Seite, die sie hatte (`position`). Hatten zwei Verbindungen dieselbe Seite, wird die zweite automatisch platziert. Die Anordnung wird sofort gespeichert.

Bereits bestehende Verbindungen gelten als hinzugefügt und verbinden sich daher, ohne hineingezogen zu werden. Bei Computern, die Sie abgelehnt, aber nicht hinzugefügt hatten, wird einmal erneut nachgefragt, weil diese Entscheidung früher nur gespeichert wurde, solange RoamKey lief.

RoamKey schreibt `position` weiterhin als die Seite neben dem Hauptcomputer und lässt sie bei einem Computer unverändert, der nicht neben dem Hauptcomputer liegt. Eine Version ohne Anordnungsfläche findet daher die Computer, die den Hauptcomputer berühren, weiterhin auf den Seiten, auf denen sie waren. Das Zurückgehen auf eine solche Version hat diese Folgen:

- Computer, die den Hauptcomputer nicht berühren, lassen sich dort nicht platzieren. Jeder erscheint auf der Seite, auf der er den Hauptcomputer zuletzt berührt hat, möglicherweise über einem anderen Computer, und nur einer von zwei Computern auf derselben Seite ist eingeschaltet.
- Die Tabelle `[arrangement]` und die anderen neuen Schlüssel werden ignoriert und gehen verloren, sobald die ältere Version die Konfiguration speichert. Aktualisieren Sie erneut, wird die Anordnung wie oben aus `position` neu aufgebaut, sodass Computer, die weiter außen lagen, erneut verschoben werden müssen.
- Gehen Sie auf eine Version zurück, die bei neuen Computern mit **Erlauben** und **Ignorieren** nachfragte, aber noch keine Anordnungsfläche hatte, wird bei Computern, die Sie abgelehnt haben, nach einem Neustart erneut nachgefragt. Computer, die bei einem Wechsel des Hauptcomputers mitgekommen sind und sich noch nicht verbunden hatten, zeigen dort „Wartet auf Ihre Erlaubnis“.

## Von Mousehop aktualisieren

RoamKey und Mousehop verwenden unterschiedliche Protokollkennungen und können sich nicht miteinander verbinden. Ersetzen Sie Mousehop auf allen Ihren Computern gemeinsam durch RoamKey.

RoamKey speichert seine Einstellungen in `$XDG_CONFIG_HOME/roamkey/` (unter Windows `%LOCALAPPDATA%\RoamKey\`). Mousehop, die vorherige Version, verwendete das Verzeichnis `mousehop`. Beim Start importiert RoamKey die Mousehop-Einstellungen, wenn zwei Bedingungen erfüllt sind:

- RoamKey hat noch keine eigene Konfiguration: Es gibt keine `roamkey.pem`, und `config.toml` fehlt oder ist leer.
- Das Mousehop-Verzeichnis existiert.

RoamKey kopiert dann die `config.toml` von Mousehop und dessen Zertifikat, umbenannt in `roamkey.pem`. Das Mousehop-Verzeichnis bleibt unberührt. Schlägt das Kopieren fehl, werden die Teildateien entfernt, und der Import wird beim nächsten Start erneut versucht. Es wird nichts importiert, wenn Sie `--config` übergeben oder RoamKey bereits ein Zertifikat oder eine nicht leere `config.toml` hat.

Weil das Zertifikat übernommen wird, bleibt der Fingerabdruck gleich, und Verbindungen und Autorisierungen behalten ihre Einstellungen. Siehe [Voreinstellungen zum Teilen](/docs/configuration/#sharing-defaults).
