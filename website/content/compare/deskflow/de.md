---
title: RoamKey und Deskflow im Vergleich
description: RoamKey und Deskflow sind beide kostenlos und Open Source. Diese Seite vergleicht Systeme, Zwischenablage, Verschlüsselung, Einrichtung und Wartung, mit Quellen für Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey und Deskflow sind beide kostenlose Open-Source-Programme, die eine Tastatur und Maus teilen, und Deskflow verschlüsselt die Verbindung wie RoamKey standardmäßig[^dreadme]. Der Hauptunterschied ist Reichweite gegenüber Einrichtung. Deskflow nennt mehr Systeme, darunter FreeBSD und Intel-Macs, und gibt Netzwerkkompatibilität mit Input Leap, Barrier und Synergy 1 an[^dreadme]. RoamKey findet die anderen Computer von selbst und hat signierte Installer für macOS und Windows. Deskflow ist für Menschen, die diese Systeme oder diese Kompatibilität brauchen. RoamKey ist für Menschen mit Macs, Windows-PCs und Wayland-Linux-Desktops, die keine Adressen eintippen möchten.

![RoamKey: Der Zeiger wechselt von einem Mac zu einem Windows-Computer, dort wird mit derselben Tastatur Text getippt, und der Zeiger geht zurück](/media/mac-windows.webp)

## Im direkten Vergleich

| | RoamKey | Deskflow |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. Keine kostenpflichtige Stufe. | Kostenlos und Open Source, unter GPL-2.0 mit einer OpenSSL-Ausnahme[^dreadme]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut: GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und die meisten wlroots-basierten Compositoren. Unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | Windows 10 v1809 oder höher. macOS 13 oder höher für die Builds des Projekts für Apple Silicon; macOS 12 oder höher für Intel-Macs oder lokale Builds. Linux braucht libei 1.3+ und libportal 0.8+ für Server und Client und Qt 6.7+ für die Oberfläche; für Systeme, die das nicht erfüllen, schlägt die README Flatpak vor. FreeBSD wird offiziell unterstützt. Wayland wird unterstützt, mit dem Hinweis „Some features may be unavailable or broken on Wayland“[^dreadme]. |
| Konto oder besondere Hardware | Kein Konto. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. | Nicht überprüft. Die Seiten, die wir gelesen haben, erwähnen weder ein Konto noch besondere Hardware. |
| Zwischenablage und Dateien | Reiner Text, bis 100 MiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Das Teilen der Zwischenablage wird unterstützt[^dreadme]. Eine Einstellung begrenzt die Größe der Zwischenablage in Megabyte, eine andere schaltet das Teilen der Zwischenablage aus[^dconfig]. Die Hinweise zu v1.27.0 nennen Zwischenablage-Unterstützung für Wayland[^d127]. Welche Formate, etwa Text und Bilder: Nicht überprüft. Kopieren oder Ziehen von Dateien: Nicht überprüft. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. Jeder Computer hat sein eigenes Zertifikat. | TLS-Verschlüsselung ist standardmäßig aktiviert[^dreadme]. Die Einstellung `tlsEnabled` hat den Standardwert `true`[^dconfig]. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; jeden davon in die Anordnung ziehen. Die Installer sind signiert, und die macOS-App ist von Apple notarisiert. | Eine Oberfläche und eine Konfigurationsdatei im Klartext; der Client erhält die IP-Adresse oder den Hostnamen des Servers[^dconfig]. Keine automatische Erkennung, und das Projekt plant auch keine, laut einer Wiki-Seite, die als zutreffend mit Stand Oktober 2024 gekennzeichnet ist[^forks]. Es lässt sich ohne die Oberfläche über die Befehlszeile ausführen[^dwiki]. Die README sagt, dass macOS nicht signierte Apps als beschädigt meldet, weil das Projekt kein Apple-Zertifikat für die Notarisierung verwendet, und dass Windows das Microsoft Visual C++ Redistributable getrennt installiert braucht[^dreadme]. Computer per Ziehen anordnen: Nicht überprüft. |
| Wartung | Version 0.19.2, veröffentlicht am 2026-12-25. Die erste öffentliche Version war 0.19.0 vom 2026-12-22. RoamKey aktualisiert sich nicht selbst. | Neueste Version v1.27.0, veröffentlicht am 2026-10-01[^dlatest]. Ein fortlaufender Vorabversions-Build, „Continuous v1.27.0.38“, ist auf 2026-12-23 datiert[^dreleases]. Das Repository ist nicht archiviert, und der letzte Push ist vom 2026-12-23[^drepo]. |

## Wann Deskflow die bessere Wahl ist

