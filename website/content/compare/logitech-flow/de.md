---
title: RoamKey und Logitech Flow im Vergleich
description: Logitech Flow funktioniert mit Flow-kompatiblen Logitech-Mäusen unter Windows und macOS. Wie es sich mit RoamKey vergleicht, das Tastatur und Maus eines Computers teilt.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow ist eine Funktion der App Logi Options+. Es bewegt eine von Flow unterstützte Logitech-Maus, und eine von Flow unterstützte Logitech-Tastatur mit ihr, zwischen Computern mit Windows oder macOS[^flow]. RoamKey ist ein kostenloses Programm, das Tastatur und Maus teilt, die an einem Computer, dem Hauptcomputer, angeschlossen sind, und auch unter Linux läuft. Logitech Flow ist für Menschen, die bereits kompatible Logitech-Geräte besitzen und zwei oder drei Computer haben[^lplus]. RoamKey ist für Menschen ohne von Flow unterstützte Geräte, mit einem Linux-Computer oder mit mehr Computern.

![RoamKey: Eine gewöhnliche Maus, eine vertikale Maus und ein Touchpad wechseln sich ab, und mit jedem davon wechselt der Zeiger zum anderen Computer](/media/any-mouse.webp)

## Im direkten Vergleich

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. | Preis: Nicht überprüft. Die Produktseite bietet den Download an und nennt dafür keinen Preis. Eine Flow-kompatible Logitech-Maus ist nötig[^flow]. Lizenzbedingungen: Nicht überprüft. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut, für Wayland-Desktops; unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. | Die Flow-Seite nennt Windows 10 und höher sowie macOS 14 und höher[^flow]. Logi Options+ hat keinen Linux-Build: "There is currently no native Linux build."[^lplus] |
| Konto oder besondere Hardware | Kein Konto. RoamKey teilt Tastatur und Maus, die am Hauptcomputer angeschlossen sind. Keine Begrenzung der Computeranzahl. | Eine von Flow unterstützte Logitech-Maus, mit jedem Computer auf einem eigenen Kanal gekoppelt; damit die Tastatur folgt, eine von Flow unterstützte Logitech-Tastatur; Logi Options+ auf jedem Computer, alle im selben Netzwerk[^flow]. Bis zu drei Computer[^lplus]: zwei oder drei, je nachdem, wie viele Easy-Switch-Geräte die Maus unterstützt[^lold], und die Produktseite spricht von zwei[^flow]. Die Anmeldung mit einer Logi ID wird zum Sichern der Einstellungen empfohlen, und der Offline-Installer enthält Flow nicht, das Logitech zu den Funktionen zählt, die von der Cloud abhängen[^lplus]. Ob Flow eine Anmeldung verlangt: Nicht überprüft. |
| Zwischenablage und Dateien | Reiner Text, bis 4 KiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Text, Bilder und Dateien lassen sich durch Kopieren und Einfügen zwischen den Computern übertragen[^flow]. Das Ziehen von Dateien von einem Computer auf einen anderen wird laut einem Artikel zur früheren Software Logitech Options, der zuletzt im Oktober 2022 bearbeitet wurde, nicht unterstützt[^lold]. Ob das für Logi Options+ noch gilt: Nicht überprüft. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Der Artikel zur früheren Software Logitech Options sagt, dass die Computer ein sicheres Peer-Netzwerk auf TCP-Port 59866 aufbauen und der gesamte darüber gesendete Verkehr verschlüsselt ist[^lold]. Ob diese Aussage auch für Logi Options+ gilt: Nicht überprüft. |
| Einrichtung | RoamKey auf jedem Computer öffnen und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; bei jedem auf **Erlauben** klicken, dann die Kacheln so ziehen, dass sie zu Ihrem Schreibtisch passen. | Laut dem Artikel zur früheren Software Logitech Options: Computer, die mit derselben Maus gekoppelt sind, werden automatisch gefunden, ein Logitech-Cloud-Dienst hilft, Computer hinter einem Router oder einer Firewall zu finden, die erste Verbindung braucht Internetzugang, und die Computer werden in der Oberfläche in Position gezogen[^lold]. Der Logi-Options+-Artikel verlangt exakt dasselbe WLAN- oder Kabel-Subnetz und sagt, dass Flow pausiert, solange ein Computer im Ruhezustand ist oder den Sperrbildschirm zeigt[^lplus]. |
| Wartung | Version 0.19.0, veröffentlicht am 2026-12-22, ist die erste öffentliche Version. | Der Support-Artikel zu Logi Options+ wurde zuletzt am 2026-11-26 bearbeitet[^lplusapi]. Aktuelle Version und Veröffentlichungsdatum von Logi Options+: Nicht überprüft. |

