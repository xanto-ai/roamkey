---
title: RoamKey und Synergy im Vergleich
description: Wie sich RoamKey und Synergy in Preis, Lizenz, Systemen, Zwischenablage, Dateien, Verschlüsselung und Einrichtung unterscheiden, mit einer Quelle für jede Aussage über Synergy.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy ist ein kommerzielles Programm, das eine Tastatur und Maus zwischen Computern teilt. Es wird als drei Produkte verkauft, Synergy 1, Synergy 3 und Synergy 4 Dragon, und jedes hat Stufen, die die Anzahl der Computer und einige Funktionen festlegen[^features]. RoamKey ist freie Software mit einem Download und ohne Stufen. Synergy ist für Menschen, die ein Unternehmen wollen, das jede Version testet und Kundensupport bietet, oder die eine Linux-Distribution mit Langzeitunterstützung betreiben[^sdeskflow]. RoamKey ist für Menschen, die ein kostenloses Open-Source-Programm für Macs, Windows-PCs und Wayland-Linux-Desktops mit immer aktiver Verschlüsselung wollen.

Ein Hinweis zu den Namen: Das Unternehmen hieß einige Jahre Symless und hat im Juli 2026 den Namen wieder in Synergy geändert[^about]. Die Website liegt weiterhin unter symless.com, und ihre Fußzeile nennt Synergy App Ltd[^shome]. Die Download-Seite bezeichnet das dritte Produkt als "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Drei Computer mit drei Tastaturen und drei Mäusen; zwei der Sets verlassen den Schreibtisch, und eines reicht für alle drei Computer](/media/one-desk.webp)

## Im direkten Vergleich

| | RoamKey | Synergy |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. Keine kostenpflichtige Stufe und keine Begrenzung der Computeranzahl. | Kostenpflichtig. Eine persönliche Lizenz ist eine Einmalzahlung[^purchase]. Preise, wie sie am 2026-12-24 einem Besucher aus den Vereinigten Staaten angezeigt wurden, in US-Dollar: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Am 2026-12-25 bot die Seite einigen Besuchern außerdem ein Abonnement für $5 im Monat an, das alle Synergy-Produkte umfasst[^purchase]. Preise von Synergy 4 Dragon: Nicht überprüft. Die Seite wählt die Währung nach dem Land des Besuchers, die Preise unterscheiden sich also je nach Region[^purchase]. Die Stufe legt die Anzahl der Computer fest: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Lizenz: Synergy gibt an, dass Synergy 1 und der Core in Synergy 3 und Synergy 4 unter der GPL 2.0 stehen[^sdeskflow]; das Deskflow-Wiki führt in einer Liste, die als zutreffend mit Stand Oktober 2024 gekennzeichnet ist, Synergy 3 als proprietär auf[^forks]. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut: GNOME 45 oder neuer, KDE Plasma 6.1 oder neuer und die meisten wlroots-basierten Compositoren. Unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | Windows 10 und neuer: x64 und Arm für Synergy 1, x64 für Synergy 3 und Synergy 4 Dragon. macOS 12 und neuer auf Apple Silicon und Intel für alle drei. Linux: Synergy 1 nennt die größte Auswahl, darunter Rocky 8 und Ubuntu 22.04, auf x64 und Arm; Synergy 3 nennt deb, rpm, Arch und Flatpak, auf x64 und Arm; Synergy 4 Dragon nennt Debian 13, Fedora 43 und neuer, Ubuntu 26.04 und Arch, auf x64[^features]. Alle drei funktionieren unter Wayland und unter X11[^sdeskflow]. Die Kaufseite nennt außerdem Raspberry Pi OS[^purchase]. |
| Konto oder besondere Hardware | Kein Konto und kein Lizenzschlüssel. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind, und die Computer sind im selben lokalen Netzwerk. | Die Systemanforderungen auf der Kaufseite: Die Computer sind im selben Netzwerk, und jeder hat einen eigenen Bildschirm. Eine Internetverbindung ist für die Nutzung nicht erforderlich. Eine persönliche Lizenz wird beim ersten Start des Programms als Server oder als Client aktiviert; für Offline-Netzwerke bietet das Konto einen Offline-Seriennummernschlüssel[^purchase]. Synergy 4 Dragon befindet sich im Early Access und hat in dieser Zeit keine Aktivierung[^features]. Die Download-Seite hat eine Anmeldung, um herauszufinden, welches Produkt Sie besitzen[^sdownload]. Ob Sie angemeldet sein müssen, um das Programm auszuführen: Nicht überprüft. |
| Zwischenablage und Dateien | Reiner Text, bis 100 MiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Text und Bilder werden in jeder Stufe aller drei Produkte kopiert und eingefügt. Dateiübertragung: keine in Synergy 1 und Synergy 3; in Synergy 4 Dragon nur in den Stufen Plus und Max[^features]. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. Jeder Computer hat sein eigenes Zertifikat. | Hängt vom Produkt und der Stufe ab. TLS ist in Synergy 1 Pro, in Synergy 3 Plus und Max und in jeder Stufe von Synergy 4 Dragon enthalten, wo es standardmäßig aktiv ist. Synergy 1 Basic und Synergy 3 Lite enthalten es nicht[^features]. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; jeden davon in die Anordnung ziehen, an die Stelle, an der er auf Ihrem Schreibtisch steht. | Synergy 1 hat keine automatische Erkennung: Sie geben eine IP-Adresse ein. Synergy 3 und Synergy 4 Dragon finden die Computer automatisch[^features]. Ob die Computer in der Oberfläche per Ziehen angeordnet werden: Nicht überprüft. |
| Wartung | Version 0.19.2, veröffentlicht am 2026-12-25. Die erste öffentliche Version war 0.19.0 vom 2026-12-22. RoamKey aktualisiert sich nicht selbst: Neue Versionen werden von Hand installiert. | Die Download-Seite zeigte am 2026-12-24: Synergy 1 v1.22.5 (16. Dezember 2026), Synergy 3 v3.9.1 (29. Oktober 2026), Synergy 4 Dragon Beta v4.2.0 (21. Dezember 2026)[^sdownload]. Synergy gibt an, dass alle drei weiterentwickelt werden und neue Funktionen und Korrekturen erhalten[^sdeskflow]. |

