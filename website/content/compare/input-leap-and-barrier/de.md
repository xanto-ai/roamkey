---
title: RoamKey im Vergleich mit Input Leap und Barrier
description: Input Leap ist archiviert, und Barrier wird nicht mehr gepflegt. Was beide Programme abdecken, mit einer Quelle für jede Aussage, und was RoamKey anders macht.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier und Input Leap sind kostenlose Open-Source-Programme aus derselben Familie: Barrier wurde aus dem Synergy-1.9-Code abgespalten[^breadme], und Input Leap ist ein Fork von Barrier durch die Leute, die Barrier gepflegt haben[^ilreadme]. Der Hauptunterschied zu RoamKey ist heute die Wartung. Das Input-Leap-Repository wurde am 26. Juli 2026 archiviert und ist schreibgeschützt[^ilreadme], und die Hinweise zu Barrier v2.4.0 sagen, dass Barrier nicht mehr gepflegt wird[^b240]. Beide bleiben eine Option für Menschen, die sie schon betreiben oder Systeme haben, die neuere Programme nicht abdecken. RoamKey ist für Menschen, die etwas Neues auf aktuellen Macs, Windows-PCs und Wayland-Linux-Desktops einrichten.

![RoamKey: Drei Computer mit drei Tastaturen und drei Mäusen; zwei der Sets verlassen den Schreibtisch, und eines reicht für alle drei Computer](/media/one-desk.webp)

## Im direkten Vergleich

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. | Kostenlos und Open Source. Die Lizenzdatei ist die GNU GPL Version 2 mit einer Ausnahme, die OpenSSL erlaubt[^illicense]. | Kostenlos und Open Source. Die Lizenzdatei ist die GNU GPL Version 2 mit einer OpenSSL-Ausnahme[^blicense]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut, für Wayland-Desktops; unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | Windows 10 und 11; macOS 10.12 und neuer; Linux; FreeBSD; OpenBSD. Kein 32-Bit-Windows[^ilreadme]. Wayland-Unterstützung kam mit v3.0.0, mit dem Hinweis, dass XWayland nicht richtig funktionieren wird[^il300]. | Windows 7, 8, 8.1, 10 und 11; macOS, wo die Oberfläche 10.12 Sierra oder neuer braucht; Linux; FreeBSD; OpenBSD. Kein 32-Bit-Windows. Wayland wird nicht unterstützt: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Konto oder besondere Hardware | Kein Konto. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. | Nicht überprüft. Die Seiten, die wir gelesen haben, erwähnen keines von beiden. | Nicht überprüft. Die Seiten, die wir gelesen haben, erwähnen keines von beiden. |
| Zwischenablage und Dateien | Reiner Text, bis 100 MiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Das Teilen der Zwischenablage wird unterstützt, derzeit aber nicht unter Linux mit Wayland. Drag and Drop funktioniert unter Linux nicht[^ilreadme]. v3.0.0 fügte eine Größenbegrenzung der Zwischenablage hinzu und, unter X11, eine Umwandlung beim Kopieren und Einfügen von Bildern in png, tiff, jpg und webp[^il300]. | Das Teilen der Zwischenablage wird unterstützt. Drag and Drop funktioniert unter Linux nicht[^breadme]. v2.4.0 fügte `--drop-target` hinzu, das "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Nicht überprüft. Die README und die Versionshinweise, die wir gelesen haben, sagen nicht, ob die Verschlüsselung standardmäßig aktiv ist. | Seit v2.4.0 ist Verschlüsselung in der Befehlszeile der Standard: `--enable-crypto` wurde zum Standard, und `--disable-crypto` schaltet sie aus. SSL-Verbindungen werden mit SHA256-Fingerabdrücken bestätigt. Die Überprüfung der Identität von Clients ist standardmäßig aus[^b240]. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; jeden davon in die Anordnung ziehen, an die Stelle, an der er auf Ihrem Schreibtisch steht. | Auf dem Server einen neuen Bildschirm auf das Raster ziehen; Bildschirmnamen müssen genau übereinstimmen, auch in Groß- und Kleinschreibung. Auf dem Client die IP-Adresse des Servers eingeben oder, wenn danach gefragt wird, Bonjour oder die automatische Konfiguration verwenden. `--config` lädt eine Konfigurationsdatei[^ilreadme]. | Dieselben Schritte: Bildschirme auf ein Raster auf dem Server ziehen, die IP-Adresse des Servers oder die automatische Bonjour-Konfiguration auf dem Client und `--config` für eine Konfigurationsdatei[^breadme]. |
| Wartung | Version 0.19.2, veröffentlicht am 2026-12-25. Die erste öffentliche Version war 0.19.0 vom 2026-12-22. | Die Repository-Seite sagt: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Neueste Version v3.0.3, veröffentlicht am 2025-06-13[^illatest]. Letzter Commit im Standard-Branch: 2025-11-27[^ilcommits]. | Die Hinweise zu v2.4.0 sagen: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Neueste Version v2.4.0, veröffentlicht am 2021-11-01[^blatest]. Letzter Commit im Standard-Branch: 2022-02-04[^bcommits]. Das Repository selbst ist nicht archiviert[^brepo]. |