## Wann Logitech Flow die bessere Wahl ist

- **Sie verwenden bereits Flow-kompatible Logitech-Geräte.** Mit einer von Flow unterstützten Maus, etwa den MX-Mäusen, die die Produktseite zeigt, wird Logitech Flow in drei Schritten eingerichtet: Logi Options+ auf jedem Computer installieren, die Maus mit jedem koppeln und sie mit demselben Netzwerk verbinden[^flow].
- **Sie kopieren Bilder zwischen Computern.** Logitech Flow überträgt Text, Bilder und Dateien durch Kopieren und Einfügen[^flow]. RoamKey synchronisiert reinen Text und Dateien, keine Bilder.
- **Ihre Computer laufen nur mit Windows und macOS, und es sind zwei oder drei.** Logitech beschreibt Flow als Steuerung von bis zu drei Windows- und macOS-Computern im selben lokalen Netzwerk[^lplus].
- **Ihr Mac läuft mit macOS 14.** Die Logitech-Flow-Seite nennt macOS 14 und höher[^flow]. Der RoamKey-Installer braucht macOS 15 oder neuer auf Apple Silicon.

## Wann RoamKey die bessere Wahl ist

- **Sie haben keine von Flow unterstützten Geräte.** RoamKey teilt Tastatur und Maus, die am Hauptcomputer angeschlossen sind, und sie bleiben mit diesem einen Computer verbunden.
- **Auf dem Schreibtisch steht ein Linux-Computer.** RoamKey wird unter Linux aus dem Quellcode gebaut und unterstützt Wayland-Desktops. Logi Options+ hat keinen Linux-Build[^lplus].
- **Sie haben mehr als drei Computer.** RoamKey begrenzt die Computeranzahl nicht. Sie ordnen sie auf einer Anordnungsfläche an, auf jeder Seite, und der Zeiger kann mehrere hintereinander durchqueren.
- **Sie wollen, dass alles im lokalen Netzwerk bleibt.** RoamKey hat kein Konto und funktioniert nur im lokalen Netzwerk, ohne Server dazwischen.
- **Sie wollen den Quellcode lesen.** RoamKey ist freie Software unter der Lizenz GPL-3.0-or-later, und sein Code ist öffentlich.

RoamKey hat eigene Grenzen: Text aus der Zwischenablage ist auf 4 KiB pro Kopiervorgang begrenzt, und Bilder werden nicht synchronisiert.

## So wechseln Sie

Mit RoamKey bleiben Tastatur und Maus mit einem Computer, dem Hauptcomputer, verbunden, und RoamKey trägt ihre Eingaben über das lokale Netzwerk zu den anderen.

1. Installieren Sie RoamKey auf jedem Computer von der [Download-Seite](/download/).
2. Lassen Sie Tastatur und Maus an dem Computer angeschlossen, an dem Sie am meisten sitzen. Klicken Sie dort auf **Als Hauptcomputer festlegen**.
3. Klicken Sie bei jedem der anderen Computer auf **Erlauben**, und ziehen Sie dann die Kacheln so, dass sie zu Ihrem Schreibtisch passen.

![Das RoamKey-Fenster, bevor etwas verbunden ist: der Name und die Adresse des Computers und die Schaltfläche „Als Hauptcomputer festlegen“](/media/window-home.en.webp)

[Erste Schritte](/docs/getting-started/) beschreibt jeden Schritt, und [Den Hauptcomputer wechseln](/docs/changing-the-host/) zeigt, wie ein anderer Computer die Rolle übernimmt. Die anderen Programme stehen in der [Übersicht](/compare/software-kvm-overview/).

[^flow]: Logitech, Produktseite zu Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, Artikel zu Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, Artikel „Logitech Flow“ zur früheren Software Logitech Options, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; das Datum der letzten Bearbeitung steht in der Schnittstelle des Hilfecenters, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, derselbe Logi-Options+-Artikel über die Schnittstelle des Hilfecenters, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