## Wann Synergy die bessere Wahl ist

- **Sie wollen ein Unternehmen hinter dem Programm.** Synergy beschreibt sich als das kommerzielle Produkt auf Basis von Deskflow, dem Open-Source-Projekt. Das Unternehmen testet Versionen vor der Veröffentlichung und bietet Kundensupport, und seine Geschäftslizenzen ergänzen vorrangigen Support, gesperrte Einstellungen und Hilfe bei der Installation auf vielen Computern[^sdeskflow]. Bei RoamKey gehen Fehler und Fragen an die Issue-Liste auf GitHub.
- **Sie betreiben eine Linux-Distribution mit Langzeitunterstützung.** Synergy 1 unterstützt solche Distributionen, zum Beispiel Ubuntu 22.04 und Rocky Linux 8[^sdeskflow]. RoamKey hat noch kein Linux-Paket und wird aus dem Quellcode gebaut.
- **Ihre Linux-Computer laufen mit X11.** Synergy gibt an, dass alle drei Produkte sowohl unter X11 als auch unter Wayland funktionieren[^sdeskflow]. Mit RoamKey kann ein Linux-Computer unter X11 nur gesteuert werden.
- **Sie haben einen Intel-Mac oder ein älteres macOS.** Synergy nennt macOS 12 und neuer, auf Apple Silicon und auf Intel[^features]. Der RoamKey-Installer braucht Apple Silicon und macOS 15 oder neuer; auf einem Intel-Mac wird RoamKey aus dem Quellcode gebaut.
- **Sie kopieren Bilder zwischen Computern.** Jede Synergy-Stufe kopiert und fügt Text und Bilder ein[^features]. RoamKey synchronisiert reinen Text und Dateien, keine Bilder.
- **Sie wollen es zuerst ausprobieren und einmal zahlen.** Persönliche Lizenzen sind eine Einmalzahlung, mit einer kostenlosen Testphase von 30 Tagen, die keine Karte braucht, und einer Rückerstattung innerhalb von 30 Tagen[^purchase].
- **Ihnen ist eine lange Geschichte wichtig.** Synergy wurde 2001 erstmals veröffentlicht, und das Unternehmen übernahm es 2008[^about].