## Wann Input Leap oder Barrier die bessere Wahl ist

- **Sie funktionieren für Sie bereits.** Läuft Ihre Einrichtung heute, zwingt nichts zu einem Wechsel. Bevor Sie sich auf eines von beiden für Jahre verlassen, lesen Sie den in der Tabelle zitierten Archivhinweis von Input Leap[^ilreadme] und den Wartungshinweis von Barrier[^b240].
- **Sie haben ein älteres System.** Barrier nennt Windows 7, 8 und 8.1[^breadme], und Input Leap nennt macOS 10.12 und neuer[^ilreadme]. Die RoamKey-Installer brauchen 64-Bit-Windows 10 oder neuer oder macOS 15 oder neuer auf Apple Silicon.
- **Sie verwenden FreeBSD oder OpenBSD.** Beide Programme nennen sie[^ilreadme][^breadme]. RoamKey deckt macOS, Windows und Linux ab.
- **Sie wollen ein Paket Ihrer Distribution.** Die Barrier-README verweist auf eine Liste von Paketen in vielen Distributionen[^breadme]. RoamKey hat noch kein Linux-Paket und wird aus dem Quellcode gebaut.
- **Sie kopieren Bilder unter X11.** Input Leap v3.0.0 fügte unter X11 die Umwandlung von Bildern in png, tiff, jpg und webp in der Zwischenablage hinzu[^il300]. RoamKey synchronisiert reinen Text und Dateien, keine Bilder.

## Wann RoamKey die bessere Wahl ist

- **Sie wollen ein Programm mit aktueller Version.** RoamKey 0.19.2 wurde am 2026-12-25 veröffentlicht. Zum Stand von Input Leap und Barrier siehe die Zeile Wartung oben[^ilreadme][^b240].
- **Ihr Linux-Desktop läuft mit Wayland.** RoamKey kann unter Wayland auf GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und den meisten wlroots-basierten Compositoren steuern und gesteuert werden, und Text aus der Zwischenablage funktioniert unter Linux. Barrier unterstützt Wayland nicht[^breadme], und Input Leap teilt die Zwischenablage derzeit nicht unter Linux mit Wayland[^ilreadme].
- **Sie wollen keine Bildschirmnamen und Adressen eintippen.** In RoamKey findet der Hauptcomputer die anderen Computer im lokalen Netzwerk von selbst. Ein neuer Computer bekommt nichts, bis Sie ihn in die Anordnung ziehen.
- **Sie kopieren Dateien zwischen einem Mac und einem Windows-PC.** RoamKey kopiert Dateien und Ordner zwischen macOS und Windows; unter Windows ist das neu und braucht mehr Tests. Siehe [Dateien kopieren](/docs/copying-files/).
- **Sie wollen Verschlüsselung ohne Schalter.** RoamKey verschlüsselt Tastatur- und Mauseingaben immer mit DTLS und Dateien mit TLS. [Verschlüsselung](/docs/encryption/) beschreibt, wovor das schützt.

## So wechseln Sie

Wenn Sie nah an dem bleiben möchten, was Sie haben, sehen Sie sich zuerst Deskflow an: Seine README gibt an, dass Deskflow ab v1.17.0.96 netzwerkkompatibel mit Input Leap und Barrier ist[^dreadme]. Siehe [RoamKey und Deskflow im Vergleich](/compare/deskflow/).

Mit RoamKey muss jeder Computer RoamKey ausführen, daher wechseln alle Computer gemeinsam:

1. Installieren Sie RoamKey auf jedem Computer von der [Download-Seite](/download/).
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** und ziehen Sie dann jeden der anderen in die Anordnung. [Erste Schritte](/docs/getting-started/) hat die Einzelheiten.

Bildschirmnamen sind nicht nötig: Jeder Computer erscheint unter seinem eigenen Namen. Alle Programme stehen in der [Übersicht](/compare/software-kvm-overview/).

![RoamKey: Drei Computer nebeneinander auf der Anordnungsfläche, jeder unter seinem eigenen Namen, mit dem Hauptcomputer in der Mitte](/media/window-three.en.webp)

[^ilreadme]: Input-Leap-Repository, README und Archivhinweis, <https://github.com/input-leap/input-leap>.
[^illicense]: Input-Leap-Repository, Lizenzdatei, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, Versionshinweise zu v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub-Schnittstelle, neueste Version von Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub-Schnittstelle, Commits von Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Barrier-Repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier-Repository, Lizenzdatei, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, Versionshinweise zu v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub-Schnittstelle, neueste Version von Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub-Schnittstelle, Commits von Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub-Schnittstelle, Barrier-Repository, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Deskflow-Repository, README, <https://github.com/deskflow/deskflow>.
