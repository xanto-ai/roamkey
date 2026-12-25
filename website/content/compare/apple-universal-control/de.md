---
title: RoamKey und Apple Universal Control im Vergleich
description: Universal Control verbindet einen Mac mit anderen Macs und iPads unter einer Apple-ID. RoamKey verbindet Macs mit Windows- und Linux-Computern. Ein Vergleich mit Quellen.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Der Titel dieses Vergleichs neben dem RoamKey-Logo
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control ist eine Einstellung, die in macOS und iPadOS eingebaut ist. Mit ihr steuern Tastatur, Maus oder Trackpad eines Macs bis zu zwei weitere Macs oder iPads in der Nähe, die mit demselben Apple-Account angemeldet sind[^uc]. RoamKey ist ein eigenes Programm, das Macs mit Windows- und Linux-Computern verbindet und kein Konto braucht. Universal Control ist für Menschen, die nur Macs und iPads haben. RoamKey ist für Schreibtische, auf denen ein Mac neben einem Windows-PC oder einem Linux-Computer steht oder auf denen die Macs zu verschiedenen Accounts gehören.

![RoamKey: Der Zeiger wechselt von einem Mac zu einem Windows-Computer, dort wird mit derselben Tastatur Text getippt, und der Zeiger geht zurück](/media/mac-windows.webp)

## Im direkten Vergleich

| | RoamKey | Universal Control |
| --- | --- | --- |
| Preis und Lizenz | Kostenlos. GPL-3.0-or-later. | Teil des Systems: Es wird unter Systemeinstellungen > Displays eingeschaltet, und die Einrichtungsschritte auf der Support-Seite enthalten keine Installation. Die Support-Seite nennt keinen Preis[^uc]. Lizenzbedingungen: Nicht überprüft. |
| Betriebssysteme | Installer für macOS 15 oder neuer auf Apple Silicon und für 64-Bit-Windows 10 oder neuer. Linux wird aus dem Quellcode gebaut, für Wayland-Desktops; unter X11 kann ein Linux-Computer gesteuert werden, aber keine anderen Computer steuern. Keine Version für Smartphones oder Tablets. | macOS Monterey 12.4 oder neuer und iPadOS 15.4 oder neuer. Macs: iMac und iMac Pro ab 2017 und der iMac (Retina 5K, 27-inch, Late 2015); andere Macs ab 2016, außer dem MacBook Air (13-inch, 2017). iPads: jedes iPad Pro, iPad (6th generation) oder neuer, iPad Air (3rd generation) oder neuer, iPad mini (5th generation) oder neuer. Die Seite nennt nur Macs und iPads, nicht Windows oder Linux[^uc]. |
| Konto oder besondere Hardware | Kein Konto. Der Hauptcomputer ist der Computer, an dem Tastatur und Maus angeschlossen sind. Die Computer sind im selben lokalen Netzwerk, per Kabel oder WLAN. Keine Begrenzung der Computeranzahl. | Jedes Gerät ist mit demselben Apple-Account angemeldet, mit Zwei-Faktor-Authentifizierung. Die Geräte sind höchstens 10 Meter (30 Fuß) voneinander entfernt, mit eingeschaltetem Bluetooth, WLAN und Handoff. Das iPad darf seine Mobilfunkverbindung nicht teilen, und der Mac darf seine Internetverbindung nicht teilen. Ein Mac und bis zu zwei weitere Macs oder iPads, insgesamt drei Geräte[^uc]. |
| Zwischenablage und Dateien | Reiner Text, bis 4 KiB pro Kopiervorgang. Dateien und Ordner auf macOS und Windows (unter Windows neu und braucht mehr Tests; unter Linux noch nicht). Bilder und formatierter Text werden nicht synchronisiert. | Inhalte lassen sich zwischen den Geräten kopieren. Drag and Drop zwischen Geräten wird unterstützt, zum Beispiel Dateien zwischen Macs oder eine Datei in die App „Dateien“ auf einem iPad; wo das Ziehen nicht funktioniert, lassen sich Command-C und Command-V verwenden[^uc]. Was die Zwischenablage genau transportiert, etwa Bilder und Dateien: Nicht überprüft. |
| Verschlüsselung | Immer aktiv: DTLS für Tastatur- und Mauseingaben, TLS für Dateien. | Nicht überprüft. Die Support-Seite erwähnt keine Verschlüsselung[^uc]. |
| Einrichtung | RoamKey auf jedem Computer installieren und auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen** klicken. Die anderen werden von selbst gefunden; bei jedem auf **Erlauben** klicken, dann die Kacheln so ziehen, dass sie zu Ihrem Schreibtisch passen. | Den Zeiger über den Bildschirmrand schieben, um sich mit einem Gerät in der Nähe zu verbinden; später kann es sich automatisch wieder verbinden. In den Displays-Einstellungen die Bilder der Geräte ziehen, um sie anzuordnen; ein iPad oder ein anderer Mac kann links, rechts oder darunter stehen, und das Display eines Mac kann auch darüber stehen[^uc]. |
| Wartung | Version 0.19.0, veröffentlicht am 2026-12-22, ist die erste öffentliche Version. RoamKey aktualisiert sich nicht selbst. | Eine Funktion von macOS und iPadOS; die Support-Seite gibt ihr keine eigene Versionsnummer und zeigt das Veröffentlichungsdatum 15. Juli 2026[^uc]. |