- **Sie brauchen ein System, das RoamKey nicht abdeckt.** Deskflow nennt Windows, macOS, Linux und von BSD abgeleitete Systeme, unterstützt FreeBSD offiziell und unterstützt Intel-Macs ab macOS 12[^dreadme]. RoamKey hat Installer nur für Macs mit Apple Silicon und 64-Bit-Windows.
- **Einige Ihrer Computer führen schon ein verwandtes Programm aus.** Deskflow ist ab v1.17.0.96 netzwerkkompatibel mit Input Leap, Barrier und Synergy 1; Synergy 3 ist noch nicht kompatibel[^dreadme]. Bei RoamKey muss jeder Computer RoamKey ausführen.
- **Sie wollen unter Linux nicht aus dem Quellcode bauen.** Für Linux-Systeme, die seine Bibliotheksanforderungen nicht erfüllen, schlägt die Deskflow-README das Flatpak vor[^dreadme]. RoamKey hat noch kein Linux-Paket.
- **Sie wollen die Grenze der Zwischenablage selbst festlegen.** Deskflow hat eine Einstellung für die Größenbegrenzung der Zwischenablage, gezählt in Megabyte[^dconfig]. In RoamKey ist die Grenze für Text fest auf 100 MiB pro Kopiervorgang gesetzt, und längerer Text wird nicht gesendet.
- **Ihnen ist eine lange Geschichte wichtig.** Deskflow entstand 2001 als Synergy, geschaffen von Chris Schoeneman[^dreadme]. Es ist das offizielle Upstream-Projekt von Synergy, das es unterstützt, indem es Code beiträgt und finanzielle Hilfe leistet[^drel].

## Wann RoamKey die bessere Wahl ist

- **Sie wollen keine Adressen eintippen.** In RoamKey findet der Hauptcomputer die anderen Computer im lokalen Netzwerk von selbst, und ein neuer Computer bekommt nichts, bis Sie ihn in die Anordnung ziehen. Laut seinem Wiki hat Deskflow keine automatische Erkennung[^forks].
- **Sie wollen Installer, die sich ohne zusätzliche Schritte öffnen.** Die RoamKey-App für macOS ist mit einer Developer ID signiert und von Apple notarisiert, und der Windows-Installer ist signiert und braucht keine Administratorrechte. Für Deskflow siehe die Hinweise zur Notarisierung und zum Visual C++ Redistributable in seiner README[^dreadme].
- **Ihre Linux-Desktops laufen mit Wayland.** RoamKey kann unter Wayland auf GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und den meisten wlroots-basierten Compositoren steuern und gesteuert werden, und Text aus der Zwischenablage funktioniert dort. Die Deskflow-README sagt, dass Wayland unterstützt wird und dass einige Funktionen unter Wayland möglicherweise nicht verfügbar oder defekt sind[^dreadme]. RoamKey hat unter Linux eigene Grenzen: noch kein Kopieren von Dateien, und weder lange Texte noch das Anordnen mehrerer Computer wurden dort getestet.

![RoamKey: Das Fenster des Hauptcomputers mit einem verbundenen Computer auf der Anordnungsfläche und darunter den Karten von zwei neuen, die aufs Hinzufügen warten](/media/window-allow.en.webp)

## So wechseln Sie

Deskflow wird mit einem Server und Clients eingerichtet, und jeder Client erhält die Adresse des Servers[^dconfig]. RoamKey hat keine Adressen einzugeben: Sie wählen den Hauptcomputer, den Computer mit Tastatur und Maus, und er findet die anderen.

1. Installieren Sie RoamKey auf jedem Computer, von der [Download-Seite](/download/) oder unter Linux durch [Bauen aus dem Quellcode](/docs/building-from-source/).
2. Folgen Sie [Erste Schritte](/docs/getting-started/): **Als Hauptcomputer festlegen**, dann die anderen hineinziehen.

Wird ein Computer nicht gefunden, kann RoamKey ihn auch per IP-Adresse hinzufügen; siehe [Computer hinzufügen](/docs/adding-a-computer/). Die anderen Programme stehen in der [Übersicht](/compare/software-kvm-overview/).

[^dreadme]: Deskflow-Repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow-Repository, Konfigurationsdokumentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, Versionshinweise zu v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Deskflow-Wiki, „Project Forks“, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Deskflow-Wiki, Startseite, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Deskflow-Wiki, „Relationship with Synergy“, <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub-Schnittstelle, neueste Version von Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub-Schnittstelle, Versionen von Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub-Schnittstelle, Deskflow-Repository, <https://api.github.com/repos/deskflow/deskflow>.