## Wann RoamKey die bessere Wahl ist

- **Sie wollen nicht zahlen oder eine Stufe wählen.** RoamKey ist kostenlos, und jede Funktion steckt in dem einen Download: Verschlüsselung, Zwischenablage-Synchronisierung, Kopieren von Dateien und beliebig viele Computer. Bei Synergy entscheidet die Stufe über die Anzahl der Computer und, in Synergy 1 und Synergy 3, ob TLS enthalten ist[^features].
- **Sie kopieren Dateien zwischen einem Mac und einem Windows-PC.** RoamKey kopiert Dateien und Ordner zwischen macOS und Windows per Kopieren und Einfügen; unter Windows ist das neu und braucht mehr Tests. Synergy 1 und Synergy 3 nennen keine Dateiübertragung[^features]. Siehe [Dateien kopieren](/docs/copying-files/).
- **Sie wollen kein Konto und keine Aktivierung.** Bei RoamKey gibt es nichts, wo Sie sich anmelden, und nichts zu aktivieren. Eine persönliche Lizenz von Synergy 1 oder Synergy 3 wird beim ersten Start des Programms aktiviert[^purchase]; Synergy 4 Dragon hat im Early Access keine Aktivierung[^features].
- **Ihr Unternehmen bezahlt die Software.** RoamKey hat eine Lizenz für alle und keine eigene Business-Edition. Bei Synergy sagt die Kaufseite, dass eine Business-Lizenz nötig ist, wenn ein Unternehmen Synergy bezahlt, erstattet, ausrollt oder verwaltet, und dass eine persönliche Lizenz die richtige ist, wenn Sie mit eigenem Geld zahlen, auch wenn Sie Synergy für die Arbeit nutzen[^purchase].

RoamKey hat auch Grenzen, die hier zählen. Version 0.19.0 ist die erste öffentliche Version, Bilder und formatierter Text werden nicht synchronisiert, und unter Linux gibt es noch kein Paket und kein Kopieren von Dateien. Die vollständige Liste steht unter [Betriebssystem-Unterstützung](/docs/os-support/).

## So wechseln Sie

1. Installieren Sie RoamKey auf jedem Computer, der Tastatur und Maus teilt. Die Installer stehen auf der [Download-Seite](/download/); [Installation](/docs/installation/) hat die Einzelheiten.
2. Öffnen Sie RoamKey auf jedem Computer und klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**. Ziehen Sie jeden Computer, den Sie kennen, in die Anordnung. [Erste Schritte](/docs/getting-started/) zeigt jeden Schritt.
3. Ziehen Sie die Kacheln, bis sie zu Ihrem Schreibtisch passen.

![RoamKey: Klick auf „Als Hauptcomputer festlegen“, dann werden die Karten von zwei Computern in die Anordnung gezogen, wo sie zu verbundenen Kacheln werden](/media/setup.en.webp)

RoamKey braucht keinen Lizenzschlüssel und kein Konto, es gibt also nichts weiter einzurichten. Zum Vergleich mit anderen Programmen siehe die [Übersicht der Software-KVM-Programme](/compare/software-kvm-overview/).

[^features]: Synergy-Website, Funktionen nach Produkt und Stufe, <https://symless.com/synergy/features>.
[^purchase]: Synergy-Website, Kaufseite, <https://symless.com/synergy/purchase>.
[^sdownload]: Synergy-Website, Download-Seite, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy-Website, Seite über Synergy und Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Synergy-Website, Über-uns-Seite, <https://symless.com/synergy/about>.
[^shome]: Synergy-Website, Startseite, <https://symless.com/synergy>.
[^forks]: Deskflow-Wiki, „Project Forks“, <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