## Wann Universal Control die bessere Wahl ist

- **Sie haben nur Macs und iPads.** Universal Control ist Teil von macOS und iPadOS und wird in den Einstellungen jedes Geräts eingeschaltet[^uc].
- **Eines der Geräte ist ein iPad.** Universal Control unterstützt iPads[^uc]. RoamKey ist Desktop-Software und hat keine Version für Tablets oder Smartphones.
- **Sie ziehen Dateien und Fotos zwischen Geräten.** Universal Control unterstützt Drag and Drop zwischen Geräten mit der Maus oder dem Trackpad, zum Beispiel eine Datei in die App „Dateien“ auf einem iPad[^uc]. RoamKey zieht Dateien nur zwischen Computern mit macOS oder Windows, und nicht von einem gesteuerten Computer auf einen anderen.
- **Ihr Mac ist älter.** Universal Control funktioniert ab macOS Monterey 12.4 auf den Macs, die Apple auflistet[^uc]. Der RoamKey-Installer braucht Apple Silicon und macOS 15 oder neuer.
- **Sie wollen jede der Tastaturen benutzen.** Sobald die Geräte verbunden sind, funktionieren Tastatur, Maus oder Trackpad jedes dieser Geräte auf allen Geräten[^uc]. Bei RoamKey wechseln nur Tastatur und Maus des Hauptcomputers zu den anderen Computern.
- **Sie haben drei Geräte oder weniger.** Universal Control deckt einen Mac und bis zu zwei weitere Geräte ab[^uc].

## Wann RoamKey die bessere Wahl ist

- **Auf dem Schreibtisch steht ein Windows-PC oder ein Linux-Computer.** RoamKey hat Installer für macOS und Windows und wird unter Linux aus dem Quellcode gebaut, sodass eine Tastatur und Maus über diese Systeme hinweg funktionieren. Die Anleitung [Eine Tastatur und Maus zwischen Mac und Windows teilen](/guides/share-keyboard-and-mouse-between-mac-and-windows/) zeigt die Einrichtung.
- **Ihre Macs sind mit verschiedenen Accounts angemeldet.** Zum Beispiel ein Mac von der Arbeit und ein eigener Mac. RoamKey hat kein Konto: Die Computer müssen nur im selben lokalen Netzwerk sein.
- **Sie haben mehr als drei Computer.** RoamKey begrenzt die Computeranzahl nicht. Sie ordnen sie auf einer Anordnungsfläche an, auf jeder Seite, und der Zeiger kann mehrere hintereinander durchqueren.
- **Sie wollen nicht von Bluetooth abhängen.** Universal Control braucht eingeschaltetes Bluetooth, WLAN und Handoff, mit höchstens 10 Metern Abstand zwischen den Geräten[^uc]. RoamKey funktioniert in jedem lokalen Netzwerk, per Kabel oder WLAN.
- **Sie verwenden eine Mac-Tastatur mit Windows.** Ist für einen Windows- oder Linux-Computer **Command als Control verwenden** aktiviert, kommen Command+C, V, A und Z dort als Strg+C, V, A und Z an.

![RoamKey: Das Fenster des Hauptcomputers mit einem Mac in der Mitte und vier verbundenen Computern darum herum: zwei mit Windows, einer mit Linux und ein weiterer Mac](/media/window-cross.en.webp)

RoamKey hat eigene Grenzen: Text aus der Zwischenablage ist auf 4 KiB pro Kopiervorgang begrenzt, Bilder werden nicht synchronisiert, und die App muss auf jedem Computer installiert sein.

## So wechseln Sie

Universal Control ist eine Systemeinstellung, zu finden unter Systemeinstellungen > Displays[^uc].

1. Installieren Sie RoamKey auf jedem Computer von der [Download-Seite](/download/). Auf jedem Mac bittet macOS beim ersten Start darum, „Bedienungshilfen“ und „Eingabeüberwachung“ zu erlauben, und ein Fenster **RoamKey einrichten** führt Sie durch.
2. Klicken Sie auf dem Computer mit Tastatur und Maus auf **Als Hauptcomputer festlegen**.
3. Klicken Sie bei jedem Computer, den Sie kennen, auf **Erlauben**, und ziehen Sie dann die Kacheln so, dass sie zu Ihrem Schreibtisch passen.

[Erste Schritte](/docs/getting-started/) hat die Einzelheiten, und [Betriebssystem-Unterstützung](/docs/os-support/) listet auf, was auf jedem System funktioniert. Die anderen Programme stehen in der [Übersicht](/compare/software-kvm-overview/).

[^uc]: Apple Support, Artikel 102459 zu Universal Control, <https://support.apple.com/en-us/102459>.
